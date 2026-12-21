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
            Region(..) => {}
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

use engine_typed::interface::{menu_navigation, INTERFACE};

#[test]
fn interface_manager_pre_idle_stuff_paths() {
    Diff::new(entry!(
        0x0070_b8f0,
        menu_navigation::interface_manager_pre_idle_stuff(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x12),
                Set32(Global(0x011d_ea0c), Sample(2)),
                Set32(Member(0, 0xc), Bits(3)),
                Set8(Member(0, 0x11), Bits(1)),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0087_7720, &[Sample(3)]),
                Answer(0x0071_6320, &[Sample(4)]),
                Answer(0x0040_4ee0, &[Sample(53)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Global(0x011d_ea0c), Sample(2)),
                Set32(Member(0, 0xc), Bits(0x0400_0003)),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0087_7720, &[Sample(3)]),
                Answer(0x0071_6320, &[Sample(4)]),
                Answer(0x0040_4ee0, &[Sample(53)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc0),
                Region(23, 0x21),
                Region(27, 0x22),
                Set32(Global(0x011d_ea0c), Sample(2)),
                Set32(Member(0, 0xc), Bits(3)),
                Set8(Member(0, 0x11), Zero),
                Set8(Member(0, 0x7d), Bits(1)),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0087_7720, &[Sample(3)]),
                Answer(0x0071_6320, &[Sample(4)]),
                Answer(0x00a2_37b0, &[Sample(7)]),
                Answer(0x004b_71d0, &[Bits(1), Bits(1)]),
                Answer(0x0056_c7f0, &[Sample(11)]),
                Answer(0x0045_0f90, &[Sample(12)]),
                Answer(0x0070_0320, &[Sample(13)]),
                Answer(0x0040_3df0, &[Sample(14)]),
                Answer(0x00a0_1350, &[Sample(15)]),
                Answer(0x00a0_4640, &[Sample(16)]),
                Answer(0x0077_5a00, &[Sample(17)]),
                Answer(0x0071_b160, &[Zero]),
                Answer(0x004b_7210, &[At(23), At(27)]),
                Answer(0x0045_3a70, &[Sample(25), Sample(29)]),
                Answer(0x0070_bba0, &[Sample(26)]),
                Answer(0x0070_bbe0, &[Sample(30)]),
                Answer(0x0040_4ee0, &[Sample(53)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc0),
                Region(23, 0x21),
                Region(27, 0x22),
                Set32(Global(0x011d_ea0c), Sample(2)),
                Set32(Member(0, 0xc), Bits(3)),
                Set8(Member(0, 0x11), Zero),
                Set8(Member(0, 0x7d), Bits(1)),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0087_7720, &[Sample(3)]),
                Answer(0x0071_6320, &[Sample(4)]),
                Answer(0x00a2_37b0, &[Sample(7)]),
                Answer(0x004b_71d0, &[Zero, Bits(1)]),
                Answer(0x0056_c7f0, &[Sample(11)]),
                Answer(0x0045_0f90, &[Sample(12)]),
                Answer(0x0070_0320, &[Sample(13)]),
                Answer(0x0040_3df0, &[Sample(14)]),
                Answer(0x00a0_1350, &[Sample(15)]),
                Answer(0x00a0_4640, &[Sample(16)]),
                Answer(0x0077_5a00, &[Sample(17)]),
                Answer(0x0071_b160, &[Zero]),
                Answer(0x004b_7210, &[At(23), At(27)]),
                Answer(0x0045_3a70, &[Sample(25), Sample(29)]),
                Answer(0x0070_bba0, &[Sample(26)]),
                Answer(0x0070_bbe0, &[Sample(30)]),
                Answer(0x0040_4ee0, &[Sample(53)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc0),
                Region(23, 0x21),
                Region(27, 0x22),
                Set32(Global(0x011d_ea0c), Sample(2)),
                Set32(Member(0, 0xc), Bits(3)),
                Set8(Member(0, 0x11), Zero),
                Set8(Member(0, 0x7d), Zero),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0087_7720, &[Sample(3)]),
                Answer(0x0071_6320, &[Sample(4)]),
                Answer(0x00a2_37b0, &[Sample(7)]),
                Answer(0x004b_71d0, &[Bits(0x80), Zero]),
                Answer(0x0040_3df0, &[Sample(14)]),
                Answer(0x00a0_1350, &[Sample(15)]),
                Answer(0x00a0_4640, &[Sample(16)]),
                Answer(0x0077_5a00, &[Sample(17)]),
                Answer(0x0071_b160, &[Zero]),
                Answer(0x004b_7210, &[At(23), At(27)]),
                Answer(0x0045_3a70, &[Sample(25), Sample(29)]),
                Answer(0x0070_bba0, &[Sample(26)]),
                Answer(0x0070_bbe0, &[Sample(30)]),
                Answer(0x0040_4ee0, &[Sample(53)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xee),
                Region(23, 0x21),
                Region(27, 0x22),
                Set32(Global(0x011d_ea0c), Sample(2)),
                Set32(Member(0, 0xc), Bits(3)),
                Set8(Member(0, 0x11), Zero),
                Set8(Member(0, 0x7d), Zero),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0087_7720, &[Sample(3)]),
                Answer(0x0071_6320, &[Sample(4)]),
                Answer(0x00a2_37b0, &[Sample(7)]),
                Answer(0x004b_71d0, &[Bits(0x80), Bits(0x80)]),
                Answer(0x0040_3df0, &[Sample(14)]),
                Answer(0x00a0_1350, &[Sample(15)]),
                Answer(0x00a0_4640, &[Sample(16)]),
                Answer(0x0077_5a00, &[Sample(17)]),
                Answer(0x0071_b160, &[Zero]),
                Answer(0x004b_7210, &[At(23), At(27)]),
                Answer(0x0045_3a70, &[Sample(25), Sample(29)]),
                Answer(0x0070_bba0, &[Sample(26)]),
                Answer(0x0070_bbe0, &[Sample(30)]),
                Answer(0x0040_4ee0, &[Sample(53)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xee),
                Region(23, 0x21),
                Region(27, 0x22),
                Set32(Global(0x011d_ea0c), Sample(2)),
                Set32(Member(0, 0xc), Bits(3)),
                Set8(Member(0, 0x11), Zero),
                Set8(Member(0, 0x7d), Zero),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0087_7720, &[Sample(3)]),
                Answer(0x0071_6320, &[Sample(4)]),
                Answer(0x00a2_37b0, &[Sample(7)]),
                Answer(0x004b_71d0, &[Bits(0x80), Bits(0x80)]),
                Answer(0x0040_3df0, &[Sample(14)]),
                Answer(0x00a0_1350, &[Sample(15)]),
                Answer(0x00a0_4640, &[Sample(16)]),
                Answer(0x0077_5a00, &[Sample(17)]),
                Answer(0x0071_b160, &[Bits(0x8000_0000)]),
                Answer(0x0071_d770, &[Sample(22)]),
                Answer(0x004b_7210, &[At(23), At(27)]),
                Answer(0x0045_3a70, &[Sample(25), Sample(29)]),
                Answer(0x0070_bba0, &[Sample(26)]),
                Answer(0x0070_bbe0, &[Sample(30)]),
                Answer(0x0040_4ee0, &[Sample(53)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Global(0x011d_ea0c), Sample(2)),
                Set32(Member(0, 0xc), Bits(5)),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0087_7720, &[Sample(3)]),
                Answer(0x0071_6320, &[Sample(4)]),
                Answer(0x0040_4ee0, &[Sample(53)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x11),
                Set32(Global(0x011d_ea0c), Sample(2)),
                Set32(Member(0, 0xc), Bits(1)),
                Set8(Member(0, 0x10), Bits(0x80)),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0087_7720, &[Sample(3)]),
                Answer(0x0071_6320, &[Sample(4)]),
                Answer(0x0070_23a0, &[Bits(1)]),
                Answer(0x0040_4ee0, &[Sample(53)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x11),
                Set32(Global(0x011d_ea0c), Sample(2)),
                Set32(Member(0, 0xc), Bits(1)),
                Set8(Member(0, 0x10), Zero),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0087_7720, &[Sample(3)]),
                Answer(0x0071_6320, &[Sample(4)]),
                Answer(0x0070_23a0, &[Zero]),
                Answer(0x0040_4ee0, &[Sample(53)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x11),
                Region(33, 0x21),
                Region(37, 0x22),
                Set32(Global(0x011d_ea0c), Sample(2)),
                Set32(Member(0, 0xc), Bits(1)),
                Set8(Member(0, 0x10), Zero),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0087_7720, &[Sample(3)]),
                Answer(0x0071_6320, &[Sample(4)]),
                Answer(0x0070_23a0, &[Bits(0x80)]),
                Answer(0x004b_7210, &[At(33), At(37)]),
                Answer(0x0045_3a70, &[Sample(35), Sample(39)]),
                Answer(0x0070_bba0, &[Sample(36)]),
                Answer(0x0070_bbe0, &[Sample(40)]),
                Answer(0x0040_4ee0, &[Sample(53)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x11),
                Region(41, 0x22),
                Region(43, 0x22),
                Region(47, 0x21),
                Region(49, 0x21),
                Set32(Global(0x011d_ea0c), Sample(2)),
                Set32(Member(0, 0xc), Bits(1)),
                Set8(Member(0, 0x10), Bits(0x80)),
                Set8(Member(41, 0x21), Bits(1)),
                Set8(Member(47, 0x20), Bits(1)),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0087_7720, &[Sample(3)]),
                Answer(0x0071_6320, &[Sample(4)]),
                Answer(0x0070_23a0, &[Zero]),
                Answer(0x004b_7210, &[At(41), At(43), At(47), At(49)]),
                Answer(0x0045_3a70, &[Sample(45), Sample(51)]),
                Answer(0x0070_bc00, &[Sample(46)]),
                Answer(0x0070_bbc0, &[Sample(52)]),
                Answer(0x0040_4ee0, &[Sample(53)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x11),
                Region(41, 0x22),
                Region(47, 0x21),
                Region(49, 0x21),
                Set32(Global(0x011d_ea0c), Sample(2)),
                Set32(Member(0, 0xc), Bits(1)),
                Set8(Member(0, 0x10), Bits(0x80)),
                Set8(Member(41, 0x21), Zero),
                Set8(Member(47, 0x20), Bits(1)),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0087_7720, &[Sample(3)]),
                Answer(0x0071_6320, &[Sample(4)]),
                Answer(0x0070_23a0, &[Zero]),
                Answer(0x004b_7210, &[At(41), At(47), At(49)]),
                Answer(0x0045_3a70, &[Sample(51)]),
                Answer(0x0070_bbc0, &[Sample(52)]),
                Answer(0x0040_4ee0, &[Sample(53)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x11),
                Region(41, 0x22),
                Region(47, 0x21),
                Set32(Global(0x011d_ea0c), Sample(2)),
                Set32(Member(0, 0xc), Bits(1)),
                Set8(Member(0, 0x10), Bits(0x80)),
                Set8(Member(41, 0x21), Zero),
                Set8(Member(47, 0x20), Zero),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0087_7720, &[Sample(3)]),
                Answer(0x0071_6320, &[Sample(4)]),
                Answer(0x0070_23a0, &[Zero]),
                Answer(0x004b_7210, &[At(41), At(47)]),
                Answer(0x0040_4ee0, &[Sample(53)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn interfacemanager_update_paths() {
    Diff::new(entry!(
        0x0070_f690,
        menu_navigation::interfacemanager_update(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x4c0),
                Set32(Member(0, 0x4bc), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x4c0),
                Set32(Member(0, 0x4bc), Bits(8)),
            ],
            &[
                Arguments(&[At(0), Bits(0x00ff_3d00)]),
                Region(0, 0x4c0),
                Set32(Member(0, 0x4bc), Zero),
                Answer(0x00ff_3d00, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x00ff_3d00)]),
                Region(0, 0x4c4),
                Set32(Member(0, 0x4bc), Bits(3)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn interfacemanager_invoke_tile_image_node_paths() {
    Diff::new(entry!(
        0x0071_3e20,
        menu_navigation::interfacemanager_invoke_tile_image_node(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_8b4c), Zero),
                Set32(Global(0x011d_ea0c), Sample(14)),
                Answer(0x0040_fc90, &[Zero]),
                Answer(0x0044_edb0, &[Zero]),
                Answer(0x0084_54f0, &[Sample(16)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 8),
                Set32(Global(0x011d_8b4c), Bits(2)),
                Set32(Global(0x011d_8b48), At(2)),
                Set32(Member(2, 0), Zero),
                Set32(Member(2, 4), Zero),
                Set32(Global(0x011d_ea0c), Sample(14)),
                Answer(0x0071_3ee0, &[Sample(7), Sample(12)]),
                Answer(0x0040_fc90, &[Zero]),
                Answer(0x0044_edb0, &[Zero]),
                Answer(0x0084_54f0, &[Sample(16)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 8),
                Set32(Global(0x011d_8b4c), Bits(2)),
                Set32(Global(0x011d_8b48), At(2)),
                Set32(Member(2, 0), Bits(0x8000_0000)),
                Set32(Member(2, 4), Zero),
                Set32(Global(0x011d_ea0c), Sample(14)),
                Answer(0x0056_c7f0, &[Zero]),
                Answer(0x0071_3ee0, &[Sample(7), Sample(12)]),
                Answer(0x0040_fc90, &[Zero]),
                Answer(0x0044_edb0, &[Zero]),
                Answer(0x0084_54f0, &[Sample(16)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 8),
                Set32(Global(0x011d_8b4c), Bits(2)),
                Set32(Global(0x011d_8b48), At(2)),
                Set32(Member(2, 0), Bits(0x8000_0000)),
                Set32(Member(2, 4), Bits(0x8000_0000)),
                Set32(Global(0x011d_ea0c), Sample(14)),
                Answer(0x0056_c7f0, &[Zero, Bits(1)]),
                Answer(0x0071_3ee0, &[Sample(7), Sample(12)]),
                Answer(0x0043_d410, &[Sample(10)]),
                Answer(0x00a5_9c60, &[Sample(11)]),
                Answer(0x0040_fc90, &[Zero]),
                Answer(0x0044_edb0, &[Zero]),
                Answer(0x0084_54f0, &[Sample(16)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 4),
                Set32(Global(0x011d_8b4c), Bits(1)),
                Set32(Global(0x011d_8b48), At(2)),
                Set32(Member(2, 0), Bits(0x8000_0000)),
                Set32(Global(0x011d_ea0c), Sample(14)),
                Answer(0x0056_c7f0, &[Zero]),
                Answer(0x0071_3ee0, &[Sample(7)]),
                Answer(0x0040_fc90, &[Bits(1)]),
                Answer(0x0044_edb0, &[Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn interfacemanager_clear_tutorial_message_count_paths() {
    Diff::new(entry!(0x0071_85e0, menu_navigation::interfacemanager_clear_tutorial_message_count(Ptr, i32) -> bool)).family(&INTERFACE).with_paths(&[&[Arguments(&[Zero, Bits(0x4000_0000)])], &[Arguments(&[Zero, Bits(0xc000_0000)])], &[Arguments(&[At(0), Bits(4)]), Region(0,0x14)]], false).run().assert_same();
}

#[test]
fn tutorial_manager_show_message_paths() {
    Diff::new(entry!(0x0071_8630, menu_navigation::tutorial_manager_show_message(Ptr, i32, u32, u32) -> bool)).family(&INTERFACE).with_paths(&[&[Arguments(&[Zero, Bits(0x4000_0000), Bits(0x8000_0001), Sample(3)])], &[Arguments(&[Zero, Bits(0xc000_0000), Bits(0x8000_0001), Sample(3)])], &[Arguments(&[At(0), Bits(4), Bits(0x8000_0601), Sample(3)]), Region(0,0x14)], &[Arguments(&[At(0), Bits(4), Bits(0x201), Sample(3)]), Region(0,0x14)], &[Arguments(&[At(0), Bits(4), Bits(0x3f1), Sample(3)]), Region(0,0x14), Answer(0x0048_39c0, &[Zero])], &[Arguments(&[At(0), Bits(4), Zero, Sample(3)]), Region(0,0x14), Answer(0x0048_39c0, &[Zero])], &[Arguments(&[At(0), Bits(4), Zero, Sample(3)]), Region(0,0x14), Answer(0x0048_39c0, &[Bits(4)]), Answer(0x00ec_43fb, &[Zero])], &[Arguments(&[At(0), Bits(4), Zero, Sample(3)]), Region(0,0x14), Answer(0x0048_39c0, &[Bits(4)]), Answer(0x00ec_43fb, &[Bits(4)]), Answer(0x0059_0ed0, &[Bits(1)]), Answer(0x005d_4a40, &[Bits(1)])]], false).run().assert_same();
}

#[test]
fn interfacemanager_get_tutorial_message_count_paths() {
    Diff::new(entry!(0x0071_8840, menu_navigation::interfacemanager_get_tutorial_message_count(Ptr, i32) -> bool)).family(&INTERFACE).with_paths(&[&[Arguments(&[Zero, Bits(0x4000_0000)])], &[Arguments(&[Zero, Bits(0xc000_0000)])], &[Arguments(&[At(0), Bits(4)]), Region(0,0x14)]], false).run().assert_same();
}

#[test]
fn char_gen_menu_attach_tile_by_id_paths() {
    Diff::new(entry!(
        0x0075_3350,
        menu_navigation::char_gen_menu_attach_tile_by_id(Ptr, i32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(0x7fff_fff4), Sample(2)])],
            &[Arguments(&[Zero, Bits(0xffff_fff4), Sample(2)])],
            &[Arguments(&[At(0), Bits(4), Sample(2)]), Region(0, 0x40)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn list_box_actor_value_add_item_paths() {
    Diff::new(entry!(0x0075_4690, menu_navigation::list_box_actor_value_add_item(Ptr, u32, u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[At(0), Sample(1), Zero, Zero, Zero]), Region(0,0x10), Set32(Member(0,0xc),Zero)], &[Arguments(&[At(0), Sample(1), Zero, Zero, Zero]), Region(0,0x1c), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Zero)], &[Arguments(&[At(0), Sample(1), Zero, Zero, Zero]), Region(0,0x1e), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Bits(1)), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Zero]), Answer(0x0070_0320, &[Sample(10), Sample(24)]), Answer(0x0040_1000, &[Zero]), Answer(0x0090_5820, &[Sample(19)]), Answer(0x0072_42c0, &[Zero]), Answer(0x0072_6c40, &[Zero])], &[Arguments(&[At(0), Sample(1), Zero, Zero, Bits(1)]), Region(0,0x1e), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Zero), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Zero]), Answer(0x0070_0320, &[Sample(10), Sample(24)]), Answer(0x0040_1000, &[Zero]), Answer(0x0090_5820, &[Sample(19)]), Answer(0x0072_42c0, &[Zero]), Answer(0x0072_6c40, &[Zero])], &[Arguments(&[At(0), Sample(1), Zero, Zero, Zero]), Region(0,0x1e), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Bits(1)), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Bits(1)]), Answer(0x0040_1000, &[Zero]), Answer(0x0070_0320, &[Sample(24)]), Answer(0x0090_5820, &[Sample(19)]), Answer(0x0072_42c0, &[Zero]), Answer(0x0072_6c40, &[Zero])], &[Arguments(&[At(0), Sample(1), Bits(1), Zero, Zero]), Region(0,0x1e), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Bits(1)), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Bits(1)]), Answer(0x00a0_1350, &[Sample(11)]), Answer(0x0040_1000, &[Zero]), Answer(0x0070_0320, &[Sample(24)]), Answer(0x0090_5820, &[Sample(19)]), Answer(0x0072_42c0, &[Zero]), Answer(0x0072_6c40, &[Zero])], &[Arguments(&[At(0), Sample(1), Zero, Bits(1), Zero]), Region(0,0x1c), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Bits(1)), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Zero]), Answer(0x0070_0320, &[Sample(10)]), Answer(0x0040_1000, &[Zero]), Answer(0x007a_7eb0, &[Sample(14)]), Answer(0x0072_42c0, &[Zero]), Answer(0x0072_6c40, &[Zero])], &[Arguments(&[At(0), Sample(1), Zero, Bits(1), Zero]), Region(0,0x1c), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Bits(1)), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Bits(1)]), Answer(0x0040_1000, &[Bits(1)]), Answer(0x007a_62e0, &[Sample(13)]), Answer(0x007a_7eb0, &[Sample(14)]), Answer(0x0072_42c0, &[Zero]), Answer(0x0072_6c40, &[Zero])], &[Arguments(&[At(0), Sample(1), Zero, Bits(1), Zero]), Region(0,0x1c), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Bits(1)), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Bits(1)]), Answer(0x0040_1000, &[Bits(1)]), Answer(0x007a_62e0, &[Sample(13)]), Answer(0x007a_7eb0, &[Sample(14)]), Answer(0x0072_42c0, &[Bits(1)]), Answer(0x0072_4360, &[Sample(16)]), Answer(0x0072_6c40, &[Zero])], &[Arguments(&[At(0), Sample(1), Bits(1), Zero, Zero]), Region(0,0x1e), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Bits(1)), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Bits(1)]), Answer(0x00a0_1350, &[Sample(11)]), Answer(0x0040_1000, &[Bits(1)]), Answer(0x007a_62e0, &[Sample(18)]), Answer(0x0090_5820, &[Sample(19)]), Answer(0x0072_42c0, &[Zero]), Answer(0x0070_0320, &[Sample(24)]), Answer(0x0072_6c40, &[Zero])], &[Arguments(&[At(0), Sample(1), Zero, Zero, Zero]), Region(0,0x1e), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Bits(1)), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Zero]), Answer(0x0070_0320, &[Sample(10), Sample(24)]), Answer(0x0040_1000, &[Bits(1)]), Answer(0x007a_62e0, &[Sample(18)]), Answer(0x0090_5820, &[Sample(19)]), Answer(0x0072_42c0, &[Bits(1)]), Answer(0x0072_69d0, &[Sample(21)]), Answer(0x0072_4800, &[Sample(22)]), Answer(0x0072_6c40, &[Zero])], &[Arguments(&[At(0), Sample(1), Bits(1), Bits(1), Zero]), Region(0,0x1c), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Bits(2)), Set32(Global(0x0101_2060),Zero), Set32(Global(0x0101_2064),Zero), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Bits(1)]), Answer(0x00a0_1350, &[Sample(11)]), Answer(0x0040_1000, &[Bits(1)]), Answer(0x007a_62e0, &[Sample(13)]), Answer(0x007a_7eb0, &[Sample(14)]), Answer(0x0072_42c0, &[Zero]), Answer(0x0072_6c40, &[Bits(1)]), Answer(0x00a0_0940, &[Sample(26)]), Answer(0x00a0_11b0, &[Zero])], &[Arguments(&[At(0), Sample(1), Zero, Bits(1), Zero]), Region(0,0x1c), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Bits(1)), Set32(Global(0x0101_2060),Zero), Set32(Global(0x0101_2064),Bits(0xed91_0800)), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Zero]), Answer(0x0070_0320, &[Sample(10)]), Answer(0x0040_1000, &[Bits(1)]), Answer(0x007a_62e0, &[Sample(13)]), Answer(0x007a_7eb0, &[Sample(14)]), Answer(0x0072_42c0, &[Bits(1)]), Answer(0x0072_4360, &[Sample(16)]), Answer(0x0072_6c40, &[Bits(1)]), Answer(0x00a0_0940, &[Sample(26), Sample(33)]), Answer(0x00a0_11b0, &[Bits(0x8004_e841), Sample(34)]), Answer(0x00a0_0e90, &[Sample(30)]), Answer(0x00a0_9200, &[Sample(31)]), Answer(0x00a0_9130, &[Sample(32)]), Answer(0x00a0_9080, &[Sample(35)]), Answer(0x00a0_9410, &[Sample(36)])]], true).run().assert_same();
}

#[test]
fn computersmenu_update_tile_get_menu_paths() {
    Diff::new(entry!(0x0075_a110, menu_navigation::computersmenu_update_tile_get_menu(Ptr, u32, u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[At(0), Sample(1), Zero, Zero, Zero]), Region(0,0x10), Set32(Member(0,0xc),Zero)], &[Arguments(&[At(0), Sample(1), Zero, Zero, Zero]), Region(0,0x1c), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Zero)], &[Arguments(&[At(0), Sample(1), Zero, Zero, Zero]), Region(0,0x1e), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Bits(1)), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Zero]), Answer(0x0070_0320, &[Sample(10), Sample(24)]), Answer(0x0040_1000, &[Zero]), Answer(0x0090_5820, &[Sample(19)]), Answer(0x0072_42c0, &[Zero]), Answer(0x0072_6c40, &[Zero])], &[Arguments(&[At(0), Sample(1), Zero, Zero, Bits(1)]), Region(0,0x1e), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Zero), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Zero]), Answer(0x0070_0320, &[Sample(10), Sample(24)]), Answer(0x0040_1000, &[Zero]), Answer(0x0090_5820, &[Sample(19)]), Answer(0x0072_42c0, &[Zero]), Answer(0x0072_6c40, &[Zero])], &[Arguments(&[At(0), Sample(1), Zero, Zero, Zero]), Region(0,0x1e), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Bits(1)), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Bits(1)]), Answer(0x0040_1000, &[Zero]), Answer(0x0090_5820, &[Sample(19)]), Answer(0x0072_42c0, &[Zero]), Answer(0x0070_0320, &[Sample(24)]), Answer(0x0072_6c40, &[Zero])], &[Arguments(&[At(0), Sample(1), Bits(1), Zero, Bits(1)]), Region(0,0x1e), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Zero), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Bits(1)]), Answer(0x00a0_1350, &[Sample(11)]), Answer(0x0040_1000, &[Zero]), Answer(0x0090_5820, &[Sample(19)]), Answer(0x0072_42c0, &[Zero]), Answer(0x0070_0320, &[Sample(24)]), Answer(0x0072_6c40, &[Zero])], &[Arguments(&[At(0), Sample(1), Zero, Bits(1), Bits(1)]), Region(0,0x1c), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Zero), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Bits(1)]), Answer(0x0040_1000, &[Zero]), Answer(0x007a_7eb0, &[Sample(14)]), Answer(0x0072_42c0, &[Zero]), Answer(0x0072_6c40, &[Zero])], &[Arguments(&[At(0), Sample(1), Zero, Bits(1), Bits(1)]), Region(0,0x1c), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Zero), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Bits(1)]), Answer(0x0040_1000, &[Bits(1)]), Answer(0x007a_62e0, &[Sample(13)]), Answer(0x007a_7eb0, &[Sample(14)]), Answer(0x0072_42c0, &[Zero]), Answer(0x0072_6c40, &[Zero])], &[Arguments(&[At(0), Sample(1), Bits(1), Bits(1), Bits(1)]), Region(0,0x1c), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Zero), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Bits(1)]), Answer(0x00a0_1350, &[Sample(11)]), Answer(0x0040_1000, &[Zero]), Answer(0x007a_7eb0, &[Sample(14)]), Answer(0x0072_42c0, &[Bits(1)]), Answer(0x0075_aa50, &[Sample(16)]), Answer(0x0072_6c40, &[Zero])], &[Arguments(&[At(0), Sample(1), Bits(1), Zero, Bits(1)]), Region(0,0x1e), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Zero), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Bits(1)]), Answer(0x00a0_1350, &[Sample(11)]), Answer(0x0040_1000, &[Bits(1)]), Answer(0x007a_62e0, &[Sample(18)]), Answer(0x0090_5820, &[Sample(19)]), Answer(0x0072_42c0, &[Zero]), Answer(0x0070_0320, &[Sample(24)]), Answer(0x0072_6c40, &[Zero])], &[Arguments(&[At(0), Sample(1), Bits(1), Zero, Bits(1)]), Region(0,0x1e), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Zero), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Bits(1)]), Answer(0x00a0_1350, &[Sample(11)]), Answer(0x0040_1000, &[Bits(1)]), Answer(0x007a_62e0, &[Sample(18)]), Answer(0x0090_5820, &[Sample(19)]), Answer(0x0072_42c0, &[Bits(1)]), Answer(0x0072_69d0, &[Sample(21)]), Answer(0x0075_aef0, &[Sample(22)]), Answer(0x0070_0320, &[Sample(24)]), Answer(0x0072_6c40, &[Zero])], &[Arguments(&[At(0), Sample(1), Bits(1), Zero, Bits(1)]), Region(0,0x1e), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,0x18),Zero), Set32(Global(0x0101_2060),Zero), Set32(Global(0x0101_2064),Zero), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Bits(1)]), Answer(0x00a0_1350, &[Sample(11)]), Answer(0x0040_1000, &[Bits(0x4000_0000)]), Answer(0x007a_62e0, &[Sample(18)]), Answer(0x0090_5820, &[Sample(19)]), Answer(0x0072_42c0, &[Bits(1)]), Answer(0x0072_69d0, &[Sample(21)]), Answer(0x0075_aef0, &[Sample(22)]), Answer(0x0070_0320, &[Sample(24)]), Answer(0x0072_6c40, &[Bits(1)]), Answer(0x00a0_0940, &[Sample(26)]), Answer(0x00a0_11b0, &[Zero])], &[Arguments(&[At(0), Sample(1), Bits(4), Zero, Bits(0x0001_0000)]), Region(0,0x1e), Set32(Member(0,0xc),Bits(0x4000_0000)), Set32(Member(0,0x18),Zero), Set32(Global(0x0101_2060),Bits(0x4000_0000)), Set32(Global(0x0101_2064),Bits(0x9802_1803)), Answer(0x00a0_3c90, &[Sample(7)]), Answer(0x00a1_ddb0, &[Sample(8)]), Answer(0x00a0_0f30, &[Zero]), Answer(0x0070_0320, &[Sample(10), Sample(24)]), Answer(0x00a0_1350, &[Sample(11)]), Answer(0x0040_1000, &[Zero]), Answer(0x0090_5820, &[Sample(19)]), Answer(0x0072_42c0, &[Bits(4)]), Answer(0x0072_69d0, &[Sample(21)]), Answer(0x0075_aef0, &[Sample(22)]), Answer(0x0072_6c40, &[Bits(1)]), Answer(0x00a0_0940, &[Sample(26), Sample(33)]), Answer(0x00a0_11b0, &[Bits(0x0020_900c), Sample(34)]), Answer(0x00a0_0e90, &[Sample(30)]), Answer(0x00a0_9200, &[Sample(31)]), Answer(0x00a0_9130, &[Sample(32)]), Answer(0x00a0_9080, &[Sample(35)]), Answer(0x00a0_9410, &[Sample(36)])]], true).run().assert_same();
}

#[test]
fn list_box_terminal_menu_item_update_highlight_box_pos_paths() {
    Diff::new(entry!(
        0x0075_abd0,
        menu_navigation::list_box_terminal_menu_item_update_highlight_box_pos(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Global(0x011d_93e8), Zero),
                Set32(Global(0x011d_93e4), Sample(3)),
                Set32(Global(0x011d_93e0), Sample(5)),
                Set32(Member(0, 0xc), Zero),
                Answer(0x00a0_0940, &[Sample(2), Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Global(0x011d_93e8), Bits(1)),
                Set32(Global(0x011d_93e0), Sample(5)),
                Set32(Member(0, 0xc), Zero),
                Answer(0x00a0_0940, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Global(0x011d_93e8), Bits(2)),
                Set32(Global(0x011d_93e4), Sample(3)),
                Set32(Member(0, 0xc), Zero),
                Answer(0x00a0_0940, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Global(0x011d_93e8), Zero),
                Set32(Global(0x011d_93e4), Sample(3)),
                Set32(Global(0x011d_93e0), Sample(5)),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00a0_0940, &[Sample(2), Sample(4)]),
                Answer(0x0070_0320, &[Sample(8), Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Global(0x011d_93e8), Zero),
                Set32(Global(0x011d_93e4), Sample(3)),
                Set32(Global(0x011d_93e0), Sample(5)),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 0x10), Bits(1)),
                Answer(0x00a0_0940, &[Sample(2), Sample(4)]),
                Answer(0x00a0_0f30, &[Sample(10), Sample(11)]),
                Answer(0x00a0_9130, &[Sample(12), Sample(14)]),
                Answer(0x00a0_9410, &[Sample(13), Sample(15)]),
                Answer(0x0071_aa80, &[Zero]),
                Answer(0x00a0_8b20, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Global(0x011d_93e8), Zero),
                Set32(Global(0x011d_93e4), Sample(3)),
                Set32(Global(0x011d_93e0), Sample(5)),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 0x10), Bits(1)),
                Answer(0x00a0_0940, &[Sample(2), Sample(4)]),
                Answer(0x00a0_0f30, &[Sample(10), Sample(11)]),
                Answer(0x00a0_9130, &[Sample(12), Sample(14)]),
                Answer(0x00a0_9410, &[Sample(13), Sample(15)]),
                Answer(0x0071_aa80, &[Bits(1)]),
                Answer(0x00a0_8b20, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Global(0x011d_93e8), Zero),
                Set32(Global(0x011d_93e4), Sample(3)),
                Set32(Global(0x011d_93e0), Sample(5)),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 0x10), Bits(1)),
                Answer(0x00a0_0940, &[Sample(2), Sample(4)]),
                Answer(0x00a0_0f30, &[Sample(10), Sample(11)]),
                Answer(0x00a0_9130, &[Sample(12), Sample(14)]),
                Answer(0x00a0_9410, &[Sample(13), Sample(15)]),
                Answer(0x0071_aa80, &[Bits(1)]),
                Answer(0x00a0_8b20, &[Bits(1)]),
                Answer(0x00a0_3da0, &[Zero]),
                Answer(0x0071_aa60, &[Sample(30)]),
                Answer(0x00a0_7530, &[Sample(31)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Global(0x011d_93e8), Zero),
                Set32(Global(0x011d_93e4), Sample(3)),
                Set32(Global(0x011d_93e0), Sample(5)),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 0x10), Bits(1)),
                Answer(0x00a0_0940, &[Sample(2), Sample(4)]),
                Answer(0x00a0_0f30, &[Sample(10), Sample(11)]),
                Answer(0x00a0_9130, &[Sample(12), Sample(14)]),
                Answer(0x00a0_9410, &[Sample(13), Sample(15)]),
                Answer(0x0071_aa80, &[Bits(1)]),
                Answer(0x00a0_8b20, &[Bits(1)]),
                Answer(0x00a0_3da0, &[Bits(1), Sample(21), Sample(24), Sample(27)]),
                Answer(
                    0x0071_aa60,
                    &[Sample(19), Sample(22), Sample(25), Sample(28), Sample(30)],
                ),
                Answer(
                    0x00a0_7530,
                    &[Sample(20), Sample(23), Sample(26), Sample(29), Sample(31)],
                ),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Global(0x011d_93e8), Zero),
                Set32(Global(0x011d_93e4), Sample(3)),
                Set32(Global(0x011d_93e0), Sample(5)),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 0x10), Bits(1)),
                Answer(0x00a0_0940, &[Sample(2), Sample(4)]),
                Answer(0x00a0_0f30, &[Sample(10), Sample(11)]),
                Answer(0x00a0_9130, &[Sample(12), Sample(14)]),
                Answer(0x00a0_9410, &[Sample(13), Sample(15)]),
                Answer(0x0071_aa80, &[Zero]),
                Answer(0x00a0_8b20, &[Bits(1)]),
                Answer(0x00a0_3da0, &[Zero]),
                Answer(0x0071_aa60, &[Sample(45)]),
                Answer(0x00a0_7530, &[Sample(46)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Global(0x011d_93e8), Zero),
                Set32(Global(0x011d_93e4), Sample(3)),
                Set32(Global(0x011d_93e0), Sample(5)),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 0x10), Bits(1)),
                Answer(0x00a0_0940, &[Sample(2), Sample(4)]),
                Answer(0x00a0_0f30, &[Sample(10), Sample(11)]),
                Answer(0x00a0_9130, &[Sample(12), Sample(14)]),
                Answer(0x00a0_9410, &[Sample(13), Sample(15)]),
                Answer(0x0071_aa80, &[Zero]),
                Answer(0x00a0_8b20, &[Bits(1)]),
                Answer(0x00a0_3da0, &[Bits(1), Sample(36), Sample(39), Sample(42)]),
                Answer(
                    0x0071_aa60,
                    &[Sample(34), Sample(37), Sample(40), Sample(43), Sample(45)],
                ),
                Answer(
                    0x00a0_7530,
                    &[Sample(35), Sample(38), Sample(41), Sample(44), Sample(46)],
                ),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn list_box_terminal_menu_item_set_total_list_height_paths() {
    Diff::new(entry!(
        0x0075_aef0,
        menu_navigation::list_box_terminal_menu_item_set_total_list_height(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00a0_11b0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(0, 0x14), Bits(1)),
                Answer(0x00a0_11b0, &[Zero]),
                Answer(0x00a0_1860, &[Sample(13)]),
                Answer(0x0070_0320, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set32(Member(0, 0x20), Bits(0x3f80_0000)),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00a0_11b0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0xbff0_0000)),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00a0_11b0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0xc000_0000)),
                Set32(Member(0, 0x20), Bits(0x4040_0000)),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00a0_11b0, &[Bits(0x4000_0000)]),
                Answer(0x0075_b020, &[Sample(6)]),
                Answer(0x004e_4430, &[Sample(7)]),
                Answer(0x00ec_62c0, &[Sample(8)]),
                Answer(0x0064_7b70, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0xc000_0000)),
                Set32(Member(0, 0x20), Bits(0x4040_0000)),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00a0_11b0, &[Bits(0x4000_0000)]),
                Answer(0x0075_b020, &[Sample(6)]),
                Answer(0x004e_4430, &[Sample(7)]),
                Answer(0x00ec_62c0, &[Sample(8)]),
                Answer(0x0064_7b70, &[Bits(2)]),
                Answer(0x00a0_1860, &[Sample(10)]),
                Answer(0x00a0_12d0, &[Sample(11)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn container_menu_attach_tile_by_id_paths() {
    Diff::new(entry!(
        0x0075_b210,
        menu_navigation::container_menu_attach_tile_by_id(Ptr, i32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(0x7fff_fbfa), Sample(2)])],
            &[Arguments(&[Zero, Bits(0xffff_fbfa), Sample(2)])],
            &[Arguments(&[At(0), Bits(4), Sample(2)]), Region(0, 0x3c)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn container_menu_play_container_sound_paths() {
    Diff::new(entry!(
        0x0075_baf0,
        menu_navigation::container_menu_play_container_sound(Ptr, u32, u8)
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero, Zero])],
            &[
                Arguments(&[Sample(0), At(1), Zero]),
                Region(1, 0x24),
                Answer(0x0040_1170, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero]),
                Region(1, 0x24),
                Answer(0x0040_1170, &[Bits(0x1b)]),
                Answer(0x0051_6bf0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Bits(1)]),
                Region(1, 0x24),
                Answer(0x0040_1170, &[Bits(0x1b)]),
                Answer(0x008c_e390, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero]),
                Region(1, 0x24),
                Answer(0x0040_1170, &[Bits(0x3b)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero]),
                Region(1, 0x24),
                Answer(0x0040_1170, &[Bits(0x2b)]),
                Answer(0x0045_3a70, &[Sample(7)]),
                Answer(0x00ad_7550, &[Sample(8)]),
                Answer(0x00ad_8830, &[Sample(9)]),
                Answer(0x0048_3710, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Bits(1)]),
                Region(1, 0x24),
                Answer(0x0040_1170, &[Bits(0x2b)]),
                Answer(0x0045_3a70, &[Sample(7)]),
                Answer(0x00ad_7550, &[Sample(8)]),
                Answer(0x00ad_8830, &[Sample(9)]),
                Answer(0x0048_3710, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero]),
                Region(1, 0x24),
                Answer(0x0040_1170, &[Bits(0x1b)]),
                Answer(0x0051_6bf0, &[Bits(0x2000)]),
                Answer(0x0051_1840, &[Sample(11)]),
                Answer(0x0045_3a70, &[Sample(12)]),
                Answer(0x00ad_7480, &[Sample(13)]),
                Answer(0x00ad_8830, &[Sample(14)]),
                Answer(0x0048_3710, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn container_menu_init_container_mode_paths() {
    Diff::new(entry!(
        0x0075_bc80,
        menu_navigation::container_menu_init_container_mode(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x84),
                Set32(Member(0, 0x80), Bits(1)),
                Set32(Member(0, 0x74), Bits(1)),
                Answer(0x0055_d520, &[Sample(3)]),
                Answer(0x0075_e8c0, &[Sample(4)]),
                Answer(0x0075_baf0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x84),
                Set32(Member(0, 0x80), Bits(1)),
                Set32(Member(0, 0x74), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x84),
                Set32(Member(0, 0x80), Bits(3)),
                Set32(Member(0, 0x74), Bits(1)),
                Set32(Global(0x011d_93f8), Sample(15)),
                Answer(0x0055_d520, &[Sample(6)]),
                Answer(0x0075_e8c0, &[Sample(7)]),
                Answer(0x0045_3a70, &[Sample(8)]),
                Answer(0x00ad_7550, &[Sample(9)]),
                Answer(0x00ad_8830, &[Sample(10)]),
                Answer(0x0048_3710, &[Sample(11)]),
                Answer(0x0076_3ff0, &[Sample(12)]),
                Answer(0x0048_3a00, &[Sample(13)]),
                Answer(0x00ec_43fb, &[Sample(14)]),
                Answer(0x0075_ec60, &[Sample(16)]),
                Answer(0x0070_0320, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x84),
                Set32(Member(0, 0x80), Bits(3)),
                Set32(Member(0, 0x74), Zero),
                Answer(0x0070_0320, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x84),
                Set32(Member(0, 0x80), Bits(4)),
                Set32(Global(0x011d_ea3c), Sample(22)),
                Answer(0x0040_3df0, &[Sample(19)]),
                Answer(0x00a0_1350, &[Sample(21)]),
                Answer(0x008a_1710, &[Bits(1), Sample(24)]),
                Answer(0x0040_8da0, &[Sample(25)]),
                Answer(0x0075_e8c0, &[Sample(26)]),
                Answer(
                    0x0070_0320,
                    &[Sample(27), Sample(29), Sample(31), Sample(33), Sample(35)],
                ),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x84),
                Set32(Member(0, 0x80), Bits(4)),
                Set32(Global(0x011d_ea3c), Sample(22)),
                Answer(0x0040_3df0, &[Sample(19)]),
                Answer(0x00a0_1350, &[Sample(21)]),
                Answer(0x008a_1710, &[Zero]),
                Answer(
                    0x0070_0320,
                    &[Sample(27), Sample(29), Sample(31), Sample(33), Sample(35)],
                ),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x84),
                Set32(Member(0, 0x80), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn credits_menu_do_gamepad_paths() {
    Diff::new(entry!(0x0075_fb30, menu_navigation::credits_menu_do_gamepad(Ptr, i32, u32) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero, Sample(2)])],
                &[
                    Arguments(&[Sample(0), Bits(0x8000_0000), Sample(2)]),
                    Answer(0x0070_2450, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(5), Sample(2)]),
                    Answer(0x0070_2450, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(5), Sample(2)]),
                    Answer(0x0070_2450, &[Bits(1)]),
                    Answer(0x0070_27b0, &[Zero]),
                    Answer(0x0075_f750, &[Sample(5)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x0075_f750])
        .run()
        .assert_same();
}

#[test]
fn creditsmenu_initialize_limit_paths() {
    Diff::new(entry!(
        0x0076_0b40,
        menu_navigation::creditsmenu_initialize_limit(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Region(1, 0x11),
                Set32(Member(0, 0x3c), At(1)),
                Set32(Member(0, 0x34), Bits(0x10)),
                Set8(Member(1, 0x10), Zero),
                Set32(Member(0, 0x38), Bits(1)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Region(1, 0x13),
                Set32(Member(0, 0x3c), At(1)),
                Set32(Member(0, 0x34), Bits(0x10)),
                Set8(Member(1, 0x10), Zero),
                Set32(Member(0, 0x38), Bits(0x12)),
                Set8(Member(1, 0x11), Zero),
                Set8(Member(1, 0x12), Bits(0xa)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Region(1, 0x14),
                Set32(Member(0, 0x3c), At(1)),
                Set32(Member(0, 0x34), Bits(0x10)),
                Set8(Member(1, 0x10), Zero),
                Set8(Member(1, 0x11), Bits(0xa)),
                Set32(Member(0, 0x38), Bits(0x14)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn creditsmenu_get_string_paths() {
    Diff::new(entry!(
        0x0076_0bd0,
        menu_navigation::creditsmenu_get_string(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x40),
                Region(2, 0x12),
                Set32(Member(0, 0x3c), At(2)),
                Set32(Member(0, 0x34), Bits(0x10)),
                Set8(Member(2, 0x10), Bits(4)),
                Set32(Member(0, 0x38), Bits(0x12)),
                Set8(Member(2, 0x11), Zero),
                Answer(0x0040_37f0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x40),
                Region(2, 0x13),
                Set32(Member(0, 0x3c), At(2)),
                Set32(Member(0, 0x34), Bits(0x10)),
                Set8(Member(2, 0x10), Bits(4)),
                Set32(Member(0, 0x38), Bits(0x0008_0000)),
                Set8(Member(2, 0x11), Zero),
                Set8(Member(2, 0x12), Bits(0xd)),
                Answer(0x0040_37f0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x40),
                Region(2, 0x11),
                Set32(Member(0, 0x3c), At(2)),
                Set32(Member(0, 0x34), Bits(0x10)),
                Set8(Member(2, 0x10), Bits(1)),
                Set32(Member(0, 0x38), Bits(1)),
                Answer(0x0040_37f0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hacking_menu_attach_tile_by_id_paths() {
    Diff::new(entry!(
        0x0076_5880,
        menu_navigation::hacking_menu_attach_tile_by_id(Ptr, i32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(0x7fff_fbe6), Sample(2)])],
            &[Arguments(&[Zero, Bits(0xffff_fbe6), Sample(2)])],
            &[Arguments(&[At(0), Bits(4), Sample(2)]), Region(0, 0x120)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hacking_menu_get_garbage_string_paths() {
    Diff::new(entry!(
        0x0076_a670,
        menu_navigation::hacking_menu_get_garbage_string(Ptr, u32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), At(2)]),
                Region(2, 4),
                Set32(Global(0x011a_0104), Bits(0xffff_ffd0)),
                Set8(Member(2, 1), Bits(0x80)),
                Answer(0x00ec_7690, &[Bits(4)]),
                Answer(0x00ec_86e1, &[Bits(1)]),
                Answer(0x0040_1460, &[Sample(12)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2)]),
                Region(2, 4),
                Set32(Global(0x011a_0104), Bits(0xffff_ffd0)),
                Answer(0x00ec_7690, &[Zero]),
                Answer(0x0040_1460, &[Sample(12)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2)]),
                Region(2, 4),
                Set32(Global(0x011a_0104), Bits(0xffff_ffd0)),
                Set8(Member(2, 1), Zero),
                Answer(0x00ec_7690, &[Bits(0x0800_0000)]),
                Answer(0x0040_1460, &[Sample(12)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2)]),
                Region(2, 4),
                Region(5, 0x11),
                Set32(Global(0x011a_0104), Bits(0xbfff_ff50)),
                Set8(Member(2, 1), Bits(0x80)),
                Set32(Global(0x011a_0100), Bits(0xbfff_ff60)),
                Set8(Member(5, 0x10), Bits(0x80)),
                Answer(0x00ec_7690, &[At(5)]),
                Answer(0x00ec_86e1, &[Zero]),
                Answer(0x0040_1460, &[Sample(12)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2)]),
                Region(2, 4),
                Region(5, 0x11),
                Set32(Global(0x011a_0104), Bits(0xffff_ffd0)),
                Set8(Member(2, 1), Bits(0x80)),
                Set32(Global(0x011a_0100), Bits(0xffff_ffe0)),
                Set8(Member(5, 0x10), Zero),
                Set8(Member(2, 2), Zero),
                Answer(0x00ec_7690, &[At(5)]),
                Answer(0x00ec_86e1, &[Zero]),
                Answer(0x0040_1460, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hackingmenu_grid_row_paths() {
    Diff::new(entry!(0x0076_ae30, menu_navigation::hackingmenu_grid_row(Ptr, i32, Ptr) -> u8))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1), Zero]),
                    Region(0, 8),
                    Set32(Member(0, 4), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(1), Zero]),
                    Region(0, 8),
                    Region(4, 4),
                    Set32(Member(0, 4), Bits(2)),
                    Set32(Member(0, 0), At(4)),
                    Set8(Member(4, 0), Zero),
                    Set8(Member(4, 1), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(2), At(2)]),
                    Region(0, 8),
                    Region(4, 4),
                    Region(2, 4),
                    Set32(Member(0, 4), Bits(2)),
                    Set32(Member(0, 0), At(4)),
                    Set8(Member(4, 0), Bits(2)),
                    Set8(Member(4, 1), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hudmainmenu_update_in_order_paths() {
    Diff::new(entry!(
        0x0076_b960,
        menu_navigation::hudmainmenu_update_in_order(Ptr, Ptr, i32, u32, i32, i32, Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Zero, Sample(3), Zero, Zero, Sample(6)]),
                Region(7, 0x220),
                Answer(0x0040_1000, &[At(7)]),
                Answer(0x0040_6d30, &[Sample(9), Sample(10), Sample(17)]),
                Answer(0x005b_5e40, &[Sample(13), Sample(15)]),
                Answer(0x0076_baa0, &[Sample(18)]),
            ],
            &[
                Arguments(&[
                    Sample(0),
                    Sample(1),
                    Zero,
                    Sample(3),
                    Bits(1),
                    Zero,
                    Sample(6),
                ]),
                Region(7, 0x220),
                Answer(0x0040_1000, &[At(7)]),
                Answer(0x0040_6d30, &[Sample(9), Sample(10), Sample(17)]),
                Answer(0x005b_5e40, &[Sample(15)]),
                Answer(0x0076_baa0, &[Sample(18)]),
            ],
            &[
                Arguments(&[
                    Sample(0),
                    Sample(1),
                    Zero,
                    Sample(3),
                    Zero,
                    Bits(1),
                    Sample(6),
                ]),
                Region(7, 0x220),
                Answer(0x0040_1000, &[At(7)]),
                Answer(0x0040_6d30, &[Sample(9), Sample(10), Sample(17)]),
                Answer(0x005b_5e40, &[Sample(13)]),
                Answer(0x0076_baa0, &[Sample(18)]),
            ],
            &[
                Arguments(&[
                    Sample(0),
                    Sample(1),
                    Bits(1),
                    Sample(3),
                    Zero,
                    Zero,
                    Sample(6),
                ]),
                Region(7, 0x220),
                Answer(0x0040_1000, &[At(7)]),
                Answer(0x0040_6d30, &[Sample(9), Sample(10), Sample(17)]),
                Answer(0x005b_5e40, &[Sample(13), Sample(15)]),
                Answer(0x0076_bad0, &[Sample(20)]),
            ],
            &[
                Arguments(&[
                    Sample(0),
                    Sample(1),
                    Bits(0x8000_0000),
                    Sample(3),
                    Zero,
                    Zero,
                    Sample(6),
                ]),
                Region(7, 0x220),
                Answer(0x0040_1000, &[At(7)]),
                Answer(0x0040_6d30, &[Sample(9), Sample(10), Sample(17)]),
                Answer(0x005b_5e40, &[Sample(13), Sample(15), Sample(19)]),
                Answer(0x0076_bad0, &[Sample(20)]),
            ],
            &[
                Arguments(&[
                    Sample(0),
                    Sample(1),
                    Bits(3),
                    Sample(3),
                    Zero,
                    Zero,
                    Sample(6),
                ]),
                Region(7, 0x220),
                Answer(0x0040_1000, &[At(7)]),
                Answer(0x0040_6d30, &[Sample(9), Sample(10), Sample(17)]),
                Answer(0x005b_5e40, &[Sample(13), Sample(15), Sample(19)]),
                Answer(0x0076_bad0, &[Sample(20)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hud_main_menu_attach_tile_by_id_paths() {
    Diff::new(entry!(
        0x0076_bdd0,
        menu_navigation::hud_main_menu_attach_tile_by_id(Ptr, i32, Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[
                Bits(0xf7b0_04a8),
                Bits(0x6213_fec3),
                Sample(2),
            ])],
            &[Arguments(&[
                Bits(0xf7b0_04a8),
                Bits(0xe213_fec3),
                Sample(2),
            ])],
            &[Arguments(&[At(0), Bits(4), Sample(2)]), Region(0, 0x3c)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hud_main_menu_is_quest_name_showing_paths() {
    Diff::new(
        entry!(0x0077_35d0, menu_navigation::hud_main_menu_is_quest_name_showing(Ptr) -> bool),
    )
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x261),
                Set8(Member(0, 0x260), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x261),
                Region(2, 0x64),
                Region(3, 8),
                Set8(Member(0, 0x260), Bits(1)),
                Set32(Global(0x011d_96c0), At(2)),
                Set32(Member(2, 0x60), At(3)),
                Set32(Member(3, 4), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x261),
                Region(2, 0x64),
                Region(3, 8),
                Region(5, 4),
                Region(8, 4),
                Set8(Member(0, 0x260), Bits(1)),
                Set32(Global(0x011d_96c0), At(2)),
                Set32(Member(2, 0x60), At(3)),
                Set32(Member(3, 4), Bits(0x8000_0000)),
                Answer(0x0057_cbe0, &[At(5), At(8)]),
                Answer(0x00a0_1230, &[Zero, Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hud_main_menu_are_objectives_showing_paths() {
    Diff::new(
        entry!(0x0077_3650, menu_navigation::hud_main_menu_are_objectives_showing(Ptr) -> bool),
    )
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x262),
                Set8(Member(0, 0x261), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x262),
                Region(2, 0x60),
                Region(3, 8),
                Set8(Member(0, 0x261), Bits(1)),
                Set32(Global(0x011d_96c0), At(2)),
                Set32(Member(2, 0x5c), At(3)),
                Set32(Member(3, 4), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x262),
                Region(2, 0x60),
                Region(3, 8),
                Region(5, 4),
                Region(8, 4),
                Set8(Member(0, 0x261), Bits(1)),
                Set32(Global(0x011d_96c0), At(2)),
                Set32(Member(2, 0x5c), At(3)),
                Set32(Member(3, 4), Bits(0x8000_0000)),
                Answer(0x0057_cbe0, &[At(5), At(8)]),
                Answer(0x00a0_1230, &[Zero, Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hud_main_menu_set_radiation_level_paths() {
    Diff::new(entry!(
        0x0077_38c0,
        menu_navigation::hud_main_menu_set_radiation_level(f32, f32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero]), Set32(Global(0x011d_96c0), Zero)],
            &[
                Arguments(&[Zero, Zero]),
                Set32(Global(0x011d_96c0), Bits(1)),
                Answer(0x00ad_8ce0, &[Zero]),
            ],
            &[
                Arguments(&[Zero, Zero]),
                Set32(Global(0x011d_96c0), Bits(1)),
                Answer(0x00ad_8ce0, &[Bits(1)]),
                Answer(0x00ad_8da0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Bits(0x3f80_0000), Bits(0x3f80_0000)]),
                Set32(Global(0x011d_96c0), Bits(1)),
                Answer(0x00ad_8ce0, &[Zero]),
                Answer(0x0045_3a70, &[Sample(6)]),
                Answer(0x00ad_7550, &[Sample(7)]),
                Answer(0x0041_8900, &[Sample(8)]),
                Answer(0x0048_3710, &[Sample(9)]),
                Answer(0x00ad_8830, &[Sample(10)]),
                Answer(0x0077_37c0, &[Sample(11)]),
            ],
            &[
                Arguments(&[Bits(0x3f80_0000), Bits(0x3f80_0000)]),
                Set32(Global(0x011d_96c0), Bits(1)),
                Answer(0x00ad_8ce0, &[Bits(1)]),
                Answer(0x0077_37c0, &[Sample(11)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hudmainmenu_update_in_order_2_paths() {
    Diff::new(entry!(
        0x0077_f420,
        menu_navigation::hudmainmenu_update_in_order_2(u8)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Zero]),
                Region(2, 0x250),
                Set32(Global(0x011d_96c0), At(2)),
                Set32(Member(2, 0x1bc), Bits(1)),
                Answer(0x0082_5c00, &[Sample(1)]),
                Answer(0x0070_0320, &[Sample(6)]),
            ],
            &[
                Arguments(&[Zero]),
                Region(2, 0x250),
                Set32(Global(0x011d_96c0), At(2)),
                Set32(Member(2, 0x1bc), Zero),
                Answer(0x0082_5c00, &[Sample(1)]),
            ],
            &[
                Arguments(&[Bits(1)]),
                Region(2, 0x250),
                Set32(Global(0x011d_96c0), At(2)),
                Set32(Member(2, 0x1bc), Bits(1)),
                Answer(0x0082_5c00, &[Sample(1)]),
                Answer(0x0070_0320, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hudmainmenu_update_in_order_3_paths() {
    Diff::new(entry!(
        0x0077_f490,
        menu_navigation::hudmainmenu_update_in_order_3(u8)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Zero]),
                Region(2, 0x254),
                Set32(Global(0x011d_96c0), At(2)),
                Set32(Member(2, 0x1bc), Bits(8)),
                Answer(0x0082_5c00, &[Sample(1)]),
                Answer(0x0070_0320, &[Sample(6)]),
            ],
            &[
                Arguments(&[Zero]),
                Region(2, 0x254),
                Set32(Global(0x011d_96c0), At(2)),
                Set32(Member(2, 0x1bc), Zero),
                Answer(0x0082_5c00, &[Sample(1)]),
            ],
            &[
                Arguments(&[Bits(1)]),
                Region(2, 0x254),
                Set32(Global(0x011d_96c0), At(2)),
                Set32(Member(2, 0x1bc), Bits(8)),
                Answer(0x0082_5c00, &[Sample(1)]),
                Answer(0x0070_0320, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn inventory_menu_load_page_state_paths() {
    Diff::new(entry!(
        0x0078_00c0,
        menu_navigation::inventory_menu_load_page_state()
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Region(1, 0xa0),
                Set32(Global(0x011d_9eb8), Sample(0)),
                Set32(Global(0x011d_9ea4), At(1)),
                Set32(Member(1, 0x84), Bits(2)),
                Answer(0x00a0_1230, &[Zero]),
                Answer(0x0078_32e0, &[Sample(7)]),
            ],
            &[
                Arguments(&[]),
                Region(1, 0xb8),
                Set32(Global(0x011d_9eb8), Sample(0)),
                Set32(Global(0x011d_9ea4), At(1)),
                Answer(0x00a0_1230, &[Bits(1)]),
                Answer(0x0078_32e0, &[Sample(7)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn level_up_menu_attach_tile_by_id_paths() {
    Diff::new(entry!(
        0x0078_4b90,
        menu_navigation::level_up_menu_attach_tile_by_id(Ptr, i32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[
                Bits(0x9f69_dc28),
                Bits(0x5c25_81e0),
                Sample(2),
            ])],
            &[Arguments(&[
                Bits(0x9f69_dc28),
                Bits(0xdc25_81e0),
                Sample(2),
            ])],
            &[Arguments(&[At(0), Bits(4), Sample(2)]), Region(0, 0x40)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn loading_menu_attach_tile_by_id_paths() {
    Diff::new(entry!(
        0x0078_8740,
        menu_navigation::loading_menu_attach_tile_by_id(Ptr, i32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[Bits(0xac58_0218), Bits(0xb4e9_ff63), Bits(8)])],
            &[Arguments(&[Bits(0xac58_0218), Bits(0xb4e9_ff63), Zero])],
            &[Arguments(&[
                Bits(0xac58_0218),
                Bits(0x74e9_ff63),
                Bits(0x100),
            ])],
            &[Arguments(&[At(0), Bits(4), Bits(0x100)]), Region(0, 0x3c)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn loadingmenu_invoke_load_screen_type_folded_paths() {
    Diff::new(entry!(
        0x0078_afc0,
        menu_navigation::loadingmenu_invoke_load_screen_type_folded(Ptr, u32, f32, i32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Bits(1), Sample(2), Sample(3)]),
                Answer(0x0045_8110, &[Zero]),
            ],
            &[
                Arguments(&[Zero, Bits(1), Sample(2), Sample(3)]),
                Answer(0x0045_8110, &[Bits(0x80)]),
                Answer(0x005f_36f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2), Sample(3)]),
                Region(0, 0x1dc),
                Region(5, 4),
                Set32(Member(0, 0x1d8), At(5)),
                Set32(Member(5, 0), Zero),
                Answer(0x0045_8110, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2), Sample(3)]),
                Region(0, 0x1dc),
                Set32(Member(0, 0x1d8), Zero),
                Set32(Member(0, 0x1d0), Zero),
                Answer(0x0045_8110, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2), Sample(3)]),
                Region(0, 0x1dc),
                Set32(Member(0, 0x1d8), Zero),
                Set32(Member(0, 0x1d0), Bits(1)),
                Answer(0x0045_8110, &[Bits(0x80)]),
                Answer(0x005f_36f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2), Sample(3)]),
                Region(0, 0x1dc),
                Set32(Member(0, 0x1d8), Zero),
                Set32(Member(0, 0x1d0), Bits(1)),
                Answer(0x0045_8110, &[Bits(0x80)]),
                Answer(0x005f_36f0, &[Bits(1)]),
                Answer(0x005a_7130, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2), Sample(3)]),
                Region(0, 0x1dc),
                Set32(Member(0, 0x1d8), Zero),
                Set32(Member(0, 0x1d0), Bits(1)),
                Answer(0x0045_8110, &[Bits(0x80)]),
                Answer(0x005f_36f0, &[Bits(1)]),
                Answer(0x005a_7130, &[Bits(1)]),
                Answer(0x0078_b360, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2), Sample(3)]),
                Region(0, 0x1dc),
                Set32(Member(0, 0x1d8), Zero),
                Set32(Member(0, 0x1d0), Bits(1)),
                Answer(0x0045_8110, &[Bits(0x80)]),
                Answer(0x005f_36f0, &[Bits(1)]),
                Answer(0x005a_7130, &[Bits(2)]),
                Answer(0x0078_b190, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2), Sample(3)]),
                Region(0, 0x1dc),
                Set32(Member(0, 0x1d8), Zero),
                Set32(Member(0, 0x1d0), Bits(1)),
                Answer(0x0045_8110, &[Bits(0x80)]),
                Answer(0x005f_36f0, &[Bits(1)]),
                Answer(0x005a_7130, &[Bits(3)]),
                Answer(0x0078_b220, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2), Sample(3)]),
                Region(0, 0x1dc),
                Set32(Member(0, 0x1d8), Zero),
                Set32(Member(0, 0x1d0), Bits(1)),
                Answer(0x0045_8110, &[Bits(0x80)]),
                Answer(0x005f_36f0, &[Bits(1)]),
                Answer(0x005a_7130, &[Bits(4)]),
                Answer(0x0078_b100, &[Sample(13)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn loadingmenu_update_load_screen_type_folded_paths() {
    Diff::new(entry!(
        0x0078_bb60,
        menu_navigation::loadingmenu_update_load_screen_type_folded(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)]), Answer(0x0045_8110, &[Zero])],
            &[
                Arguments(&[Zero, Bits(1)]),
                Set8(Global(0x011a_0296), Sample(14)),
                Answer(0x0045_8110, &[Bits(1)]),
                Answer(0x005f_36f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1dc),
                Set32(Member(0, 0x1d8), Zero),
                Set32(Member(0, 0x1d0), Zero),
                Answer(0x0045_8110, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1dc),
                Region(3, 4),
                Set32(Member(0, 0x1d8), At(3)),
                Set32(Member(3, 0), Zero),
                Answer(0x0045_8110, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1dc),
                Set32(Member(0, 0x1d8), Zero),
                Set32(Member(0, 0x1d0), Bits(1)),
                Set8(Global(0x011a_0296), Sample(14)),
                Answer(0x0045_8110, &[Bits(1)]),
                Answer(0x005f_36f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1dc),
                Set32(Member(0, 0x1d8), Zero),
                Set32(Member(0, 0x1d0), Bits(1)),
                Set8(Global(0x011a_0296), Sample(14)),
                Answer(0x0045_8110, &[Bits(1)]),
                Answer(0x005f_36f0, &[Bits(1)]),
                Answer(0x0078_bc60, &[Sample(7)]),
                Answer(0x0078_b9b0, &[Sample(8)]),
                Answer(0x005a_7130, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1dc),
                Set32(Member(0, 0x1d8), Zero),
                Set32(Member(0, 0x1d0), Bits(1)),
                Set8(Global(0x011a_0296), Sample(14)),
                Answer(0x0045_8110, &[Bits(1)]),
                Answer(0x005f_36f0, &[Bits(1)]),
                Answer(0x0078_bc60, &[Sample(7)]),
                Answer(0x0078_b9b0, &[Sample(8)]),
                Answer(0x005a_7130, &[Bits(1)]),
                Answer(0x0078_c210, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1dc),
                Set32(Member(0, 0x1d8), Zero),
                Set32(Member(0, 0x1d0), Bits(1)),
                Set8(Global(0x011a_0296), Sample(14)),
                Answer(0x0045_8110, &[Bits(1)]),
                Answer(0x005f_36f0, &[Bits(1)]),
                Answer(0x0078_bc60, &[Sample(7)]),
                Answer(0x0078_b9b0, &[Sample(8)]),
                Answer(0x005a_7130, &[Bits(2)]),
                Answer(0x0078_bf80, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1dc),
                Set32(Member(0, 0x1d8), Zero),
                Set32(Member(0, 0x1d0), Bits(1)),
                Set8(Global(0x011a_0296), Sample(14)),
                Answer(0x0045_8110, &[Bits(1)]),
                Answer(0x005f_36f0, &[Bits(1)]),
                Answer(0x0078_bc60, &[Sample(7)]),
                Answer(0x0078_b9b0, &[Sample(8)]),
                Answer(0x005a_7130, &[Bits(3)]),
                Answer(0x0078_c770, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1dc),
                Set32(Member(0, 0x1d8), Zero),
                Set32(Member(0, 0x1d0), Bits(1)),
                Set8(Global(0x011a_0296), Sample(14)),
                Answer(0x0045_8110, &[Bits(1)]),
                Answer(0x005f_36f0, &[Bits(1)]),
                Answer(0x0078_bc60, &[Sample(7)]),
                Answer(0x0078_b9b0, &[Sample(8)]),
                Answer(0x005a_7130, &[Bits(4)]),
                Answer(0x0078_bc80, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn love_tester_menu_close_callback_paths() {
    Diff::new(entry!(
        0x0079_5ce0,
        menu_navigation::love_tester_menu_close_callback(u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x5c),
                Set32(Global(0x011d_a2c8), At(1)),
                Set32(Member(1, 0x58), Zero),
                Answer(0x0079_4d80, &[Zero]),
                Answer(0x0045_3a70, &[Sample(4)]),
                Answer(0x00ad_7550, &[Sample(5)]),
                Answer(0x00ad_8830, &[Sample(6)]),
                Answer(0x0048_3710, &[Sample(7)]),
                Answer(0x0079_17a0, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_a2c8), Zero),
                Answer(0x0045_3a70, &[Sample(9)]),
                Answer(0x00ad_7550, &[Sample(10)]),
                Answer(0x00ad_8830, &[Sample(11)]),
                Answer(0x0048_3710, &[Sample(12)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x5c),
                Set32(Global(0x011d_a2c8), At(1)),
                Set32(Member(1, 0x58), Zero),
                Answer(0x0079_4d80, &[Bits(1)]),
                Answer(0x0045_3a70, &[Sample(9)]),
                Answer(0x00ad_7550, &[Sample(10)]),
                Answer(0x00ad_8830, &[Sample(11)]),
                Answer(0x0048_3710, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn sleep_wait_menu_attach_tile_by_id_paths() {
    Diff::new(entry!(
        0x007a_8ab0,
        menu_navigation::sleep_wait_menu_attach_tile_by_id(Ptr, i32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(0x4000_0000), Sample(2)])],
            &[Arguments(&[Zero, Bits(0xc000_0000), Sample(2)])],
            &[Arguments(&[At(0), Bits(4), Sample(2)]), Region(0, 0x3c)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn race_sex_menu_attach_tile_by_id_paths() {
    Diff::new(entry!(
        0x007a_c500,
        menu_navigation::race_sex_menu_attach_tile_by_id(Ptr, i32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[
                Bits(0xbbc4_8188),
                Bits(0x590e_df63),
                Sample(2),
            ])],
            &[Arguments(&[
                Bits(0xbbc4_8188),
                Bits(0xd90e_df63),
                Sample(2),
            ])],
            &[Arguments(&[At(0), Bits(4), Sample(2)]), Region(0, 0x8c)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn racesexmenu_invoke_base_value_603_b50_paths() {
    Diff::new(entry!(
        0x007b_1ca0,
        menu_navigation::racesexmenu_invoke_base_value_603_b50(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdc),
                Answer(0x0060_3b50, &[Sample(2)]),
                Answer(0x005f_dfa0, &[Zero]),
                Answer(0x005f_0cc0, &[Sample(4)]),
                Answer(0x004a_c110, &[Sample(5), Sample(7), Sample(27)]),
                Answer(0x0061_3870, &[Bits(2)]),
                Answer(0x0045_bb80, &[Bits(1)]),
                Answer(0x0060_31e0, &[Sample(23)]),
                Answer(0x007b_2b50, &[Sample(24)]),
                Answer(0x0060_2150, &[Sample(25)]),
                Answer(0x005f_c5f0, &[Zero]),
                Answer(0x007b_1e50, &[Sample(28)]),
                Answer(0x0060_3200, &[Sample(29)]),
                Answer(0x007b_27c0, &[Sample(30)]),
                Answer(0x007a_dc60, &[Sample(31), Sample(32)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdc),
                Answer(0x0060_3b50, &[Sample(2)]),
                Answer(0x005f_dfa0, &[Bits(0x40)]),
                Answer(0x0060_2150, &[Sample(25)]),
                Answer(0x005f_c5f0, &[Zero]),
                Answer(0x004a_c110, &[Sample(27)]),
                Answer(0x007b_1e50, &[Sample(28)]),
                Answer(0x0060_3200, &[Sample(29)]),
                Answer(0x007b_27c0, &[Sample(30)]),
                Answer(0x007a_dc60, &[Sample(31), Sample(32)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdc),
                Region(8, 8),
                Region(15, 8),
                Set32(Member(8, 0), Bits(0x1000_0000)),
                Set32(Member(8, 4), At(15)),
                Set32(Member(15, 0), Bits(1)),
                Set32(Member(15, 4), Zero),
                Answer(0x0060_3b50, &[Sample(2)]),
                Answer(0x005f_dfa0, &[Zero]),
                Answer(0x005f_0cc0, &[Sample(4), Bits(1), Bits(1), Bits(1), Zero]),
                Answer(0x004a_c110, &[Sample(5), Sample(7), Sample(27)]),
                Answer(0x0061_3870, &[Zero]),
                Answer(0x0045_bb80, &[At(8)]),
                Answer(0x005f_df40, &[Bits(1), Bits(1)]),
                Answer(0x005f_df80, &[Zero]),
                Answer(0x0060_31e0, &[Sample(23)]),
                Answer(0x007b_2b50, &[Sample(24)]),
                Answer(0x0060_2150, &[Sample(25)]),
                Answer(0x005f_c5f0, &[Zero]),
                Answer(0x007b_1e50, &[Sample(28)]),
                Answer(0x0060_3200, &[Sample(29)]),
                Answer(0x007b_27c0, &[Sample(30)]),
                Answer(0x007a_dc60, &[Sample(31), Sample(32)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdc),
                Region(8, 4),
                Set32(Member(8, 0), Zero),
                Answer(0x0060_3b50, &[Sample(2)]),
                Answer(0x005f_dfa0, &[Zero]),
                Answer(0x005f_0cc0, &[Sample(4)]),
                Answer(0x004a_c110, &[Sample(5), Sample(7), Sample(27)]),
                Answer(0x0061_3870, &[Zero]),
                Answer(0x0045_bb80, &[At(8)]),
                Answer(0x0060_31e0, &[Sample(23)]),
                Answer(0x007b_2b50, &[Sample(24)]),
                Answer(0x0060_2150, &[Sample(25)]),
                Answer(0x005f_c5f0, &[Zero]),
                Answer(0x007b_1e50, &[Sample(28)]),
                Answer(0x0060_3200, &[Sample(29)]),
                Answer(0x007b_27c0, &[Sample(30)]),
                Answer(0x007a_dc60, &[Sample(31), Sample(32)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdc),
                Region(8, 8),
                Region(15, 8),
                Set32(Member(8, 0), Bits(0x8000_0000)),
                Set32(Member(8, 4), At(15)),
                Set32(Member(15, 0), Bits(1)),
                Set32(Member(15, 4), Zero),
                Answer(0x0060_3b50, &[Sample(2)]),
                Answer(0x005f_dfa0, &[Zero]),
                Answer(0x005f_0cc0, &[Sample(4)]),
                Answer(0x004a_c110, &[Sample(5), Sample(7), Sample(27)]),
                Answer(0x0061_3870, &[Zero]),
                Answer(0x0045_bb80, &[At(8)]),
                Answer(0x005f_df40, &[Zero, Zero]),
                Answer(0x0060_31e0, &[Sample(23)]),
                Answer(0x007b_2b50, &[Sample(24)]),
                Answer(0x0060_2150, &[Sample(25)]),
                Answer(0x005f_c5f0, &[Zero]),
                Answer(0x007b_1e50, &[Sample(28)]),
                Answer(0x0060_3200, &[Sample(29)]),
                Answer(0x007b_27c0, &[Sample(30)]),
                Answer(0x007a_dc60, &[Sample(31), Sample(32)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdc),
                Region(8, 8),
                Region(15, 8),
                Set32(Member(8, 0), Bits(0x8000_0000)),
                Set32(Member(8, 4), At(15)),
                Set32(Member(15, 0), Bits(1)),
                Set32(Member(15, 4), Zero),
                Answer(0x0060_3b50, &[Sample(2)]),
                Answer(0x005f_dfa0, &[Zero]),
                Answer(0x005f_0cc0, &[Sample(4), Zero, Bits(0x4000_0001)]),
                Answer(0x004a_c110, &[Sample(5), Sample(7), Sample(27)]),
                Answer(0x0061_3870, &[Zero]),
                Answer(0x0045_bb80, &[At(8)]),
                Answer(0x005f_df40, &[Bits(0x80), Zero]),
                Answer(0x005f_df60, &[Zero]),
                Answer(0x0060_31e0, &[Sample(23)]),
                Answer(0x007b_2b50, &[Sample(24)]),
                Answer(0x0060_2150, &[Sample(25)]),
                Answer(0x005f_c5f0, &[Zero]),
                Answer(0x007b_1e50, &[Sample(28)]),
                Answer(0x0060_3200, &[Sample(29)]),
                Answer(0x007b_27c0, &[Sample(30)]),
                Answer(0x007a_dc60, &[Sample(31), Sample(32)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdc),
                Region(8, 8),
                Region(15, 8),
                Set32(Member(8, 0), Bits(0x8000_0000)),
                Set32(Member(8, 4), At(15)),
                Set32(Member(15, 0), Bits(1)),
                Set32(Member(15, 4), Zero),
                Answer(0x0060_3b50, &[Sample(2)]),
                Answer(0x005f_dfa0, &[Zero]),
                Answer(0x005f_0cc0, &[Sample(4), Bits(0x8000_0000), Bits(1), Zero]),
                Answer(0x004a_c110, &[Sample(5), Sample(7), Sample(27)]),
                Answer(0x0061_3870, &[Zero]),
                Answer(0x0045_bb80, &[At(8)]),
                Answer(0x005f_df40, &[Bits(0x80), Bits(0x80)]),
                Answer(0x005f_df80, &[Zero]),
                Answer(0x005f_df60, &[Bits(1)]),
                Answer(0x0060_31e0, &[Sample(23)]),
                Answer(0x007b_2b50, &[Sample(24)]),
                Answer(0x0060_2150, &[Sample(25)]),
                Answer(0x005f_c5f0, &[Zero]),
                Answer(0x007b_1e50, &[Sample(28)]),
                Answer(0x0060_3200, &[Sample(29)]),
                Answer(0x007b_27c0, &[Sample(30)]),
                Answer(0x007a_dc60, &[Sample(31), Sample(32)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdc),
                Region(8, 8),
                Region(15, 8),
                Set32(Member(8, 0), Bits(0x8000_0000)),
                Set32(Member(8, 4), At(15)),
                Set32(Member(15, 0), Bits(1)),
                Set32(Member(15, 4), Zero),
                Answer(0x0060_3b50, &[Sample(2)]),
                Answer(0x005f_dfa0, &[Zero]),
                Answer(0x005f_0cc0, &[Sample(4), Bits(0x8000_0000), Bits(1), Zero]),
                Answer(0x004a_c110, &[Sample(5), Sample(7)]),
                Answer(0x0061_3870, &[Zero]),
                Answer(0x0045_bb80, &[At(8)]),
                Answer(0x005f_df40, &[Bits(0x80), Bits(0x80)]),
                Answer(0x005f_df80, &[Zero]),
                Answer(0x005f_df60, &[Bits(1)]),
                Answer(0x0060_31e0, &[Sample(23)]),
                Answer(0x007b_2b50, &[Sample(24)]),
                Answer(0x0060_2150, &[Sample(25)]),
                Answer(0x005f_c5f0, &[Bits(0x40)]),
                Answer(0x007a_dc60, &[Sample(31), Sample(32)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn sleep_wait_menu_set_time_text_paths() {
    Diff::new(entry!(
        0x007c_0000,
        menu_navigation::sleep_wait_menu_set_time_text(Ptr)
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(15, 4),
                Region(0, 0x38),
                Set32(Global(0x0101_2638), Sample(3)),
                Set32(Global(0x0101_263c), Sample(4)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set32(Global(0x0101_2070), Zero),
                Set32(Global(0x0101_2074), Zero),
                Set32(Global(0x0103_5708), Zero),
                Set32(Global(0x0103_570c), Zero),
                Set32(Global(0x0103_5710), Zero),
                Set32(Global(0x0103_5714), Zero),
                Answer(0x0086_7da0, &[Zero]),
                Answer(0x00ec_62c0, &[Sample(2), Sample(5)]),
                Answer(0x0040_3df0, &[Sample(14)]),
                Answer(0x0086_7970, &[At(15)]),
                Answer(0x0086_7f10, &[Sample(17)]),
                Answer(0x0040_6d00, &[Sample(18)]),
                Answer(0x0040_37d0, &[Sample(19)]),
                Answer(0x00a0_1350, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(15, 4),
                Region(0, 0x38),
                Set32(Global(0x0101_2638), Sample(3)),
                Set32(Global(0x0101_263c), Sample(4)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set32(Global(0x0101_2070), Zero),
                Set32(Global(0x0101_2074), Zero),
                Set32(Global(0x0103_5708), Zero),
                Set32(Global(0x0103_570c), Zero),
                Set32(Global(0x0103_5710), Zero),
                Set32(Global(0x0103_5714), Zero),
                Answer(0x0086_7da0, &[Bits(0xbf80_0000)]),
                Answer(0x00ec_62c0, &[Sample(2), Sample(5)]),
                Answer(0x0040_3df0, &[Sample(14)]),
                Answer(0x0086_7970, &[At(15)]),
                Answer(0x0086_7f10, &[Sample(17)]),
                Answer(0x0040_6d00, &[Sample(18)]),
                Answer(0x0040_37d0, &[Sample(19)]),
                Answer(0x00a0_1350, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(15, 4),
                Region(0, 0x38),
                Set32(Global(0x0101_2638), Sample(3)),
                Set32(Global(0x0101_263c), Sample(4)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set32(Global(0x0101_2070), Zero),
                Set32(Global(0x0101_2074), Bits(0x3ff0_0000)),
                Set32(Global(0x0103_5708), Zero),
                Set32(Global(0x0103_570c), Zero),
                Set32(Global(0x0103_5710), Zero),
                Set32(Global(0x0103_5714), Zero),
                Answer(0x0086_7da0, &[Zero]),
                Answer(0x00ec_62c0, &[Sample(2), Sample(5)]),
                Answer(0x0040_3df0, &[Sample(14)]),
                Answer(0x0086_7970, &[At(15)]),
                Answer(0x0086_7f10, &[Sample(17)]),
                Answer(0x0040_6d00, &[Sample(18)]),
                Answer(0x0040_37d0, &[Sample(19)]),
                Answer(0x00a0_1350, &[Sample(21)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn sleep_wait_menu_do_idle_paths() {
    Diff::new(entry!(
        0x007c_03a0,
        menu_navigation::sleep_wait_menu_do_idle(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x4c),
                Set32(Global(0x011d_a918), Sample(1)),
                Set32(Member(0, 0x48), Zero),
                Answer(0x00a0_11b0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x4c),
                Set32(Global(0x011d_a918), Sample(1)),
                Set32(Member(0, 0x48), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set32(Global(0x0101_2070), Sample(12)),
                Set32(Global(0x0101_2074), Sample(13)),
                Answer(0x00a0_11b0, &[Bits(0x3f80_0000), Zero]),
                Answer(0x00a0_1230, &[Zero]),
                Answer(0x0040_3df0, &[Sample(11)]),
                Answer(0x0040_6d90, &[Sample(14)]),
                Answer(0x0040_6d00, &[Sample(15)]),
                Answer(0x00a0_1350, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x4c),
                Set32(Global(0x011d_a918), Sample(1)),
                Set32(Member(0, 0x48), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set32(Global(0x0101_2070), Sample(12)),
                Set32(Global(0x0101_2074), Sample(13)),
                Answer(0x00a0_11b0, &[Bits(0x3f80_0000), Zero]),
                Answer(0x00a0_1230, &[Bits(1)]),
                Answer(0x0070_6f30, &[Sample(7)]),
                Answer(0x0040_3df0, &[Sample(11)]),
                Answer(0x0040_6d90, &[Sample(14)]),
                Answer(0x0040_6d00, &[Sample(15)]),
                Answer(0x00a0_1350, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x4c),
                Set32(Global(0x011d_a918), Sample(1)),
                Set32(Member(0, 0x48), Bits(0x4000_0000)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0xc000_0000)),
                Set32(Global(0x0101_2070), Sample(12)),
                Set32(Global(0x0101_2074), Sample(13)),
                Answer(0x00a0_11b0, &[Zero, Bits(0x4040_0000)]),
                Answer(0x00a0_1230, &[Zero]),
                Answer(0x0040_3df0, &[Sample(11)]),
                Answer(0x0040_6d90, &[Sample(14)]),
                Answer(0x0040_6d00, &[Sample(15)]),
                Answer(0x00a0_1350, &[Sample(17)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn slot_machine_menu_attach_tile_by_id_paths() {
    Diff::new(entry!(
        0x007c_0810,
        menu_navigation::slot_machine_menu_attach_tile_by_id(Ptr, i32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[
                Bits(0xcfab_5080),
                Bits(0x5c15_2b89),
                Sample(2),
            ])],
            &[Arguments(&[
                Bits(0xcfab_5080),
                Bits(0xdc15_2b89),
                Sample(2),
            ])],
            &[Arguments(&[At(0), Bits(4), Sample(2)]), Region(0, 0xb4)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn specialbookmenu_query_interface_test_paths() {
    Diff::new(
        entry!(0x007c_a030, menu_navigation::specialbookmenu_query_interface_test(Ptr) -> i32),
    )
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x4c),
                Set32(Member(0, 0x48), Bits(0x4000_0000)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x4c),
                Set32(Member(0, 0x48), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x4c),
                Set32(Member(0, 0x48), Bits(8)),
                Answer(0x004b_71d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x50),
                Set32(Member(0, 0x48), Bits(8)),
                Answer(0x004b_71d0, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn specialbookmenu_invoke_special_book_menu_paths() {
    Diff::new(entry!(
        0x007c_ac30,
        menu_navigation::specialbookmenu_invoke_special_book_menu(u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x5c),
                Set32(Global(0x011d_aa38), At(1)),
                Set32(Member(1, 0x58), Zero),
                Answer(0x0079_4d80, &[Zero]),
                Answer(0x007c_6120, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_aa38), Zero),
                Answer(0x0045_3a70, &[Sample(5)]),
                Answer(0x00ad_7550, &[Sample(6)]),
                Answer(0x00ad_8830, &[Sample(7)]),
                Answer(0x0048_3710, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x5c),
                Set32(Global(0x011d_aa38), At(1)),
                Set32(Member(1, 0x58), Zero),
                Answer(0x0079_4d80, &[Bits(1)]),
                Answer(0x0045_3a70, &[Sample(5)]),
                Answer(0x00ad_7550, &[Sample(6)]),
                Answer(0x00ad_8830, &[Sample(7)]),
                Answer(0x0048_3710, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn start_menu_attach_tile_by_id_paths() {
    Diff::new(entry!(
        0x007c_b4e0,
        menu_navigation::start_menu_attach_tile_by_id(Ptr, i32, Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[
                Bits(0x5edc_b3d8),
                Bits(0x7848_d2f7),
                Sample(2),
            ])],
            &[Arguments(&[
                Bits(0x5edc_b3d8),
                Bits(0xf848_d2f7),
                Sample(2),
            ])],
            &[Arguments(&[At(0), Bits(4), Sample(2)]), Region(0, 0x3c)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn start_menu_reset_to_defaults_paths() {
    Diff::new(entry!(
        0x007c_fdc0,
        menu_navigation::start_menu_reset_to_defaults(u32, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0x1c),
                Set32(Member(2, 0x14), Zero),
                Set32(Member(2, 0x18), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0x30),
                Set32(Member(2, 0x14), Zero),
                Set32(Member(2, 0x18), Bits(0x0040_0000)),
                Set32(Global(0x011d_aac0), Sample(5)),
                Set32(Member(2, 0x2c), Bits(0x00ff_3d00)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x007d_4ce0, &[Sample(6)]),
                Answer(0x00ff_3d00, &[Sample(8)]),
                Answer(0x0075_f6f0, &[Sample(9)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0x30),
                Set32(Member(2, 0x14), Zero),
                Set32(Member(2, 0x18), Bits(0x0040_0000)),
                Set32(Global(0x011d_aac0), Sample(5)),
                Set32(Member(2, 0x2c), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x007d_4ce0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn startmenu_update_in_order_paths() {
    Diff::new(entry!(
        0x007d_1840,
        menu_navigation::startmenu_update_in_order(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Bits(0x0020_0000)),
                Set32(Member(0, 0x14), Bits(0x0010_0000)),
                Set32(Member(0, 0x18), Zero),
                Set32(Global(0x011d_ac50), Zero),
                Answer(0x004a_4080, &[Zero]),
                Answer(0x0071_8b60, &[Sample(11)]),
                Answer(0x0071_90a0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Zero),
                Set32(Member(0, 0x14), Bits(0x0010_0000)),
                Set32(Member(0, 0x18), Zero),
                Set32(Global(0x011d_ac50), Zero),
                Answer(0x0071_8b60, &[Sample(11)]),
                Answer(0x0071_90a0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Global(0x011d_aac0), Bits(0x10)),
                Set32(Member(0, 0x14), Bits(1)),
                Set32(Global(0x011d_ac54), Bits(1)),
                Answer(0x004a_4080, &[Bits(0x80)]),
                Answer(0x0071_8b60, &[Sample(5)]),
                Answer(0x0071_9120, &[Sample(6)]),
                Answer(0x004b_7210, &[Sample(7)]),
                Answer(0x0058_6150, &[Sample(8)]),
                Answer(0x00a0_b350, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Global(0x011d_aac0), Zero),
                Set32(Member(0, 0x14), Bits(0x1000_0000)),
                Set32(Global(0x011d_ac54), Zero),
                Set32(Member(0, 0x18), Bits(2)),
                Set32(Global(0x011d_ac50), Zero),
                Set32(Member(0, 0x20), Bits(3)),
                Answer(0x0071_8b60, &[Sample(11), Sample(15)]),
                Answer(0x0071_90a0, &[Bits(0x400), Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Global(0x011d_aac0), Zero),
                Set32(Member(0, 0x14), Bits(0x9000_0000)),
                Set32(Global(0x011d_ac54), Bits(0x20)),
                Set32(Member(0, 0x18), Bits(2)),
                Set32(Global(0x011d_ac50), Zero),
                Set32(Member(0, 0x20), Bits(2)),
                Answer(0x0071_8b60, &[Sample(11), Sample(15)]),
                Answer(0x0071_90a0, &[Bits(0x400), Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn startmenu_update_argument_paths() {
    Diff::new(entry!(
        0x007d_1900,
        menu_navigation::startmenu_update_argument(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Bits(0x0200_0000)),
                Set32(Member(0, 0x14), Bits(0x0100_0000)),
                Set32(Member(0, 0x18), Zero),
                Set32(Global(0x011d_ac50), Zero),
                Answer(0x004a_4080, &[Zero]),
                Answer(0x0071_8b60, &[Sample(11)]),
                Answer(0x0071_90a0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Zero),
                Set32(Member(0, 0x14), Bits(0x0100_0000)),
                Set32(Member(0, 0x18), Zero),
                Set32(Global(0x011d_ac50), Zero),
                Answer(0x0071_8b60, &[Sample(11)]),
                Answer(0x0071_90a0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Global(0x011d_aac0), Bits(0x400)),
                Set32(Member(0, 0x14), Bits(1)),
                Set32(Global(0x011d_ac54), Bits(1)),
                Answer(0x004a_4080, &[Bits(0x20)]),
                Answer(0x0071_8b60, &[Sample(5)]),
                Answer(0x0071_9120, &[Sample(6)]),
                Answer(0x004b_7210, &[Sample(7)]),
                Answer(0x0058_6150, &[Sample(8)]),
                Answer(0x00a0_b350, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Global(0x011d_aac0), Zero),
                Set32(Member(0, 0x14), Bits(1)),
                Set32(Global(0x011d_ac54), Bits(1)),
                Set32(Member(0, 0x18), Bits(2)),
                Set32(Global(0x011d_ac50), Zero),
                Set32(Member(0, 0x20), Bits(2)),
                Answer(0x0071_8b60, &[Sample(11), Sample(15)]),
                Answer(0x0071_90a0, &[Bits(0x4000), Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn surgery_menu_set_animation_paths() {
    Diff::new(entry!(
        0x007e_5c80,
        menu_navigation::surgery_menu_set_animation(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xf0),
                Region(4, 0xe4),
                Set32(Global(0x011d_ada4), At(4)),
                Answer(0x00a5_c570, &[Bits(1)]),
                Answer(0x00a6_d2d0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xf0),
                Region(4, 0xe4),
                Set32(Global(0x011d_ada4), At(4)),
                Answer(0x00a5_c570, &[Zero]),
                Answer(0x00a6_d2d0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0xf0),
                Region(4, 0xe4),
                Set32(Global(0x011d_ada4), At(4)),
                Answer(0x00a5_c570, &[Bits(1)]),
                Answer(0x0043_8170, &[Sample(7)]),
                Answer(0x0047_a520, &[Zero]),
                Answer(0x0043_81b0, &[Sample(9)]),
                Answer(0x00a6_d2d0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Bits(2)]),
                Region(0, 0xf0),
                Region(4, 0xe4),
                Set32(Global(0x011d_ada4), At(4)),
                Answer(0x00a5_c570, &[Bits(1)]),
                Answer(0x0043_8170, &[Sample(7)]),
                Answer(0x0047_a520, &[Zero]),
                Answer(0x0043_81b0, &[Sample(9)]),
                Answer(0x00a6_d2d0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Bits(3)]),
                Region(0, 0xf0),
                Region(4, 0xe4),
                Set32(Global(0x011d_ada4), At(4)),
                Answer(0x00a5_c570, &[Bits(1)]),
                Answer(0x0043_8170, &[Sample(7)]),
                Answer(0x0047_a520, &[Zero]),
                Answer(0x0043_81b0, &[Sample(9)]),
                Answer(0x00a6_d2d0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0xf0),
                Region(4, 0xe4),
                Set32(Global(0x011d_ada4), At(4)),
                Answer(0x00a5_c570, &[Bits(1)]),
                Answer(0x0043_8170, &[Sample(7)]),
                Answer(0x0047_a520, &[Bits(1)]),
                Answer(0x0043_81b0, &[Sample(9)]),
                Answer(0x0048_fef0, &[Sample(10)]),
                Answer(0x0047_aab0, &[Sample(11)]),
                Answer(0x0047_aa40, &[Sample(12)]),
                Answer(0x0049_54c0, &[Sample(13)]),
                Answer(0x00a6_d2d0, &[Sample(14)]),
            ],
        ],
        true,
    )
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
}

#[test]
fn invoke_editor_display_text_paths() {
    Diff::new(entry!(
        0x007e_6700,
        menu_navigation::invoke_editor_display_text(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x5c),
                Set32(Member(0, 0x58), Bits(0x00ff_3d00)),
                Answer(0x0071_70a0, &[Sample(1)]),
                Answer(0x00a0_1350, &[Sample(3)]),
                Answer(0x0045_8b50, &[Sample(5)]),
                Answer(0x00ff_3d00, &[Sample(6)]),
                Answer(0x0070_0320, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x5c),
                Set32(Member(0, 0x58), Zero),
                Answer(0x0071_70a0, &[Sample(1)]),
                Answer(0x00a0_1350, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn trait_menu_attach_tile_by_id_paths() {
    Diff::new(entry!(
        0x007e_68b0,
        menu_navigation::trait_menu_attach_tile_by_id(Ptr, i32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[
                Bits(0x980d_3fd8),
                Bits(0x79fc_aff7),
                Sample(2),
            ])],
            &[Arguments(&[
                Bits(0x980d_3fd8),
                Bits(0xf9fc_aff7),
                Sample(2),
            ])],
            &[Arguments(&[At(0), Bits(4), Sample(2)]), Region(0, 0x3c)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn traitmenu_invoke_perk_requirements_met_paths() {
    Diff::new(entry!(
        0x007e_7670,
        menu_navigation::traitmenu_invoke_perk_requirements_met(u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011d_ea3c), Sample(2)),
                Set32(Global(0x0102_3cd8), Sample(6)),
                Set32(Global(0x011d_af70), Sample(7)),
                Answer(0x0078_5150, &[Bits(1)]),
                Answer(0x006a_abf0, &[Bits(0x81)]),
                Answer(0x0087_f9f0, &[Zero]),
                Answer(0x00a0_12d0, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011d_ea3c), Sample(2)),
                Set32(Global(0x0101_e704), Sample(6)),
                Set32(Global(0x011d_af70), Sample(7)),
                Answer(0x0078_5150, &[Zero]),
                Answer(0x00a0_12d0, &[Sample(8)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn trait_select_menu_attach_tile_by_id_paths() {
    Diff::new(entry!(
        0x007e_7ad0,
        menu_navigation::trait_select_menu_attach_tile_by_id(Ptr, i32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[
                Bits(0x7cf7_6d98),
                Bits(0x70c2_2487),
                Sample(2),
            ])],
            &[Arguments(&[
                Bits(0x7cf7_6d98),
                Bits(0xf0c2_2487),
                Sample(2),
            ])],
            &[Arguments(&[At(0), Bits(4), Sample(2)]), Region(0, 0x3c)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn trait_select_menu_do_click_paths() {
    Diff::new(entry!(
        0x007e_7e30,
        menu_navigation::trait_select_menu_do_click(Ptr, i32, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(0x8000_0000), Zero])],
            &[Arguments(&[Zero, Bits(0x8000_0000), Bits(0x8000_0000)])],
            &[Arguments(&[Zero, Bits(0x4000_0000), Zero])],
            &[
                Arguments(&[At(0), Bits(4), Zero]),
                Region(0, 0x3c),
                Answer(0x007e_8860, &[Sample(4)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0xe), Bits(0x8000_0000)]),
                Answer(0x0071_7280, &[Sample(5)]),
                Answer(0x007e_7de0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn traitselectmenu_set_limit_paths() {
    Diff::new(entry!(
        0x007e_8280,
        menu_navigation::traitselectmenu_set_limit(Ptr, i32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(0x8000_0000), Zero])],
            &[Arguments(&[Zero, Bits(0x8000_0000), Bits(0x8000_0000)])],
            &[Arguments(&[Zero, Bits(0x4000_0000), Zero])],
            &[Arguments(&[At(0), Bits(4), Zero]), Region(0, 0x3c)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn trait_select_menu_scroll_form_paths() {
    Diff::new(entry!(
        0x007e_8310,
        menu_navigation::trait_select_menu_scroll_form(Ptr, f32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x74),
                Set32(Member(0, 0x70), Zero),
                Set32(Global(0x0101_2070), Zero),
                Set32(Global(0x0101_2074), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Answer(0x00a0_9030, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x74),
                Set32(Member(0, 0x70), Zero),
                Set32(Global(0x0101_2070), Zero),
                Set32(Global(0x0101_2074), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set32(Member(0, 0x64), Zero),
                Set32(Member(0, 0x5c), Zero),
                Answer(0x00a0_9030, &[Bits(1)]),
                Answer(
                    0x00a0_11b0,
                    &[Sample(8), Sample(9), Sample(10), Sample(11), Sample(12)],
                ),
                Answer(0x0070_6f30, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x74),
                Set32(Member(0, 0x70), Zero),
                Set32(Global(0x0101_2070), Zero),
                Set32(Global(0x0101_2074), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set32(Member(0, 0x64), Bits(1)),
                Set32(Member(0, 0x5c), Zero),
                Answer(0x00a0_9030, &[Bits(1)]),
                Answer(
                    0x00a0_11b0,
                    &[Sample(8), Sample(9), Sample(10), Sample(11), Sample(12)],
                ),
                Answer(0x00a0_12d0, &[Sample(14)]),
                Answer(0x0070_6f30, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x74),
                Set32(Member(0, 0x70), Zero),
                Set32(Global(0x0101_2070), Zero),
                Set32(Global(0x0101_2074), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set32(Member(0, 0x64), Zero),
                Set32(Member(0, 0x5c), Bits(1)),
                Set32(Global(0x0102_0758), Sample(18)),
                Set32(Global(0x0102_075c), Sample(19)),
                Answer(0x00a0_9030, &[Bits(1)]),
                Answer(
                    0x00a0_11b0,
                    &[Sample(8), Sample(9), Sample(10), Sample(11), Sample(12)],
                ),
                Answer(0x0070_6f30, &[Sample(15)]),
                Answer(0x00a0_1860, &[Sample(17), Sample(21)]),
                Answer(0x00a0_12d0, &[Sample(20)]),
                Answer(0x00a0_1290, &[Sample(22)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3f80_0000)]),
                Region(0, 0x74),
                Set32(Member(0, 0x70), Bits(0x3f80_0000)),
                Set32(Global(0x0101_2070), Zero),
                Set32(Global(0x0101_2074), Bits(0x3ff0_0000)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x3ff0_0000)),
                Answer(0x00a0_9030, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0xbf80_0000)]),
                Region(0, 0x74),
                Set32(Member(0, 0x70), Bits(0xbf80_0000)),
                Set32(Global(0x0101_2070), Zero),
                Set32(Global(0x0101_2074), Bits(0xbff0_0000)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0xbff0_0000)),
                Answer(0x00a0_9030, &[Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn vats_menu_do_still_down_paths() {
    Diff::new(entry!(
        0x007e_f8b0,
        menu_navigation::vats_menu_do_still_down(Ptr, u32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(2), Sample(2)]),
                Region(0, 0x110),
                Set8(Member(0, 0x10f), Bits(1)),
            ],
            &[Arguments(&[
                Bits(0x3430_0000),
                Bits(0x8000_0002),
                Sample(2),
            ])],
            &[
                Arguments(&[At(0), Bits(2), Sample(2)]),
                Region(0, 0x118),
                Set8(Member(0, 0x10f), Zero),
                Answer(0x0082_5c00, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Bits(3), Sample(2)]),
                Region(0, 0x111),
                Set8(Member(0, 0x110), Bits(1)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn vats_menu_get_vats_target_paths() {
    Diff::new(entry!(0x007f_3c90, menu_navigation::vats_menu_get_vats_target(Ptr, u32) -> u32))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero])],
                &[
                    Arguments(&[Sample(0), Bits(0x0200_0000)]),
                    Set32(Global(0x011d_b154), Zero),
                    Set32(Global(0x011d_b150), Zero),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x0001_0000)]),
                    Region(3, 4),
                    Region(2, 8),
                    Region(6, 4),
                    Set32(Global(0x011d_b154), At(2)),
                    Set32(Global(0x011d_b150), At(3)),
                    Set32(Member(3, 0), Bits(1)),
                    Set32(Member(2, 4), Zero),
                    Set32(Member(2, 0), At(6)),
                    Set32(Member(6, 0), Bits(0x0001_0000)),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x0001_0000)]),
                    Region(3, 4),
                    Region(2, 8),
                    Region(6, 4),
                    Set32(Global(0x011d_b154), At(2)),
                    Set32(Global(0x011d_b150), At(3)),
                    Set32(Member(3, 0), Bits(1)),
                    Set32(Member(2, 4), Zero),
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
fn vatsmenu_read_global_paths() {
    Diff::new(entry!(0x007f_4bb0, menu_navigation::vatsmenu_read_global() -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_b0d4), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 0x118),
                    Set32(Global(0x011d_b0d4), At(0)),
                    Set8(Member(0, 0x10f), Bits(1)),
                    Answer(0x0082_5c00, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn vatsmenu_read_global_2_paths() {
    Diff::new(entry!(0x007f_4c00, menu_navigation::vatsmenu_read_global_2() -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_b0d4), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 0x118),
                    Set32(Global(0x011d_b0d4), At(0)),
                    Set8(Member(0, 0x110), Bits(1)),
                    Answer(0x0082_5c00, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn fopipboymanager_invoke_value_paths() {
    Diff::new(entry!(
        0x007f_8a80,
        menu_navigation::fopipboymanager_invoke_value(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(2, 4),
                Region(11, 4),
                Region(13, 4),
                Region(14, 4),
                Region(27, 4),
                Region(29, 4),
                Set32(Member(2, 0), Zero),
                Set32(Member(11, 0), Zero),
                Set32(Member(13, 0), Zero),
                Set32(Member(14, 0), Zero),
                Set32(Global(0x0101_6248), Sample(26)),
                Answer(0x005c_5420, &[Zero]),
                Answer(
                    0x0040_3e20,
                    &[At(2), At(11), At(13), At(14), At(27), At(29)],
                ),
                Answer(0x004b_7210, &[Sample(31)]),
                Answer(0x0070_4370, &[Sample(32)]),
                Answer(0x007f_b150, &[Sample(33)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 4),
                Region(11, 4),
                Region(13, 4),
                Region(14, 4),
                Region(17, 4),
                Region(19, 4),
                Region(21, 4),
                Region(27, 4),
                Region(29, 4),
                Set32(Member(2, 0), Bits(0x3f80_0000)),
                Set32(Member(11, 0), Bits(0x3f80_0000)),
                Set32(Member(13, 0), Bits(0x3f80_0000)),
                Set32(Member(14, 0), Bits(0x3f80_0000)),
                Set32(Global(0x0101_6248), Sample(26)),
                Answer(0x005c_5420, &[Bits(0x3f80_0000)]),
                Answer(
                    0x0040_3e20,
                    &[
                        At(2),
                        At(11),
                        At(13),
                        At(14),
                        At(17),
                        At(19),
                        At(21),
                        At(27),
                        At(29),
                    ],
                ),
                Answer(0x004b_7210, &[Sample(23), Sample(31)]),
                Answer(0x0070_4370, &[Sample(24), Sample(32)]),
                Answer(0x007f_b2b0, &[Sample(25)]),
                Answer(0x007f_b150, &[Sample(33)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 4),
                Region(4, 4),
                Region(6, 4),
                Region(11, 4),
                Region(27, 4),
                Region(29, 4),
                Set32(Member(2, 0), Zero),
                Set32(Member(11, 0), Zero),
                Set32(Global(0x0101_6248), Sample(26)),
                Answer(0x005c_5420, &[Bits(0xbf80_0000)]),
                Answer(0x0040_3e20, &[At(2), At(4), At(6), At(11), At(27), At(29)]),
                Answer(0x004b_7210, &[Sample(8), Sample(31)]),
                Answer(0x0070_4370, &[Sample(9), Sample(32)]),
                Answer(0x007f_b250, &[Sample(10)]),
                Answer(0x007f_b150, &[Sample(33)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn forenderedmenu_update_float_function_paths() {
    Diff::new(entry!(
        0x007f_b3a0,
        menu_navigation::forenderedmenu_update_float_function(Ptr, f32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x8c),
                Set32(Member(0, 0x78), Zero),
                Set32(Member(0, 0x7c), Zero),
                Answer(0x004e_44d0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xbf80_0000)]),
                Region(0, 0x80),
                Set32(Member(0, 0x78), Bits(0xbf80_0000)),
                Set32(Member(0, 0x7c), Bits(0xbf80_0000)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn forenderedmenu_initialize_offset_paths() {
    Diff::new(entry!(
        0x007f_b420,
        menu_navigation::forenderedmenu_initialize_offset(Ptr, f32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x60),
                Set32(Member(0, 0x50), Zero),
                Set32(Member(0, 0x54), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0xbf80_0000)]),
                Region(0, 0x58),
                Set32(Member(0, 0x50), Bits(0xbf80_0000)),
                Set32(Member(0, 0x54), Bits(0xbf80_0000)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn forenderedmenu_update_wrap_paths() {
    Diff::new(entry!(
        0x007f_b480,
        menu_navigation::forenderedmenu_update_wrap(Ptr, f32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x74),
                Set32(Member(0, 0x64), Zero),
                Set32(Member(0, 0x68), Zero),
                Set32(Member(0, 0x6c), Zero),
                Set32(Global(0x0101_2070), Zero),
                Set32(Global(0x0101_2074), Zero),
                Answer(0x0040_4040, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3f80_0000)]),
                Region(0, 0x74),
                Set32(Member(0, 0x64), Bits(0x3f80_0000)),
                Set32(Member(0, 0x68), Bits(0x3f80_0000)),
                Set32(Member(0, 0x6c), Bits(0x3f80_0000)),
                Set32(Global(0x0101_2070), Zero),
                Set32(Global(0x0101_2074), Bits(0x3ff0_0000)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x3ff0_0000)),
                Answer(0x0040_4040, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xbf80_0000)]),
                Region(0, 0x6c),
                Set32(Member(0, 0x64), Bits(0xbf80_0000)),
                Set32(Member(0, 0x68), Bits(0xbf80_0000)),
                Set32(Global(0x0101_b2d0), Sample(5)),
                Set32(Global(0x0101_81bc), Sample(6)),
                Answer(0x007f_b2b0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x74),
                Set32(Member(0, 0x64), Zero),
                Set32(Member(0, 0x68), Zero),
                Set32(Member(0, 0x6c), Zero),
                Set32(Global(0x0101_2070), Zero),
                Set32(Global(0x0101_2074), Bits(0x3ff0_0000)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn forenderedterminal_invoke_menu_root_paths() {
    Diff::new(entry!(
        0x007f_f7c0,
        menu_navigation::forenderedterminal_invoke_menu_root(Ptr, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Answer(0x0063_d040, &[Bits(1)]),
                Answer(0x0044_0460, &[Sample(5)]),
                Answer(0x0043_d410, &[Sample(6)]),
                Answer(0x00a5_9c60, &[Sample(7)]),
                Answer(0x007f_ba00, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Answer(0x0063_d040, &[Zero]),
                Answer(0x007f_ba00, &[Sample(8)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn forenderedterminal_invoke_menu_root_2_paths() {
    Diff::new(entry!(
        0x007f_f900,
        menu_navigation::forenderedterminal_invoke_menu_root_2(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0063_d040, &[Zero])],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x0107_8bb0), Sample(2)),
                Answer(0x0063_d040, &[Bits(1)]),
                Answer(0x004b_c1f0, &[Sample(3)]),
                Answer(0x0043_d410, &[Sample(4)]),
                Answer(0x00a5_9c60, &[Sample(5)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn forenderedterminal_invoke_menu_root_3_paths() {
    Diff::new(entry!(
        0x007f_fdb0,
        menu_navigation::forenderedterminal_invoke_menu_root_3(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0063_d040, &[Zero])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0063_d040, &[Bits(1)]),
                Answer(0x0044_0460, &[Sample(2)]),
                Answer(0x0043_d410, &[Sample(3)]),
                Answer(0x00a5_9c60, &[Sample(4)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn char_gen_menu_init_attribute_list_paths() {
    Diff::new(entry!(
        0x0075_39a0,
        menu_navigation::char_gen_menu_init_attribute_list(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x55),
                Set8(Member(0, 0x54), Zero),
                Set32(Global(0x0107_1c84), Sample(6)),
                Answer(0x0075_a0d0, &[Sample(5)]),
                Answer(0x00a0_12d0, &[Sample(7)]),
                Slot(0, 0x34, &[Sample(8)]),
                Answer(0x004b_7210, &[Sample(9)]),
                Answer(0x0071_8630, &[Sample(10)]),
                Answer(0x0066_ecf0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x55),
                Set8(Member(0, 0x54), Bits(0x80)),
                Set32(Global(0x0107_1c84), Sample(6)),
                Answer(0x0075_a0d0, &[Sample(5)]),
                Answer(0x00a0_12d0, &[Sample(7)]),
                Slot(0, 0x34, &[Sample(8)]),
                Answer(0x004b_7210, &[Sample(9)]),
                Answer(0x0071_8630, &[Sample(10)]),
                Answer(0x0066_ecf0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x55),
                Region(15, 0xa8),
                Set8(Member(0, 0x54), Bits(0x80)),
                Set32(Global(0x0107_1c84), Sample(6)),
                Set32(Global(0x011d_ea3c), At(15)),
                Set32(Global(0x011d_9210), Sample(18)),
                Set32(Global(0x011d_9224), Sample(20)),
                Answer(0x0075_a0d0, &[Sample(5)]),
                Answer(0x00a0_12d0, &[Sample(7), Sample(21), Sample(30)]),
                Slot(0, 0x34, &[Sample(8)]),
                Answer(0x004b_7210, &[Sample(9)]),
                Answer(0x0071_8630, &[Sample(10)]),
                Answer(0x0066_ecf0, &[Bits(0x8000_0000), Bits(9), Bits(1)]),
                Answer(0x0066_ec10, &[Sample(12), Sample(24)]),
                Answer(0x0066_e950, &[Sample(13), Sample(25)]),
                Answer(0x0075_4690, &[Sample(14), Sample(26)]),
                SlotAt(Member(15, 0xa4), 128, 0x1c, &[Sample(16), Sample(27)]),
                Answer(
                    0x0070_0320,
                    &[Sample(17), Sample(19), Sample(28), Sample(29)],
                ),
                Answer(0x0075_45a0, &[Sample(22), Sample(31)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x55),
                Region(15, 0xa8),
                Set8(Member(0, 0x54), Zero),
                Set32(Global(0x0107_1c84), Sample(6)),
                Set32(Global(0x011d_ea3c), At(15)),
                Set32(Global(0x011d_9210), Sample(18)),
                Set32(Global(0x011d_9224), Sample(20)),
                Answer(0x0075_a0d0, &[Sample(5)]),
                Answer(0x00a0_12d0, &[Sample(7), Sample(21), Sample(30)]),
                Slot(0, 0x34, &[Sample(8)]),
                Answer(0x004b_7210, &[Sample(9)]),
                Answer(0x0071_8630, &[Sample(10)]),
                Answer(0x0066_ecf0, &[Bits(0x8000_0000), Bits(9), Bits(1)]),
                Answer(0x0066_ec10, &[Sample(12), Sample(24)]),
                Answer(0x0066_e950, &[Sample(13), Sample(25)]),
                Answer(0x0075_4690, &[Sample(14), Sample(26)]),
                SlotAt(Member(15, 0xa4), 128, 0x1c, &[Sample(16), Sample(27)]),
                Answer(
                    0x0070_0320,
                    &[Sample(17), Sample(19), Sample(28), Sample(29)],
                ),
                Answer(0x0075_45a0, &[Sample(22), Sample(31)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hud_main_menu_update_actor_value_paths() {
    Diff::new(entry!(
        0x0077_1540,
        menu_navigation::hud_main_menu_update_actor_value(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0xc)]),
                Region(2, 0xa8),
                Region(0, 0x48),
                Set32(Global(0x011d_ea3c), At(2)),
                SlotAt(Member(2, 0xa4), 128, 0x20, &[Sample(3)]),
                Answer(0x0040_4010, &[Zero]),
                Answer(0x0040_ebd0, &[Sample(7)]),
                Answer(0x0077_48b0, &[Sample(9)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x10)]),
                Region(2, 0xa8),
                Region(14, 0x30),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Global(0x011d_96c0), At(14)),
                SlotAt(Member(2, 0xa4), 128, 0x20, &[Zero]),
                Slot(2, 0x22c, &[Sample(13)]),
                Answer(0x0077_48b0, &[Sample(16)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x12)]),
                Set32(Global(0x011d_ea3c), Bits(0x3432_0000)),
            ],
            &[
                Arguments(&[At(0), Bits(0xc)]),
                Region(2, 0xa8),
                Region(0, 0x48),
                Set32(Global(0x011d_ea3c), At(2)),
                SlotAt(Member(2, 0xa4), 128, 0x20, &[Sample(3)]),
                Answer(0x0040_4010, &[Bits(0x3f80_0000), Sample(6)]),
                SlotAt(Member(2, 0xa4), 128, 0xc, &[Sample(5)]),
                Answer(0x0040_ebd0, &[Sample(7)]),
                Answer(0x0077_48b0, &[Sample(9)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x10)]),
                Region(2, 0xa8),
                Region(14, 0x30),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Global(0x011d_96c0), At(14)),
                SlotAt(Member(2, 0xa4), 128, 0x20, &[Bits(0x3f80_0000)]),
                SlotAt(Member(2, 0xa4), 128, 0xc, &[Sample(11)]),
                Answer(0x0040_4010, &[Bits(0x3f80_0000)]),
                Slot(2, 0x22c, &[Sample(13)]),
                Answer(0x0077_48b0, &[Sample(16)]),
            ],
            &[
                Arguments(&[Zero, Bits(0x10)]),
                Region(2, 0xa8),
                Region(14, 0x30),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Global(0x011d_96c0), At(14)),
                SlotAt(Member(2, 0xa4), 128, 0x20, &[Bits(0x3f00_0000)]),
                SlotAt(Member(2, 0xa4), 128, 0xc, &[Sample(11)]),
                Answer(0x0040_4010, &[Bits(0x4040_0000)]),
                Slot(2, 0x22c, &[Sample(13)]),
                Answer(0x0077_48b0, &[Sample(16)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn inventory_menu_save_page_state_paths() {
    Diff::new(entry!(
        0x0077_ffd0,
        menu_navigation::inventory_menu_save_page_state()
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Region(1, 0xbc),
                Set32(Global(0x011d_9eb8), Sample(0)),
                Set32(Global(0x011d_9ea4), At(1)),
                Set32(Member(1, 0x84), Bits(2)),
                Answer(0x00a0_1230, &[Zero]),
                SlotAt(Member(1, 0xb8), 128, 4, &[Zero]),
                Answer(0x00a0_1860, &[Sample(10)]),
                Answer(0x0082_5c00, &[Sample(11)]),
                Answer(0x00a0_11b0, &[Sample(12)]),
                Answer(0x00ec_62c0, &[Sample(13)]),
            ],
            &[
                Arguments(&[]),
                Region(1, 0xbc),
                Set32(Global(0x011d_9eb8), Sample(0)),
                Set32(Global(0x011d_9ea4), At(1)),
                Set32(Member(1, 0x84), Bits(2)),
                Answer(0x00a0_1230, &[Zero]),
                SlotAt(Member(1, 0xb8), 128, 4, &[Bits(1), Sample(6)]),
                Answer(0x00a0_11b0, &[Sample(7), Sample(12)]),
                Answer(0x00ec_62c0, &[Sample(8), Sample(13)]),
                Answer(0x00a0_1860, &[Sample(10)]),
                Answer(0x0082_5c00, &[Sample(11)]),
            ],
            &[
                Arguments(&[]),
                Region(1, 0xbc),
                Set32(Global(0x011d_9eb8), Sample(0)),
                Set32(Global(0x011d_9ea4), At(1)),
                Answer(0x00a0_1230, &[Bits(1)]),
                SlotAt(Member(1, 0xb8), 128, 4, &[Zero]),
                Answer(0x00a0_1860, &[Sample(10)]),
                Answer(0x0082_5c00, &[Sample(11)]),
                Answer(0x00a0_11b0, &[Sample(12)]),
                Answer(0x00ec_62c0, &[Sample(13)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn level_up_menu_do_enter_paths() {
    Diff::new(entry!(
        0x0078_5280,
        menu_navigation::level_up_menu_do_enter(Ptr, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0xb), Zero]),
                Region(0, 0x54),
                Answer(0x007e_1110, &[Sample(3), Sample(7), Sample(13), Sample(17)]),
                Answer(0x0066_e9f0, &[Sample(4)]),
                Answer(0x00a0_1350, &[Sample(6), Sample(10), Sample(19)]),
                Answer(0x0066_e9b0, &[Sample(8)]),
                Answer(0x0070_0320, &[Sample(11), Sample(12), Sample(16)]),
                Answer(0x0066_ea20, &[Bits(1), Sample(18)]),
                Answer(0x0070_6f30, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xb), Zero]),
                Region(0, 0x54),
                Answer(0x007e_1110, &[Sample(3), Sample(7), Sample(13)]),
                Answer(0x0066_e9f0, &[Sample(4)]),
                Answer(0x00a0_1350, &[Sample(6), Sample(10)]),
                Answer(0x0066_e9b0, &[Sample(8)]),
                Answer(0x0070_0320, &[Sample(11), Sample(12), Sample(20)]),
                Answer(0x0066_ea20, &[Zero]),
                Answer(0x0070_6f30, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xc), Zero]),
                Region(0, 0x54),
                Answer(0x007e_1110, &[Sample(22), Sample(25)]),
                Answer(0x0040_8da0, &[Sample(23)]),
                Answer(0x00a0_1350, &[Sample(24), Sample(27)]),
                Answer(0x005e_bac0, &[Sample(26)]),
                Answer(0x00a0_11f0, &[Sample(28)]),
                Answer(0x0044_a670, &[Sample(29)]),
                Answer(0x0070_0320, &[Sample(30), Sample(31), Sample(32)]),
                Answer(0x0070_6f30, &[Sample(33)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xe), At(2)]),
                Region(2, 0x2c),
                Region(0, 0x68),
                SlotAt(Member(0, 0x64), 128, 0, &[Sample(35)]),
                Slot(0, 0x10, &[Sample(36)]),
            ],
            &[Arguments(&[
                Bits(0x3430_0000),
                Bits(0xa),
                Bits(0x3432_0000),
            ])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn loadingmenu_update_suspend_background_thread_paths() {
    Diff::new(entry!(
        0x0078_8ab0,
        menu_navigation::loadingmenu_update_suspend_background_thread(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x0045_8110, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x5bc),
                Region(39, 0x2c),
                Set32(Global(0x011d_df38), Sample(6)),
                Set8(Global(0x011d_8907), Bits(0x80)),
                Set32(Global(0x011d_ea0c), Sample(14)),
                Set8(Global(0x011a_0295), Sample(45)),
                Answer(0x0045_8110, &[Bits(0x80)]),
                Answer(0x0078_cfc0, &[Sample(3)]),
                Answer(0x0045_7fe0, &[Sample(4), Sample(21)]),
                Answer(0x0070_ede0, &[Sample(9)]),
                Answer(0x00a0_9030, &[Sample(10)]),
                Answer(0x00a0_3c90, &[Zero]),
                Answer(0x0067_8ce0, &[Zero]),
                Answer(0x0078_afa0, &[Sample(17)]),
                Answer(0x0078_aec0, &[Sample(18)]),
                Answer(0x0078_a5a0, &[Sample(20)]),
                Answer(0x0078_a280, &[Sample(24), Sample(28)]),
                Answer(0x0078_a9f0, &[Sample(25), Sample(29)]),
                Answer(0x0078_a3e0, &[Sample(26), Sample(30)]),
                Answer(0x0078_abd0, &[Sample(27), Sample(31)]),
                Answer(0x0045_8080, &[Sample(32)]),
                Answer(0x0043_c4b0, &[Sample(33), Sample(43)]),
                Answer(0x004a_0370, &[Sample(34)]),
                Answer(0x00a0_40a0, &[Zero]),
                Answer(0x0070_0320, &[Sample(37), Sample(41)]),
                Answer(0x0078_a230, &[Sample(38)]),
                Answer(0x004b_7210, &[At(39)]),
                Answer(0x00a0_4200, &[Sample(42)]),
                Answer(0x004a_03c0, &[Sample(44)]),
                Answer(0x0078_d020, &[Sample(46)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x5bc),
                Region(39, 0x2c),
                Set32(Global(0x011d_df38), Sample(6)),
                Set8(Global(0x011d_8907), Zero),
                Set32(Global(0x011d_ea0c), Sample(14)),
                Set8(Global(0x011a_0295), Sample(45)),
                Answer(0x0045_8110, &[Bits(0x80)]),
                Answer(0x0078_cfc0, &[Sample(3)]),
                Answer(0x0045_7fe0, &[Sample(4), Sample(21)]),
                Answer(0x0042_ce10, &[Bits(0x80)]),
                Answer(0x0070_ede0, &[Sample(9)]),
                Answer(0x00a0_9030, &[Sample(10)]),
                Answer(0x00a0_3c90, &[Zero]),
                Answer(0x0067_8ce0, &[Zero]),
                Answer(0x0078_afa0, &[Sample(17)]),
                Answer(0x0078_aec0, &[Sample(18)]),
                Answer(0x0078_a5a0, &[Sample(20)]),
                Answer(0x0078_a280, &[Sample(24), Sample(28)]),
                Answer(0x0078_a9f0, &[Sample(25), Sample(29)]),
                Answer(0x0078_a3e0, &[Sample(26), Sample(30)]),
                Answer(0x0078_abd0, &[Sample(27), Sample(31)]),
                Answer(0x0045_8080, &[Sample(32)]),
                Answer(0x0043_c4b0, &[Sample(33), Sample(43)]),
                Answer(0x004a_0370, &[Sample(34)]),
                Answer(0x00a0_40a0, &[Zero]),
                Answer(0x0070_0320, &[Sample(37), Sample(41)]),
                Answer(0x0078_a230, &[Sample(38)]),
                Answer(0x004b_7210, &[At(39)]),
                Answer(0x00a0_4200, &[Sample(42)]),
                Answer(0x004a_03c0, &[Sample(44)]),
                Answer(0x0078_d020, &[Sample(46)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x5bc),
                Region(39, 0x2c),
                Set32(Global(0x011d_df38), Sample(6)),
                Set8(Global(0x011d_8907), Zero),
                Set32(Global(0x011d_ea0c), Sample(14)),
                Set8(Global(0x011a_0295), Sample(45)),
                Answer(0x0045_8110, &[Bits(0x80)]),
                Answer(0x0078_cfc0, &[Sample(3)]),
                Answer(0x0045_7fe0, &[Sample(4), Sample(21)]),
                Answer(0x0042_ce10, &[Zero]),
                Answer(0x0067_8ce0, &[Zero]),
                Answer(0x0078_afa0, &[Sample(17)]),
                Answer(0x0078_aec0, &[Sample(18)]),
                Answer(0x0078_a5a0, &[Sample(20)]),
                Answer(0x0078_a280, &[Sample(24), Sample(28)]),
                Answer(0x0078_a9f0, &[Sample(25), Sample(29)]),
                Answer(0x0078_a3e0, &[Sample(26), Sample(30)]),
                Answer(0x0078_abd0, &[Sample(27), Sample(31)]),
                Answer(0x0045_8080, &[Sample(32)]),
                Answer(0x0043_c4b0, &[Sample(33), Sample(43)]),
                Answer(0x004a_0370, &[Sample(34)]),
                Answer(0x00a0_40a0, &[Zero]),
                Answer(0x0070_0320, &[Sample(37), Sample(41)]),
                Answer(0x0078_a230, &[Sample(38)]),
                Answer(0x004b_7210, &[At(39)]),
                Answer(0x00a0_4200, &[Sample(42)]),
                Answer(0x004a_03c0, &[Sample(44)]),
                Answer(0x0078_d020, &[Sample(46)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x5bc),
                Region(11, 4),
                Region(39, 0x2c),
                Set32(Global(0x011d_df38), Sample(6)),
                Set8(Global(0x011d_8907), Zero),
                Set32(Global(0x011d_ea0c), Sample(14)),
                Set8(Global(0x011a_0295), Sample(45)),
                Answer(0x0045_8110, &[Bits(0x80)]),
                Answer(0x0078_cfc0, &[Sample(3)]),
                Answer(0x0045_7fe0, &[Sample(4), Sample(21)]),
                Answer(0x0042_ce10, &[Bits(0x80)]),
                Answer(0x0070_ede0, &[Sample(9)]),
                Answer(0x00a0_9030, &[Sample(10)]),
                Answer(0x00a0_3c90, &[At(11)]),
                Answer(0x004a_4080, &[Zero]),
                Slot(11, 0, &[Sample(13)]),
                Answer(0x0067_8ce0, &[Zero]),
                Answer(0x0078_afa0, &[Sample(17)]),
                Answer(0x0078_aec0, &[Sample(18)]),
                Answer(0x0078_a5a0, &[Sample(20)]),
                Answer(0x0078_a280, &[Sample(24), Sample(28)]),
                Answer(0x0078_a9f0, &[Sample(25), Sample(29)]),
                Answer(0x0078_a3e0, &[Sample(26), Sample(30)]),
                Answer(0x0078_abd0, &[Sample(27), Sample(31)]),
                Answer(0x0045_8080, &[Sample(32)]),
                Answer(0x0043_c4b0, &[Sample(33), Sample(43)]),
                Answer(0x004a_0370, &[Sample(34)]),
                Answer(0x00a0_40a0, &[Zero]),
                Answer(0x0070_0320, &[Sample(37), Sample(41)]),
                Answer(0x0078_a230, &[Sample(38)]),
                Answer(0x004b_7210, &[At(39)]),
                Answer(0x00a0_4200, &[Sample(42)]),
                Answer(0x004a_03c0, &[Sample(44)]),
                Answer(0x0078_d020, &[Sample(46)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x5bc),
                Region(11, 4),
                Region(39, 0x2c),
                Set32(Global(0x011d_df38), Sample(6)),
                Set8(Global(0x011d_8907), Zero),
                Set32(Global(0x011d_ea0c), Sample(14)),
                Set8(Global(0x011a_0295), Sample(45)),
                Answer(0x0045_8110, &[Bits(0x80)]),
                Answer(0x0078_cfc0, &[Sample(3)]),
                Answer(0x0045_7fe0, &[Sample(4), Sample(21)]),
                Answer(0x0042_ce10, &[Bits(0x80)]),
                Answer(0x0070_ede0, &[Sample(9)]),
                Answer(0x00a0_9030, &[Sample(10)]),
                Answer(0x00a0_3c90, &[At(11)]),
                Answer(0x004a_4080, &[Zero]),
                Slot(11, 0, &[Sample(13)]),
                Answer(0x0067_8ce0, &[Bits(0x80)]),
                Answer(0x0078_afa0, &[Sample(16)]),
                Answer(0x0078_a5a0, &[Sample(20)]),
                Answer(0x0078_a280, &[Sample(24), Sample(28)]),
                Answer(0x0078_a9f0, &[Sample(25), Sample(29)]),
                Answer(0x0078_a3e0, &[Sample(26), Sample(30)]),
                Answer(0x0078_abd0, &[Sample(27), Sample(31)]),
                Answer(0x0045_8080, &[Sample(32)]),
                Answer(0x0043_c4b0, &[Sample(33), Sample(43)]),
                Answer(0x004a_0370, &[Sample(34)]),
                Answer(0x00a0_40a0, &[Zero]),
                Answer(0x0070_0320, &[Sample(37), Sample(41)]),
                Answer(0x0078_a230, &[Sample(38)]),
                Answer(0x004b_7210, &[At(39)]),
                Answer(0x00a0_4200, &[Sample(42)]),
                Answer(0x004a_03c0, &[Sample(44)]),
                Answer(0x0078_d020, &[Sample(46)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x5bc),
                Region(11, 4),
                Region(39, 0x2c),
                Set32(Global(0x011d_df38), Sample(6)),
                Set8(Global(0x011d_8907), Zero),
                Set32(Global(0x011d_ea0c), Sample(14)),
                Set8(Global(0x011a_0295), Sample(45)),
                Answer(0x0045_8110, &[Bits(0x80)]),
                Answer(0x0078_cfc0, &[Sample(3)]),
                Answer(0x0045_7fe0, &[Sample(4), Sample(21)]),
                Answer(0x0042_ce10, &[Bits(0x80)]),
                Answer(0x0070_ede0, &[Sample(9)]),
                Answer(0x00a0_9030, &[Sample(10)]),
                Answer(0x00a0_3c90, &[At(11)]),
                Answer(0x004a_4080, &[Zero]),
                Slot(11, 0, &[Sample(13)]),
                Answer(0x0067_8ce0, &[Bits(0x80)]),
                Answer(0x0078_afa0, &[Sample(16)]),
                Answer(0x0078_a5a0, &[Sample(20)]),
                Answer(0x0078_a280, &[Sample(24), Sample(28)]),
                Answer(0x0078_a9f0, &[Sample(25), Sample(29)]),
                Answer(0x0078_a3e0, &[Sample(26), Sample(30)]),
                Answer(0x0078_abd0, &[Sample(27), Sample(31)]),
                Answer(0x0045_8080, &[Sample(32)]),
                Answer(0x0043_c4b0, &[Sample(33), Sample(43)]),
                Answer(0x004a_0370, &[Sample(34)]),
                Answer(0x00a0_40a0, &[Bits(0x80)]),
                Answer(0x004b_7210, &[At(39)]),
                Answer(0x0070_0320, &[Sample(41)]),
                Answer(0x00a0_4200, &[Sample(42)]),
                Answer(0x004a_03c0, &[Sample(44)]),
                Answer(0x0078_d020, &[Sample(46)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn loading_menu_create_paths() {
    Diff::new(entry!(0x0078_8cc0, menu_navigation::loading_menu_create(u32, u8, u8) -> u32))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1), Sample(2)]),
                    Set32(Global(0x011d_a0c0), Sample(5)),
                    Answer(0x0078_8f20, &[Sample(3)]),
                    Answer(0x00a0_9030, &[Bits(1)]),
                    Answer(0x0045_8080, &[Sample(6), Sample(8)]),
                    Answer(0x0078_8ab0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1), Sample(2)]),
                    Set8(Global(0x011d_a0c8), Sample(9)),
                    Answer(0x0078_8f20, &[Sample(3)]),
                    Answer(0x00a0_9030, &[Zero]),
                    Answer(0x004b_7210, &[Sample(10)]),
                    Answer(0x0058_6150, &[Sample(11)]),
                    Answer(0x00a0_1b00, &[Sample(12)]),
                    Answer(0x00a0_3c90, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Zero, Sample(2)]),
                    Region(13, 0xb0),
                    Set32(Global(0x011d_a0c0), Sample(5)),
                    Set8(Global(0x011d_a0c8), Sample(9)),
                    Set32(Global(0x011d_a0c4), Bits(1)),
                    Answer(0x0078_8f20, &[Sample(3), Bits(1)]),
                    Answer(0x00a0_9030, &[Zero]),
                    Answer(0x004b_7210, &[Sample(10)]),
                    Answer(0x0058_6150, &[Sample(11)]),
                    Answer(0x00a0_1b00, &[Sample(12)]),
                    Answer(0x00a0_3c90, &[At(13)]),
                    Slot(13, 0x34, &[Bits(1)]),
                    Answer(0x0071_7740, &[Sample(16)]),
                    Answer(0x00a1_dc70, &[Sample(17)]),
                    Answer(0x0078_b810, &[Sample(18)]),
                    Answer(0x0078_8f30, &[Sample(19)]),
                    Answer(0x0078_8f80, &[Sample(20)]),
                    Answer(0x0078_9080, &[Sample(21)]),
                    Answer(0x0078_8fe0, &[Sample(22)]),
                    Answer(0x0078_b6a0, &[Sample(23)]),
                    Answer(0x0078_b6f0, &[Sample(24)]),
                    Answer(0x0078_b650, &[Sample(25)]),
                    Answer(0x0078_b7c0, &[Sample(26)]),
                    Answer(0x0078_90e0, &[Sample(27)]),
                    Answer(0x0045_8080, &[Sample(28)]),
                    Answer(0x0070_0320, &[Sample(34), Sample(36)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero, Sample(2)]),
                    Region(13, 8),
                    Set8(Global(0x011d_a0c8), Sample(9)),
                    Set32(Member(13, 4), Zero),
                    Answer(0x0078_8f20, &[Sample(3), Zero]),
                    Answer(0x00a0_9030, &[Zero]),
                    Answer(0x004b_7210, &[Sample(10)]),
                    Answer(0x0058_6150, &[Sample(11)]),
                    Answer(0x00a0_1b00, &[Sample(12)]),
                    Answer(0x00a0_3c90, &[At(13)]),
                    Slot(13, 0x34, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero, Sample(2)]),
                    Region(13, 0xb0),
                    Set32(Global(0x011d_a0c0), Sample(5)),
                    Set8(Global(0x011d_a0c8), Sample(9)),
                    Set32(Global(0x011d_a0c4), Zero),
                    Answer(0x0078_8f20, &[Sample(3), Bits(1)]),
                    Answer(0x00a0_9030, &[Zero]),
                    Answer(0x004b_7210, &[Sample(10)]),
                    Answer(0x0058_6150, &[Sample(11)]),
                    Answer(0x00a0_1b00, &[Sample(12)]),
                    Answer(0x00a0_3c90, &[At(13)]),
                    Slot(13, 0x34, &[Bits(1)]),
                    Answer(0x0071_7740, &[Sample(16)]),
                    Answer(0x00a1_dc70, &[Sample(17)]),
                    Answer(0x0078_b810, &[Sample(18)]),
                    Answer(0x0078_8f30, &[Sample(19)]),
                    Answer(0x0078_8f80, &[Sample(20)]),
                    Answer(0x0078_9080, &[Sample(21)]),
                    Answer(0x0078_8fe0, &[Sample(22)]),
                    Answer(0x0078_b6a0, &[Sample(23)]),
                    Answer(0x0078_b6f0, &[Sample(24)]),
                    Answer(0x0078_b650, &[Sample(25)]),
                    Answer(0x0078_b7c0, &[Sample(26)]),
                    Answer(0x0078_90e0, &[Sample(27)]),
                    Answer(0x0045_8080, &[Sample(28)]),
                    Answer(0x0040_1000, &[Zero]),
                    Answer(0x0070_0320, &[Sample(34), Sample(36)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero, Sample(2)]),
                    Region(13, 0xb0),
                    Set32(Global(0x011d_a0c0), Sample(5)),
                    Set8(Global(0x011d_a0c8), Sample(9)),
                    Set32(Global(0x011d_a0c4), Zero),
                    Answer(0x0078_8f20, &[Sample(3), Bits(1)]),
                    Answer(0x00a0_9030, &[Zero]),
                    Answer(0x004b_7210, &[Sample(10)]),
                    Answer(0x0058_6150, &[Sample(11)]),
                    Answer(0x00a0_1b00, &[Sample(12)]),
                    Answer(0x00a0_3c90, &[At(13)]),
                    Slot(13, 0x34, &[Bits(1)]),
                    Answer(0x0071_7740, &[Sample(16)]),
                    Answer(0x00a1_dc70, &[Sample(17)]),
                    Answer(0x0078_b810, &[Sample(18)]),
                    Answer(0x0078_8f30, &[Sample(19)]),
                    Answer(0x0078_8f80, &[Sample(20)]),
                    Answer(0x0078_9080, &[Sample(21)]),
                    Answer(0x0078_8fe0, &[Sample(22)]),
                    Answer(0x0078_b6a0, &[Sample(23)]),
                    Answer(0x0078_b6f0, &[Sample(24)]),
                    Answer(0x0078_b650, &[Sample(25)]),
                    Answer(0x0078_b7c0, &[Sample(26)]),
                    Answer(0x0078_90e0, &[Sample(27)]),
                    Answer(0x0045_8080, &[Sample(28)]),
                    Answer(0x0040_1000, &[Bits(0x8000_0000)]),
                    Answer(0x0078_d2f0, &[Sample(31)]),
                    Answer(0x0070_0320, &[Sample(34), Sample(36)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x40), Sample(2)]),
                    Region(13, 0xb0),
                    Set32(Global(0x011d_a0c0), Sample(5)),
                    Set8(Global(0x011d_a0c8), Sample(9)),
                    Set32(Global(0x011d_a0c4), Bits(0x8000_0000)),
                    Answer(0x0078_8f20, &[Sample(3), Bits(1)]),
                    Answer(0x00a0_9030, &[Zero]),
                    Answer(0x004b_7210, &[Sample(10)]),
                    Answer(0x0058_6150, &[Sample(11)]),
                    Answer(0x00a0_1b00, &[Sample(12)]),
                    Answer(0x00a0_3c90, &[At(13)]),
                    Slot(13, 0x34, &[Bits(1)]),
                    Answer(0x0071_7740, &[Sample(16)]),
                    Answer(0x00a1_dc70, &[Sample(17)]),
                    Answer(0x0078_b810, &[Sample(18)]),
                    Answer(0x0078_8f30, &[Sample(19)]),
                    Answer(0x0078_8f80, &[Sample(20)]),
                    Answer(0x0078_9080, &[Sample(21)]),
                    Answer(0x0078_8fe0, &[Sample(22)]),
                    Answer(0x0078_b6a0, &[Sample(23)]),
                    Answer(0x0078_b6f0, &[Sample(24)]),
                    Answer(0x0078_b650, &[Sample(25)]),
                    Answer(0x0078_b7c0, &[Sample(26)]),
                    Answer(0x0078_90e0, &[Sample(27)]),
                    Answer(0x0045_8080, &[Sample(28)]),
                    Answer(0x0078_d020, &[Sample(32)]),
                    Answer(0x0070_0320, &[Sample(34), Sample(36)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x40), Sample(2)]),
                    Region(13, 8),
                    Set8(Global(0x011d_a0c8), Sample(9)),
                    Set32(Member(13, 4), Bits(0x8000_0000)),
                    Answer(0x0078_8f20, &[Sample(3), Bits(1)]),
                    Answer(0x00a0_9030, &[Zero]),
                    Answer(0x004b_7210, &[Sample(10)]),
                    Answer(0x0058_6150, &[Sample(11)]),
                    Answer(0x00a0_1b00, &[Sample(12)]),
                    Answer(0x00a0_3c90, &[At(13)]),
                    Slot(13, 0x34, &[Bits(0x201)]),
                    Slot(13, 0, &[Sample(38)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn love_tester_menu_do_key_paths() {
    Diff::new(entry!(0x0079_27a0, menu_navigation::love_tester_menu_do_key(Ptr, u32) -> u8))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Bits(0x2b)]),
                    Answer(0x0079_4d30, &[Bits(u32::MAX)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x2b)]),
                    Region(0, 0x5c),
                    Set32(Member(0, 0x58), Bits(1)),
                    Answer(0x0079_4d30, &[Bits(0x7fff_ffff)]),
                    Answer(0x0079_4d80, &[Bits(0x2000_0000)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x2b)]),
                    Region(0, 0x5c),
                    Region(6, 0xa8),
                    Set32(Member(0, 0x58), Bits(1)),
                    Set32(Global(0x011d_ea3c), At(6)),
                    Answer(0x0079_4d30, &[Bits(0x7fff_ffff)]),
                    Answer(0x0079_4d80, &[Bits(0xa000_0000)]),
                    SlotAt(Member(6, 0xa4), 128, 0x1c, &[Zero]),
                    Slot(0, 0xc, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x2b)]),
                    Region(0, 0x5c),
                    Region(6, 0xa8),
                    Set32(Member(0, 0x58), Bits(1)),
                    Set32(Global(0x011d_ea3c), At(6)),
                    Answer(0x0079_4d30, &[Bits(0x7fff_ffff)]),
                    Answer(0x0079_4d80, &[Bits(0xa000_0000)]),
                    SlotAt(Member(6, 0xa4), 128, 0x1c, &[Bits(0x4000_0000)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Bits(0x2d)]),
                    Answer(0x0079_4d30, &[Bits(u32::MAX)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x2d)]),
                    Region(6, 0xa8),
                    Region(0, 4),
                    Set32(Global(0x011d_ea3c), At(6)),
                    Answer(0x0079_4d30, &[Bits(0x7fff_ffff)]),
                    SlotAt(Member(6, 0xa4), 128, 0x1c, &[Bits(2)]),
                    Slot(0, 0xc, &[Sample(11)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Bits(0x2d)]),
                    Region(6, 0xa8),
                    Set32(Global(0x011d_ea3c), At(6)),
                    Answer(0x0079_4d30, &[Bits(0x7fff_ffff)]),
                    SlotAt(Member(6, 0xa4), 128, 0x1c, &[Bits(0x8000_0002)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0001)]),
                    Region(0, 4),
                    Slot(0, 0xc, &[Sample(2)]),
                ],
                &[Arguments(&[Bits(0x3430_0000), Bits(0xc000_0001)])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn love_tester_button_construct_paths() {
    Diff::new(entry!(0x0079_4e70, menu_navigation::love_tester_button_construct(Ptr, u32, u32, u32) -> Ptr)).family(&INTERFACE).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,8), Region(7,0x60), Region(8,4), Set32(Global(0x011d_a2c8),At(7)), Set32(Member(7,0x5c),At(8)), Answer(0x0063_3c90, &[Sample(4)]), Answer(0x0043_8170, &[Sample(9), Sample(13)]), Slot(8,0x9c, &[Sample(10), Sample(14)]), Answer(0x0043_81b0, &[Sample(11), Sample(15)]), Answer(0x0066_b0d0, &[Sample(12)]), Answer(0x00a5_9d30, &[Zero])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,8), Region(7,0x60), Region(8,4), Set32(Global(0x011d_a2c8),At(7)), Set32(Member(7,0x5c),At(8)), Answer(0x0063_3c90, &[Sample(4)]), Answer(0x0043_8170, &[Sample(9), Sample(13)]), Slot(8,0x9c, &[Sample(10), Sample(14)]), Answer(0x0043_81b0, &[Sample(11), Sample(15)]), Answer(0x0066_b0d0, &[Sample(12)]), Answer(0x00a5_9d30, &[Bits(1), Sample(17)]), Answer(0x0044_1110, &[Zero])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,8), Region(7,0x60), Region(8,4), Set32(Global(0x011d_a2c8),At(7)), Set32(Member(7,0x5c),At(8)), Answer(0x0063_3c90, &[Sample(4)]), Answer(0x0043_8170, &[Sample(9), Sample(13)]), Slot(8,0x9c, &[Sample(10), Sample(14)]), Answer(0x0043_81b0, &[Sample(11), Sample(15)]), Answer(0x0066_b0d0, &[Sample(12)]), Answer(0x00a5_9d30, &[Bits(1), Sample(17)]), Answer(0x0044_1110, &[Bits(0x4000_0000)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,0x10), Region(7,0x60), Region(8,4), Set32(Global(0x011d_a2c8),At(7)), Set32(Member(7,0x5c),At(8)), Answer(0x0063_3c90, &[Sample(4)]), Answer(0x0043_8170, &[Sample(9), Sample(13)]), Slot(8,0x9c, &[Sample(10), Sample(14)]), Answer(0x0043_81b0, &[Sample(11), Sample(15)]), Answer(0x0066_b0d0, &[Sample(12)]), Answer(0x00a5_9d30, &[Bits(1), Sample(17), Sample(19)]), Answer(0x0044_1110, &[Bits(9)])]], false).run().assert_same();
}

#[test]
fn lovetestermenu_invoke_get_total_points_used_paths() {
    Diff::new(entry!(
        0x0079_5700,
        menu_navigation::lovetestermenu_invoke_get_total_points_used(u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x204),
                Region(0, 0x10),
                Region(6, 4),
                Set32(Global(0x011d_a2c8), At(1)),
                Set32(Member(1, 0x48), Bits(8)),
                Set32(Member(1, 0x58), Bits(1)),
                Set32(Member(0, 0xc), At(6)),
                Answer(0x0079_4d80, &[Zero]),
                Slot(6, 0xf0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x208),
                Region(0, 0x10),
                Region(6, 4),
                Set32(Global(0x011d_a2c8), At(1)),
                Set32(Member(1, 0x48), Zero),
                Set32(Member(0, 0xc), At(6)),
                Slot(6, 0xf0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn lovetestermenu_invoke_menu_instance_paths() {
    Diff::new(entry!(
        0x0079_57c0,
        menu_navigation::lovetestermenu_invoke_menu_instance(u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero]), Set32(Global(0x011d_a2c8), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(3, 0xa8),
                Set32(Global(0x011d_a2c8), Bits(0x100)),
                Set32(Member(0, 0x24), Zero),
                Set32(Global(0x011d_ea3c), At(3)),
                SlotAt(Member(3, 0xa4), 128, 0x1c, &[Zero]),
                Answer(0x0064_7b70, &[Sample(12)]),
                Answer(0x0093_a7c0, &[Sample(13)]),
                Answer(0x0079_5e20, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Set32(Global(0x011d_a2c8), Bits(0x100)),
                Set32(Member(0, 0x24), Bits(u32::MAX)),
                Answer(0x0079_5e20, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(3, 0xa8),
                Set32(Global(0x011d_a2c8), Bits(0x100)),
                Set32(Member(0, 0x24), Bits(0x7fff_ffff)),
                Set32(Global(0x011d_ea3c), At(3)),
                SlotAt(Member(3, 0xa4), 128, 0x1c, &[Bits(2)]),
                Answer(0x0041_a250, &[Sample(5)]),
                Answer(0x0045_3a70, &[Sample(6)]),
                Answer(0x00ad_7550, &[Sample(7)]),
                Answer(0x0041_8900, &[Sample(8)]),
                Answer(0x0048_3710, &[Sample(9), Sample(11)]),
                Answer(0x00ad_8830, &[Sample(10)]),
                Answer(0x0064_7b70, &[Sample(12)]),
                Answer(0x0093_a7c0, &[Sample(13)]),
                Answer(0x0079_5e20, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn lovetestermenu_invoke_menu_instance_2_paths() {
    Diff::new(entry!(
        0x0079_58e0,
        menu_navigation::lovetestermenu_invoke_menu_instance_2(u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Set32(Global(0x011d_a2c8), Zero)],
            &[
                Arguments(&[Sample(0)]),
                Region(3, 0xa8),
                Set32(Global(0x011d_a2c8), Bits(0x8000_0000)),
                Set32(Global(0x011d_ea3c), At(3)),
                Answer(0x0079_4d30, &[Zero]),
                SlotAt(Member(3, 0xa4), 128, 0x1c, &[Zero]),
                Answer(0x0064_7b70, &[Sample(12)]),
                Answer(0x0093_a7c0, &[Sample(13)]),
                Answer(0x0079_5e20, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_a2c8), Bits(0x8000_0000)),
                Answer(0x0079_4d30, &[Bits(u32::MAX)]),
                Answer(0x0079_5e20, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(3, 0xa8),
                Set32(Global(0x011d_a2c8), Bits(0x8000_0000)),
                Set32(Global(0x011d_ea3c), At(3)),
                Answer(0x0079_4d30, &[Bits(0x7fff_ffff)]),
                SlotAt(Member(3, 0xa4), 128, 0x1c, &[Bits(2)]),
                Answer(0x0041_a250, &[Sample(5)]),
                Answer(0x0045_3a70, &[Sample(6)]),
                Answer(0x00ad_7550, &[Sample(7)]),
                Answer(0x0041_8900, &[Sample(8)]),
                Answer(0x0048_3710, &[Sample(9), Sample(11)]),
                Answer(0x00ad_8830, &[Sample(10)]),
                Answer(0x0064_7b70, &[Sample(12)]),
                Answer(0x0093_a7c0, &[Sample(13)]),
                Answer(0x0079_5e20, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn lovetestermenu_invoke_get_total_points_used_2_paths() {
    Diff::new(entry!(
        0x0079_5a00,
        menu_navigation::lovetestermenu_invoke_get_total_points_used_2(u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero]), Set32(Global(0x011d_a2c8), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Set32(Global(0x011d_a2c8), Bits(0x8000_0000)),
                Set32(Member(0, 0x24), Bits(u32::MAX)),
                Answer(0x0079_5e20, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(3, 0xa8),
                Region(1, 0x5c),
                Set32(Global(0x011d_a2c8), At(1)),
                Set32(Member(0, 0x24), Bits(0x7fff_ffff)),
                Set32(Global(0x011d_ea3c), At(3)),
                Set32(Member(1, 0x58), Zero),
                SlotAt(Member(3, 0xa4), 128, 0x1c, &[Zero]),
                Answer(0x0041_a250, &[Sample(5)]),
                Answer(0x0045_3a70, &[Sample(6)]),
                Answer(0x00ad_7550, &[Sample(7)]),
                Answer(0x0041_8900, &[Sample(8)]),
                Answer(0x0048_3710, &[Sample(9), Sample(11)]),
                Answer(0x00ad_8830, &[Sample(10)]),
                Answer(0x0079_4d80, &[Zero]),
                Answer(0x0079_5e20, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(3, 0xa8),
                Region(1, 0x5c),
                Set32(Global(0x011d_a2c8), At(1)),
                Set32(Member(0, 0x24), Bits(0x7fff_ffff)),
                Set32(Global(0x011d_ea3c), At(3)),
                Set32(Member(1, 0x58), Zero),
                SlotAt(Member(3, 0xa4), 128, 0x1c, &[Bits(0x4000_0000)]),
                Answer(0x0079_4d80, &[Zero]),
                Answer(0x0079_5e20, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(3, 0xa8),
                Region(1, 0x5c),
                Set32(Global(0x011d_a2c8), At(1)),
                Set32(Member(0, 0x24), Bits(0x7fff_ffff)),
                Set32(Global(0x011d_ea3c), At(3)),
                Set32(Member(1, 0x58), Bits(1)),
                SlotAt(Member(3, 0xa4), 128, 0x1c, &[Bits(0x4000_0000)]),
                Answer(0x0079_4d80, &[Zero]),
                Answer(0x004a_8f20, &[Sample(14)]),
                Answer(0x0093_a7c0, &[Sample(15)]),
                Answer(0x0079_5e20, &[Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn lovetestermenu_read_global_paths() {
    Diff::new(entry!(
        0x0079_5b30,
        menu_navigation::lovetestermenu_read_global()
    ))
    .with_paths(
        &[
            &[Arguments(&[]), Set32(Global(0x011d_a2c8), Zero)],
            &[
                Arguments(&[]),
                Region(2, 0xa8),
                Region(0, 0x5c),
                Set32(Global(0x011d_a2c8), At(0)),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Member(0, 0x58), Zero),
                Answer(0x0079_4d30, &[Zero]),
                SlotAt(Member(2, 0xa4), 128, 0x1c, &[Zero]),
                Answer(0x0041_a250, &[Sample(4)]),
                Answer(0x0045_3a70, &[Sample(5)]),
                Answer(0x00ad_7550, &[Sample(6)]),
                Answer(0x0041_8900, &[Sample(7)]),
                Answer(0x0048_3710, &[Sample(8), Sample(10)]),
                Answer(0x00ad_8830, &[Sample(9)]),
                Answer(0x0079_4d80, &[Zero]),
                Answer(0x0079_5e20, &[Sample(15)]),
            ],
            &[
                Arguments(&[]),
                Set32(Global(0x011d_a2c8), Bits(0x3430_0000)),
                Answer(0x0079_4d30, &[Bits(u32::MAX)]),
                Answer(0x0079_5e20, &[Sample(15)]),
            ],
            &[
                Arguments(&[]),
                Region(2, 0xa8),
                Region(0, 0x5c),
                Set32(Global(0x011d_a2c8), At(0)),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Member(0, 0x58), Zero),
                Answer(0x0079_4d30, &[Bits(0x7fff_ffff)]),
                SlotAt(Member(2, 0xa4), 128, 0x1c, &[Bits(0x4000_0000)]),
                Answer(0x0079_4d80, &[Zero]),
                Answer(0x0079_5e20, &[Sample(15)]),
            ],
            &[
                Arguments(&[]),
                Region(2, 0xa8),
                Region(0, 0x5c),
                Set32(Global(0x011d_a2c8), At(0)),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Member(0, 0x58), Bits(1)),
                Answer(0x0079_4d30, &[Bits(0x7fff_ffff)]),
                SlotAt(Member(2, 0xa4), 128, 0x1c, &[Bits(0x4000_0000)]),
                Answer(0x0079_4d80, &[Zero]),
                Answer(0x004a_8f20, &[Sample(13)]),
                Answer(0x0093_a7c0, &[Sample(14)]),
                Answer(0x0079_5e20, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn message_menu_do_key_paths() {
    Diff::new(entry!(0x007a_a110, menu_navigation::message_menu_do_key(Ptr, u32) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(1)]), Answer(0x007a_92a0, &[Zero])],
                &[
                    Arguments(&[Zero, Bits(0x8000_0001)]),
                    Answer(0x007a_92a0, &[Bits(0x2000_0000), Zero, Sample(10)]),
                    Answer(0x0040_48e0, &[Zero]),
                ],
                &[
                    Arguments(&[Zero, Bits(1)]),
                    Region(3, 0x30),
                    Set32(Member(3, 0x2c), Bits(0x17)),
                    Answer(0x007a_92a0, &[Bits(0x2000_0000), At(3), Sample(10)]),
                    Answer(0x0040_48e0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(3, 0x30),
                    Region(0, 0x44),
                    Set32(Member(3, 0x2c), Bits(0x0800_0017)),
                    Answer(0x007a_92a0, &[Bits(0x2000_0000), At(3)]),
                    Answer(0x0072_6c40, &[Sample(5)]),
                    SlotAt(Member(0, 0x40), 128, 0x14, &[Sample(6)]),
                    Slot(0, 0xc, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x20)]),
                    Region(0, 4),
                    Answer(0x007a_92a0, &[Bits(0x2000_0000), Bits(0x7433_0000)]),
                    Answer(0x007d_6e90, &[Sample(8)]),
                    Slot(0, 0xc, &[Sample(9)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Bits(0x1000_0020)]),
                    Region(12, 0x24),
                    Answer(
                        0x007a_92a0,
                        &[Bits(0x2000_0000), Bits(0x7433_0000), Sample(10), At(12)],
                    ),
                    Answer(0x0040_48e0, &[Bits(0x0800_0000)]),
                    Answer(0x0044_a4c0, &[Sample(14)]),
                    Answer(0x0082_5c00, &[Zero]),
                    Answer(0x0044_a540, &[Sample(30)]),
                ],
                &[
                    Arguments(&[Bits(0x3410_0000), Bits(0x1000_0020)]),
                    Region(12, 0x24),
                    Region(16, 4),
                    Region(23, 4),
                    Answer(
                        0x007a_92a0,
                        &[Bits(0x2000_0000), Bits(0x7433_0000), Sample(10), At(12)],
                    ),
                    Answer(0x0040_48e0, &[Bits(0x0800_0000)]),
                    Answer(0x0044_a4c0, &[Sample(14)]),
                    Answer(0x0082_5c00, &[Bits(0x0800_0000), Bits(3), Bits(1)]),
                    Answer(0x007a_afb0, &[At(16), At(23)]),
                    Answer(0x00ec_a7f4, &[Bits(0x0080_0801), Zero, Bits(1), Zero]),
                    Answer(0x0044_a540, &[Sample(30)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x1000_0020)]),
                    Region(12, 0x24),
                    Region(16, 4),
                    Region(23, 4),
                    Region(0, 0x44),
                    Answer(
                        0x007a_92a0,
                        &[Bits(0x2000_0000), Bits(0x7433_0000), Sample(10), At(12)],
                    ),
                    Answer(0x0040_48e0, &[Bits(0x0800_0000)]),
                    Answer(0x0044_a4c0, &[Sample(14)]),
                    Answer(0x0082_5c00, &[Bits(0x0800_0000), Bits(3)]),
                    Answer(0x007a_afb0, &[At(16), At(23)]),
                    Answer(0x00ec_a7f4, &[Bits(0x0080_0801), Zero, Zero, Zero]),
                    SlotAt(Member(0, 0x40), 128, 0x14, &[Sample(27)]),
                    Slot(0, 0xc, &[Sample(28)]),
                    Answer(0x0044_a540, &[Sample(30)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn race_sex_menu_destructor_paths() {
    Diff::new(entry!(
        0x007a_c560,
        menu_navigation::race_sex_menu_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x78),
                Region(4, 4),
                Set32(Global(0x011d_ea3c), At(4)),
                Set32(Member(0, 0x28), Bits(1)),
                Set32(Member(0, 0x2c), Bits(1)),
                Set32(Member(0, 0x30), Bits(1)),
                Set32(Member(0, 0x34), Bits(1)),
                Set32(Member(0, 0x38), Bits(1)),
                Set32(Member(0, 0x3c), Bits(1)),
                Set32(Member(0, 0x40), Bits(1)),
                Set32(Member(0, 0x44), Bits(1)),
                Set32(Member(0, 0x48), Bits(1)),
                Set32(Member(0, 0x4c), Bits(1)),
                Set32(Member(0, 0x50), Bits(1)),
                Set32(Member(0, 0x54), Bits(1)),
                Set32(Member(0, 0x58), Bits(1)),
                Set32(Member(0, 0x5c), Bits(1)),
                Set32(Member(0, 0x60), Bits(1)),
                Set32(Member(0, 0x64), Bits(1)),
                Set32(Member(0, 0x68), Bits(1)),
                Set32(Member(0, 0x6c), Bits(1)),
                Set32(Member(0, 0x70), Bits(1)),
                Set32(Member(0, 0x74), Bits(1)),
                Answer(0x004b_7210, &[Sample(2)]),
                Answer(0x0071_81d0, &[Sample(3)]),
                Slot(4, 0x37c, &[Sample(5)]),
                Answer(0x0061_3fd0, &[Sample(6)]),
                Answer(
                    0x007a_c700,
                    &[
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
                        Sample(32),
                        Sample(34),
                        Sample(36),
                        Sample(38),
                        Sample(40),
                        Sample(42),
                        Sample(44),
                        Sample(46),
                    ],
                ),
                Answer(0x0084_54f0, &[Sample(47)]),
                Answer(
                    0x00ad_88f0,
                    &[Sample(48), Sample(50), Sample(52), Sample(54)],
                ),
                Answer(
                    0x00ad_8d10,
                    &[Sample(49), Sample(51), Sample(53), Sample(55)],
                ),
                Answer(0x00ec_5fce, &[Sample(56), Sample(57)]),
                Answer(0x005e_0590, &[Sample(58)]),
                Answer(0x0045_cec0, &[Sample(59)]),
                Answer(0x0040_37d0, &[Sample(60), Sample(61)]),
                Answer(0x00a1_c520, &[Sample(62)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x78),
                Region(4, 4),
                Set32(Global(0x011d_ea3c), At(4)),
                Set32(Member(0, 0x28), Bits(1)),
                Set32(Member(0, 0x2c), Bits(1)),
                Set32(Member(0, 0x30), Bits(1)),
                Set32(Member(0, 0x34), Bits(1)),
                Set32(Member(0, 0x38), Bits(1)),
                Set32(Member(0, 0x3c), Bits(1)),
                Set32(Member(0, 0x40), Bits(1)),
                Set32(Member(0, 0x44), Bits(1)),
                Set32(Member(0, 0x48), Bits(1)),
                Set32(Member(0, 0x4c), Bits(1)),
                Set32(Member(0, 0x50), Bits(1)),
                Set32(Member(0, 0x54), Bits(1)),
                Set32(Member(0, 0x58), Bits(1)),
                Set32(Member(0, 0x5c), Bits(1)),
                Set32(Member(0, 0x60), Bits(1)),
                Set32(Member(0, 0x64), Zero),
                Set32(Member(0, 0x68), Bits(1)),
                Set32(Member(0, 0x6c), Bits(1)),
                Set32(Member(0, 0x70), Bits(1)),
                Set32(Member(0, 0x74), Bits(1)),
                Answer(0x004b_7210, &[Sample(2)]),
                Answer(0x0071_81d0, &[Sample(3)]),
                Slot(4, 0x37c, &[Sample(5)]),
                Answer(0x0061_3fd0, &[Sample(6)]),
                Answer(
                    0x007a_c700,
                    &[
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
                        Sample(32),
                        Sample(34),
                        Sample(36),
                        Sample(40),
                        Sample(42),
                        Sample(44),
                        Sample(46),
                    ],
                ),
                Answer(0x0084_54f0, &[Sample(47)]),
                Answer(
                    0x00ad_88f0,
                    &[Sample(48), Sample(50), Sample(52), Sample(54)],
                ),
                Answer(
                    0x00ad_8d10,
                    &[Sample(49), Sample(51), Sample(53), Sample(55)],
                ),
                Answer(0x00ec_5fce, &[Sample(56), Sample(57)]),
                Answer(0x005e_0590, &[Sample(58)]),
                Answer(0x0045_cec0, &[Sample(59)]),
                Answer(0x0040_37d0, &[Sample(60), Sample(61)]),
                Answer(0x00a1_c520, &[Sample(62)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn specialbookmenu_invoke_paths() {
    Diff::new(entry!(
        0x007c_a8e0,
        menu_navigation::specialbookmenu_invoke(u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x1d0),
                Region(0, 0x10),
                Region(5, 4),
                Set32(Global(0x011d_aa38), At(1)),
                Set32(Member(1, 0x58), Bits(0xc700_0001)),
                Set32(Member(0, 0xc), At(5)),
                Answer(0x0079_4d80, &[Bits(0xc780_0000)]),
                Slot(5, 0xf0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x1d4),
                Region(0, 0x10),
                Region(5, 4),
                Set32(Global(0x011d_aa38), At(1)),
                Set32(Member(1, 0x58), Bits(1)),
                Set32(Member(0, 0xc), At(5)),
                Answer(0x0079_4d80, &[Zero]),
                Slot(5, 0xf0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn special_book_menu_decrease_actor_value_paths() {
    Diff::new(entry!(
        0x007c_a960,
        menu_navigation::special_book_menu_decrease_actor_value(u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero]), Set32(Global(0x011d_aa38), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Set32(Global(0x011d_aa38), Bits(2)),
                Set32(Member(0, 0x24), Bits(u32::MAX)),
                Answer(0x007c_acd0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(3, 0xa8),
                Set32(Global(0x011d_aa38), Bits(2)),
                Set32(Member(0, 0x24), Bits(0x7fff_ffff)),
                Set32(Global(0x011d_ea3c), At(3)),
                SlotAt(Member(3, 0xa4), 128, 0x1c, &[Zero]),
                Answer(0x0064_7b70, &[Sample(12)]),
                Answer(0x0093_a7c0, &[Sample(13)]),
                Answer(0x007c_acd0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(3, 0xa8),
                Set32(Global(0x011d_aa38), Bits(2)),
                Set32(Member(0, 0x24), Bits(0x7fff_ffff)),
                Set32(Global(0x011d_ea3c), At(3)),
                SlotAt(Member(3, 0xa4), 128, 0x1c, &[Bits(2)]),
                Answer(0x0041_a250, &[Sample(5)]),
                Answer(0x0045_3a70, &[Sample(6)]),
                Answer(0x00ad_7550, &[Sample(7)]),
                Answer(0x0041_8900, &[Sample(8)]),
                Answer(0x0048_3710, &[Sample(9), Sample(11)]),
                Answer(0x00ad_8830, &[Sample(10)]),
                Answer(0x0064_7b70, &[Sample(12)]),
                Answer(0x0093_a7c0, &[Sample(13)]),
                Answer(0x007c_acd0, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn special_book_menu_increase_actor_value_paths() {
    Diff::new(entry!(
        0x007c_aa80,
        menu_navigation::special_book_menu_increase_actor_value(u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero]), Set32(Global(0x011d_aa38), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Set32(Global(0x011d_aa38), Bits(0x8000_0000)),
                Set32(Member(0, 0x24), Bits(u32::MAX)),
                Answer(0x007c_acd0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(3, 0xa8),
                Region(1, 0x5c),
                Set32(Global(0x011d_aa38), At(1)),
                Set32(Member(0, 0x24), Bits(0x7fff_ffff)),
                Set32(Global(0x011d_ea3c), At(3)),
                Set32(Member(1, 0x58), Zero),
                SlotAt(Member(3, 0xa4), 128, 0x1c, &[Zero]),
                Answer(0x0041_a250, &[Sample(5)]),
                Answer(0x0045_3a70, &[Sample(6)]),
                Answer(0x00ad_7550, &[Sample(7)]),
                Answer(0x0041_8900, &[Sample(8)]),
                Answer(0x0048_3710, &[Sample(9), Sample(11)]),
                Answer(0x00ad_8830, &[Sample(10)]),
                Answer(0x0079_4d80, &[Zero]),
                Answer(0x007c_acd0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(3, 0xa8),
                Region(1, 0x5c),
                Set32(Global(0x011d_aa38), At(1)),
                Set32(Member(0, 0x24), Bits(0x7fff_ffff)),
                Set32(Global(0x011d_ea3c), At(3)),
                Set32(Member(1, 0x58), Zero),
                SlotAt(Member(3, 0xa4), 128, 0x1c, &[Bits(0x4000_0000)]),
                Answer(0x0079_4d80, &[Zero]),
                Answer(0x007c_acd0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(3, 0xa8),
                Region(1, 0x5c),
                Set32(Global(0x011d_aa38), At(1)),
                Set32(Member(0, 0x24), Bits(0x7fff_ffff)),
                Set32(Global(0x011d_ea3c), At(3)),
                Set32(Member(1, 0x58), Bits(1)),
                SlotAt(Member(3, 0xa4), 128, 0x1c, &[Bits(0x4000_0000)]),
                Answer(0x0079_4d80, &[Zero]),
                Answer(0x004a_8f20, &[Sample(14)]),
                Answer(0x0093_a7c0, &[Sample(15)]),
                Answer(0x007c_acd0, &[Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn startmenu_destruct_paths() {
    Diff::new(entry!(0x007c_e6b0, menu_navigation::startmenu_destruct()))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(1, 4),
                    Region(2, 4),
                    Set32(Global(0x011d_ab90), Bits(1)),
                    Set32(Global(0x011d_ab8c), At(1)),
                    Set32(Member(1, 0), At(2)),
                    Set32(Global(0x011d_ab58), Zero),
                    Slot(2, 0, &[Sample(3)]),
                    Answer(0x0084_54f0, &[Sample(6), Sample(13)]),
                    Answer(0x007d_8e20, &[Sample(14)]),
                ],
                &[
                    Arguments(&[]),
                    Region(1, 8),
                    Region(2, 4),
                    Set32(Global(0x011d_ab90), Bits(2)),
                    Set32(Global(0x011d_ab8c), At(1)),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(1, 4), Zero),
                    Set32(Global(0x011d_ab58), Zero),
                    Slot(2, 0, &[Sample(3)]),
                    Answer(0x0084_54f0, &[Sample(6), Sample(13)]),
                    Answer(0x007d_8e20, &[Sample(14)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn startmenu_invoke_option_list_set_enabled_paths() {
    Diff::new(entry!(
        0x007d_49a0,
        menu_navigation::startmenu_invoke_option_list_set_enabled(Ptr, u32, u32, u32, u32, bool)
    ))
    .family(&LEAVES)
    .goes_by_address(&[0x007d_6ff0])
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]),
                Region(0, 0xe8),
                Region(10, 0x2c),
                Set32(Global(0x0101_2054), Sample(8)),
                Set32(Member(0, 0x44), At(10)),
                Set32(Global(0x011d_ab90), Zero),
                SlotAt(Member(0, 0xe4), 128, 0x1c, &[Sample(6)]),
                Answer(0x007d_74f0, &[Sample(7)]),
                Answer(0x007d_61e0, &[Sample(9)]),
                Answer(0x00a0_13d0, &[Sample(12)]),
                Answer(0x00a0_12d0, &[Sample(13), Sample(15)]),
                Answer(0x00a0_1440, &[Sample(14)]),
                Answer(0x0071_5c60, &[Sample(16)]),
                Answer(0x0070_0320, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]),
                Region(0, 0xe8),
                Region(10, 0x2c),
                Region(20, 8),
                Region(27, 8),
                Set32(Global(0x0101_2054), Sample(8)),
                Set32(Member(0, 0x44), At(10)),
                Set32(Global(0x011d_ab90), Bits(2)),
                Set32(Global(0x011d_ab8c), At(20)),
                Set32(Member(20, 0), Zero),
                Set32(Member(20, 4), At(27)),
                SlotAt(Member(0, 0xe4), 128, 0x1c, &[Sample(6)]),
                Answer(0x007d_74f0, &[Sample(7)]),
                Answer(0x007d_61e0, &[Sample(9)]),
                Answer(0x00a0_13d0, &[Sample(12)]),
                Answer(0x00a0_12d0, &[Sample(13), Sample(15)]),
                Answer(0x00a0_1440, &[Sample(14)]),
                Answer(0x0071_5c60, &[Sample(16)]),
                Answer(0x0070_0320, &[Sample(18)]),
                Answer(0x007c_c5d0, &[Zero, Bits(1)]),
                Answer(0x007d_6ff0, &[Sample(29)]),
                Answer(0x00a0_1350, &[Sample(31)]),
                Answer(0x0070_7e10, &[Sample(32)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn startmenu_update_system_utility_instance_paths() {
    Diff::new(entry!(
        0x007d_6550,
        menu_navigation::startmenu_update_system_utility_instance(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x178),
                Set32(Global(0x011d_aac0), Sample(9)),
                Set32(Global(0x0101_2060), Sample(19)),
                Set32(Global(0x0101_2064), Sample(20)),
                Set32(Global(0x011c_3f3c), Zero),
                Set8(Global(0x011d_aacd), Sample(23)),
                Set32(Global(0x0101_2054), Sample(24)),
                Answer(0x004a_4080, &[Zero, Zero, Zero, Zero, Zero]),
                SlotAt(Member(0, 0x174), 128, 0x1c, &[Sample(2)]),
                Answer(0x007d_6730, &[Sample(4)]),
                Answer(0x00af_2640, &[Sample(6)]),
                Answer(0x007d_6720, &[Sample(7)]),
                Answer(0x0093_73f0, &[Zero]),
                Answer(0x0075_f6f0, &[Sample(13), Sample(16)]),
                Answer(0x007c_fd20, &[Sample(14)]),
                Answer(0x007d_3aa0, &[Sample(15)]),
                Answer(0x007d_61e0, &[Sample(25)]),
                Answer(0x007d_74f0, &[Sample(26)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Set32(Global(0x0101_2060), Sample(19)),
                Set32(Global(0x0101_2064), Sample(20)),
                Set32(Global(0x011c_3f3c), Zero),
                Set8(Global(0x011d_aacd), Sample(23)),
                Set32(Global(0x0101_2054), Sample(24)),
                Answer(0x004a_4080, &[Bits(0x80), Zero, Zero]),
                Answer(0x007d_61e0, &[Sample(25)]),
                Answer(0x007d_74f0, &[Sample(26)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x178),
                Set32(Global(0x011d_aac0), Sample(9)),
                Set32(Global(0x0101_2060), Sample(19)),
                Set32(Global(0x0101_2064), Sample(20)),
                Set32(Global(0x011c_3f3c), Zero),
                Set8(Global(0x011d_aacd), Sample(23)),
                Set32(Global(0x0101_2054), Sample(24)),
                Answer(0x004a_4080, &[Zero, Bits(1), Zero, Zero, Zero]),
                SlotAt(Member(0, 0x174), 128, 0x1c, &[Sample(2)]),
                Answer(0x00af_2640, &[Sample(6)]),
                Answer(0x007d_6720, &[Sample(7)]),
                Answer(0x0093_73f0, &[Zero]),
                Answer(0x0075_f6f0, &[Sample(13), Sample(16)]),
                Answer(0x007c_fd20, &[Sample(14)]),
                Answer(0x007d_3aa0, &[Sample(15)]),
                Answer(0x007d_61e0, &[Sample(25)]),
                Answer(0x007d_74f0, &[Sample(26)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x178),
                Set32(Global(0x0101_2060), Sample(19)),
                Set32(Global(0x0101_2064), Sample(20)),
                Set32(Global(0x011c_3f3c), Zero),
                Set8(Global(0x011d_aacd), Sample(23)),
                Set32(Global(0x0101_2054), Sample(24)),
                Answer(0x004a_4080, &[Zero, Bits(1), Bits(1), Zero, Zero]),
                SlotAt(Member(0, 0x174), 128, 0x1c, &[Sample(2)]),
                Answer(0x007d_3aa0, &[Sample(15)]),
                Answer(0x0075_f6f0, &[Sample(16)]),
                Answer(0x007d_61e0, &[Sample(25)]),
                Answer(0x007d_74f0, &[Sample(26)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x178),
                Set32(Global(0x011d_aac0), Zero),
                Set32(Global(0x0101_2060), Sample(19)),
                Set32(Global(0x0101_2064), Sample(20)),
                Set32(Global(0x011c_3f3c), Zero),
                Set8(Global(0x011d_aacd), Sample(23)),
                Set32(Global(0x0101_2054), Sample(24)),
                Answer(0x004a_4080, &[Zero, Bits(1), Zero, Zero, Zero]),
                SlotAt(Member(0, 0x174), 128, 0x1c, &[Sample(2)]),
                Answer(0x00af_2640, &[Sample(6)]),
                Answer(0x007d_6720, &[Sample(7)]),
                Answer(0x0093_73f0, &[Bits(1)]),
                Answer(0x0075_f6f0, &[Sample(13), Sample(16)]),
                Answer(0x007c_fd20, &[Sample(14)]),
                Answer(0x007d_3aa0, &[Sample(15)]),
                Answer(0x007d_61e0, &[Sample(25)]),
                Answer(0x007d_74f0, &[Sample(26)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x178),
                Set32(Global(0x011d_aac0), Bits(1)),
                Set8(Global(0x011d_aace), Sample(12)),
                Set32(Global(0x0101_2060), Sample(19)),
                Set32(Global(0x0101_2064), Sample(20)),
                Set32(Global(0x011c_3f3c), Zero),
                Set8(Global(0x011d_aacd), Sample(23)),
                Set32(Global(0x0101_2054), Sample(24)),
                Answer(0x004a_4080, &[Zero, Bits(1), Zero, Zero, Zero, Zero]),
                SlotAt(Member(0, 0x174), 128, 0x1c, &[Sample(2)]),
                Answer(0x00af_2640, &[Sample(6)]),
                Answer(0x007d_6720, &[Sample(7)]),
                Answer(0x0093_73f0, &[Bits(1)]),
                Answer(0x0075_f6f0, &[Sample(11), Sample(13), Sample(16)]),
                Answer(0x007c_fd20, &[Sample(14)]),
                Answer(0x007d_3aa0, &[Sample(15)]),
                Answer(0x007d_61e0, &[Sample(25)]),
                Answer(0x007d_74f0, &[Sample(26)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x178),
                Set32(Global(0x011d_aac0), Bits(0x0008_0000)),
                Answer(0x004a_4080, &[Zero, Bits(1), Zero, Bits(1), Bits(1)]),
                SlotAt(Member(0, 0x174), 128, 0x1c, &[Sample(2)]),
                Answer(0x00af_2640, &[Sample(6)]),
                Answer(0x007d_6720, &[Sample(7)]),
                Answer(0x0093_73f0, &[Bits(1)]),
                Answer(0x0075_f6f0, &[Sample(13), Sample(16), Sample(18)]),
                Answer(0x007c_fd20, &[Sample(14)]),
                Answer(0x007d_3aa0, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x178),
                Set32(Global(0x011d_aac0), Bits(1)),
                Set8(Global(0x011d_aace), Sample(12)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set32(Global(0x011c_3f3c), Bits(1)),
                Set8(Global(0x011d_aacd), Sample(23)),
                Set32(Global(0x0101_2054), Sample(24)),
                Answer(0x004a_4080, &[Zero, Bits(1), Zero, Zero, Zero, Zero]),
                SlotAt(Member(0, 0x174), 128, 0x1c, &[Sample(2)]),
                Answer(0x00af_2640, &[Sample(6)]),
                Answer(0x007d_6720, &[Sample(7)]),
                Answer(0x0093_73f0, &[Bits(1)]),
                Answer(0x0075_f6f0, &[Sample(11), Sample(13), Sample(16)]),
                Answer(0x007c_fd20, &[Sample(14)]),
                Answer(0x007d_3aa0, &[Sample(15)]),
                Answer(0x0052_6ac0, &[Zero]),
                Answer(0x007d_61e0, &[Sample(25)]),
                Answer(0x007d_74f0, &[Sample(26)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x178),
                Set32(Global(0x0101_2060), Bits(0x4000_0000)),
                Set32(Global(0x0101_2064), Bits(0xd042_2834)),
                Set32(Global(0x011c_3f3c), Bits(0x8000)),
                Answer(0x004a_4080, &[Zero, Bits(1), Bits(1), Zero, Zero]),
                SlotAt(Member(0, 0x174), 128, 0x1c, &[Sample(2)]),
                Answer(0x007d_3aa0, &[Sample(15)]),
                Answer(0x0075_f6f0, &[Sample(16)]),
                Answer(0x0052_6ac0, &[Bits(0x8002_0800)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x178),
                Set32(Global(0x011d_aac0), Bits(1)),
                Set32(Global(0x0101_2060), Bits(0x8000_0001)),
                Set32(Global(0x0101_2064), Bits(0x45b0_0280)),
                Set32(Global(0x011c_3f3c), Bits(1)),
                Set8(Global(0x011d_aacd), Sample(23)),
                Set32(Global(0x0101_2054), Sample(24)),
                Answer(0x004a_4080, &[Zero, Bits(1), Zero, Bits(1), Zero, Bits(1)]),
                SlotAt(Member(0, 0x174), 128, 0x1c, &[Sample(2)]),
                Answer(0x00af_2640, &[Sample(6)]),
                Answer(0x007d_6720, &[Sample(7)]),
                Answer(0x0093_73f0, &[Bits(0x20)]),
                Answer(0x0075_f6f0, &[Sample(13), Sample(16), Sample(30)]),
                Answer(0x007c_fd20, &[Sample(14)]),
                Answer(0x007d_3aa0, &[Sample(15)]),
                Answer(0x0052_6ac0, &[Bits(0x5f80_1000), Zero]),
                Answer(0x007d_61e0, &[Sample(25)]),
                Answer(0x007d_74f0, &[Sample(26)]),
                Answer(0x007d_7b50, &[Sample(29)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x178),
                Set32(Global(0x011d_aac0), Bits(1)),
                Set32(Global(0x0101_2060), Bits(0x8000_0001)),
                Set32(Global(0x0101_2064), Bits(0x45b0_0080)),
                Set32(Global(0x011c_3f3c), Zero),
                Set8(Global(0x011d_aacd), Sample(23)),
                Set32(Global(0x0101_2054), Sample(24)),
                Answer(0x004a_4080, &[Zero, Bits(1), Zero, Bits(2), Zero, Bits(8)]),
                SlotAt(Member(0, 0x174), 128, 0x1c, &[Sample(2)]),
                Answer(0x00af_2640, &[Sample(6)]),
                Answer(0x007d_6720, &[Sample(7)]),
                Answer(0x0093_73f0, &[Bits(0x20)]),
                Answer(0x0075_f6f0, &[Sample(13), Sample(16), Sample(30)]),
                Answer(0x007c_fd20, &[Sample(14)]),
                Answer(0x007d_3aa0, &[Sample(15)]),
                Answer(0x007d_61e0, &[Sample(25)]),
                Answer(0x007d_74f0, &[Sample(26)]),
                Answer(0x007d_7b50, &[Sample(29)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x178),
                Set32(Global(0x011d_aac0), Bits(1)),
                Set8(Global(0x011d_aace), Sample(12)),
                Set32(Global(0x0101_2060), Bits(0x8000_0001)),
                Set32(Global(0x0101_2064), Bits(0x99b9_0880)),
                Set32(Global(0x011c_3f3c), Bits(0x20)),
                Answer(0x004a_4080, &[Zero, Bits(1), Zero, Zero, Zero, Bits(0x40)]),
                SlotAt(Member(0, 0x174), 128, 0x1c, &[Sample(2)]),
                Answer(0x00af_2640, &[Sample(6)]),
                Answer(0x007d_6720, &[Sample(7)]),
                Answer(0x0093_73f0, &[Bits(0x20)]),
                Answer(0x0075_f6f0, &[Sample(11), Sample(13), Sample(16)]),
                Answer(0x007c_fd20, &[Sample(14)]),
                Answer(0x007d_3aa0, &[Sample(15)]),
                Answer(0x0052_6ac0, &[Bits(0x5f80_1000), Bits(0xc80c)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn startmenu_read_global_paths() {
    Diff::new(entry!(
        0x007d_69f0,
        menu_navigation::startmenu_read_global()
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Region(21, 8),
                Region(24, 0x148),
                Set32(Global(0x011c_3f2c), Sample(6)),
                Set32(Global(0x011d_df38), Sample(8)),
                Set32(Global(0x011c_b6a0), Sample(15)),
                Set32(Member(21, 4), Zero),
                Set32(Member(21, 0), Zero),
                Set32(Global(0x011d_aac0), At(24)),
                Answer(0x00af_2640, &[Sample(0), Sample(3), Sample(19)]),
                Answer(0x005d_fa10, &[Sample(1), Sample(4), Sample(20)]),
                Answer(0x00af_2940, &[Sample(2)]),
                Answer(0x00af_2b10, &[Sample(5)]),
                Answer(0x0046_fdf0, &[Bits(1)]),
                Answer(0x007d_6bd0, &[Sample(9), Sample(12)]),
                Answer(0x0046_3070, &[Sample(10)]),
                Answer(0x0046_5040, &[Sample(11)]),
                Answer(0x0097_0d50, &[Sample(13)]),
                Answer(0x0046_14e0, &[Sample(14)]),
                Answer(0x0060_03c0, &[Sample(16)]),
                Answer(0x007a_a480, &[Sample(17)]),
                Answer(0x0070_4000, &[Sample(18)]),
                Answer(0x007d_6bb0, &[At(21)]),
                SlotAt(Member(24, 0x144), 128, 0x1c, &[Sample(26)]),
                Answer(0x0040_3df0, &[Sample(27)]),
                Answer(0x0076_4430, &[Sample(28)]),
                Answer(0x0048_d150, &[Zero]),
            ],
            &[
                Arguments(&[]),
                Region(21, 8),
                Region(24, 0x148),
                Set32(Global(0x011c_3f2c), Sample(6)),
                Set32(Global(0x011c_b6a0), Sample(15)),
                Set32(Member(21, 4), Zero),
                Set32(Member(21, 0), Zero),
                Set32(Global(0x011d_aac0), At(24)),
                Answer(0x00af_2640, &[Sample(0), Sample(3), Sample(19)]),
                Answer(0x005d_fa10, &[Sample(1), Sample(4), Sample(20)]),
                Answer(0x00af_2940, &[Sample(2)]),
                Answer(0x00af_2b10, &[Sample(5)]),
                Answer(0x0046_fdf0, &[Zero]),
                Answer(0x0060_03c0, &[Sample(16)]),
                Answer(0x007a_a480, &[Sample(17)]),
                Answer(0x0070_4000, &[Sample(18)]),
                Answer(0x007d_6bb0, &[At(21)]),
                SlotAt(Member(24, 0x144), 128, 0x1c, &[Sample(26)]),
                Answer(0x0040_3df0, &[Sample(27)]),
                Answer(0x0076_4430, &[Sample(28)]),
                Answer(0x0048_d150, &[Zero]),
            ],
            &[
                Arguments(&[]),
                Region(21, 8),
                Region(24, 0x148),
                Set32(Global(0x011c_3f2c), Sample(6)),
                Set32(Global(0x011c_b6a0), Sample(15)),
                Set32(Member(21, 4), Bits(1)),
                Set32(Member(21, 0), Bits(1)),
                Set32(Global(0x011d_aac0), At(24)),
                Answer(0x00af_2640, &[Sample(0), Sample(3), Sample(19)]),
                Answer(0x005d_fa10, &[Sample(1), Sample(4), Sample(20)]),
                Answer(0x00af_2940, &[Sample(2)]),
                Answer(0x00af_2b10, &[Sample(5)]),
                Answer(0x0046_fdf0, &[Zero]),
                Answer(0x0060_03c0, &[Sample(16)]),
                Answer(0x007a_a480, &[Sample(17)]),
                Answer(0x0070_4000, &[Sample(18)]),
                Answer(0x007d_6bb0, &[At(21)]),
                Answer(0x0075_f6f0, &[Sample(25)]),
                SlotAt(Member(24, 0x144), 128, 0x1c, &[Sample(26)]),
                Answer(0x0040_3df0, &[Sample(27)]),
                Answer(0x0076_4430, &[Sample(28)]),
                Answer(0x0048_d150, &[Zero]),
            ],
            &[
                Arguments(&[]),
                Region(21, 8),
                Region(24, 0x148),
                Region(29, 8),
                Region(34, 8),
                Set32(Global(0x011c_3f2c), Sample(6)),
                Set32(Global(0x011c_b6a0), Sample(15)),
                Set32(Member(21, 4), Zero),
                Set32(Member(21, 0), Zero),
                Set32(Global(0x011d_aac0), At(24)),
                Set32(Member(29, 0), Bits(1)),
                Set32(Member(29, 4), At(34)),
                Set32(Member(34, 0), Bits(1)),
                Set32(Member(34, 4), Zero),
                Answer(0x00af_2640, &[Sample(0), Sample(3), Sample(19)]),
                Answer(0x005d_fa10, &[Sample(1), Sample(4), Sample(20)]),
                Answer(0x00af_2940, &[Sample(2)]),
                Answer(0x00af_2b10, &[Sample(5)]),
                Answer(0x0046_fdf0, &[Zero]),
                Answer(0x0060_03c0, &[Sample(16)]),
                Answer(0x007a_a480, &[Sample(17)]),
                Answer(0x0070_4000, &[Sample(18)]),
                Answer(0x007d_6bb0, &[At(21)]),
                SlotAt(Member(24, 0x144), 128, 0x1c, &[Sample(26)]),
                Answer(0x0040_3df0, &[Sample(27)]),
                Answer(0x0076_4430, &[Sample(28), Sample(33), Sample(38)]),
                Answer(0x0048_d150, &[At(29)]),
                Answer(0x00b0_08d0, &[Sample(31), Sample(36)]),
                Answer(0x00ec_acb2, &[Sample(32), Sample(37)]),
            ],
            &[
                Arguments(&[]),
                Region(21, 8),
                Region(24, 0x148),
                Region(29, 8),
                Region(34, 8),
                Set32(Global(0x011c_3f2c), Sample(6)),
                Set32(Global(0x011c_b6a0), Sample(15)),
                Set32(Member(21, 4), Zero),
                Set32(Member(21, 0), Zero),
                Set32(Global(0x011d_aac0), At(24)),
                Set32(Member(29, 0), Bits(1)),
                Set32(Member(29, 4), At(34)),
                Set32(Member(34, 0), Zero),
                Set32(Member(34, 4), Zero),
                Answer(0x00af_2640, &[Sample(0), Sample(3), Sample(19)]),
                Answer(0x005d_fa10, &[Sample(1), Sample(4), Sample(20)]),
                Answer(0x00af_2940, &[Sample(2)]),
                Answer(0x00af_2b10, &[Sample(5)]),
                Answer(0x0046_fdf0, &[Zero]),
                Answer(0x0060_03c0, &[Sample(16)]),
                Answer(0x007a_a480, &[Sample(17)]),
                Answer(0x0070_4000, &[Sample(18)]),
                Answer(0x007d_6bb0, &[At(21)]),
                SlotAt(Member(24, 0x144), 128, 0x1c, &[Sample(26)]),
                Answer(0x0040_3df0, &[Sample(27)]),
                Answer(0x0076_4430, &[Sample(28), Sample(33)]),
                Answer(0x0048_d150, &[At(29)]),
                Answer(0x00b0_08d0, &[Sample(31)]),
                Answer(0x00ec_acb2, &[Sample(32)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn test_tile_get_menu_by_class_paths() {
    Diff::new(
        entry!(0x007e_6320, menu_navigation::test_tile_get_menu_by_class(u32, u32, u32) -> bool),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(3, 4),
                Region(9, 8),
                Set32(Member(9, 4), Bits(0x4000_0000)),
                Answer(0x00a0_9030, &[At(3)]),
                Slot(3, 0, &[Sample(4)]),
                Answer(0x004b_7210, &[Sample(5)]),
                Answer(0x00a0_1530, &[Bits(0x10)]),
                Answer(0x0058_6150, &[Sample(7)]),
                Answer(0x00a0_1b00, &[Sample(8)]),
                Answer(0x00a0_3c90, &[At(9)]),
                Slot(9, 0x34, &[Bits(0x200)]),
                Answer(0x007e_65a0, &[Zero]),
                Slot(9, 0, &[Sample(41)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(9, 8),
                Set32(Member(9, 4), Bits(0x4000_0000)),
                Answer(0x00a0_9030, &[Zero]),
                Answer(0x004b_7210, &[Sample(5)]),
                Answer(0x00a0_1530, &[Bits(0x10)]),
                Answer(0x0058_6150, &[Sample(7)]),
                Answer(0x00a0_1b00, &[Sample(8)]),
                Answer(0x00a0_3c90, &[At(9)]),
                Slot(9, 0x34, &[Bits(0x200)]),
                Answer(0x007e_65a0, &[Zero]),
                Slot(9, 0, &[Sample(41)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x00a0_9030, &[Zero]),
                Answer(0x004b_7210, &[Sample(5)]),
                Answer(0x00a0_1530, &[Bits(0x10)]),
                Answer(0x0058_6150, &[Sample(7)]),
                Answer(0x00a0_1b00, &[Sample(8)]),
                Answer(0x00a0_3c90, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(9, 4),
                Region(14, 0x5c),
                Set32(Global(0x011d_aec4), Zero),
                Set32(Global(0x0107_04f0), Bits(0x0010_0000)),
                Set32(Global(0x0107_04f4), Bits(0xfff0_0000)),
                Set32(Global(0x0107_04e8), Zero),
                Set32(Global(0x0107_04ec), Bits(0xb7ba_a828)),
                Answer(0x00a0_9030, &[Zero]),
                Answer(0x004b_7210, &[Sample(5)]),
                Answer(0x00a0_1530, &[Bits(0x10)]),
                Answer(0x0058_6150, &[Sample(7)]),
                Answer(0x00a0_1b00, &[Sample(8)]),
                Answer(0x00a0_3c90, &[At(9)]),
                Slot(9, 0x34, &[Bits(0x200)]),
                Answer(0x007e_65a0, &[Bits(0x200)]),
                Answer(0x00ec_43fb, &[Sample(12), At(14)]),
                Answer(0x00a1_dc70, &[Sample(13)]),
                Answer(
                    0x00a0_11b0,
                    &[Bits(0x8020_a81c), Bits(0x8003_5505), Sample(27)],
                ),
                Answer(0x00a0_12d0, &[Sample(22)]),
                Answer(0x00a0_1350, &[Sample(24), Sample(26), Sample(36)]),
                Answer(0x00ec_62c0, &[Sample(28)]),
                Answer(0x0071_6aa0, &[Sample(29)]),
                Answer(0x00a0_11f0, &[Sample(30)]),
                Answer(0x0071_6a70, &[Sample(31)]),
                Answer(0x0071_7010, &[Sample(32)]),
                Answer(0x007e_6580, &[Sample(33)]),
                Answer(0x0040_3df0, &[Sample(34)]),
                Answer(0x007e_6700, &[Sample(38)]),
                Answer(0x00a1_dc20, &[Sample(39)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(9, 4),
                Region(14, 0x5c),
                Set32(Global(0x011d_aec4), Zero),
                Set32(Global(0x0107_04f0), Zero),
                Set32(Global(0x0107_04f4), Bits(0xb7f4_141e)),
                Answer(0x00a0_9030, &[Zero]),
                Answer(0x004b_7210, &[Sample(5)]),
                Answer(0x00a0_1530, &[Bits(0x10)]),
                Answer(0x0058_6150, &[Sample(7)]),
                Answer(0x00a0_1b00, &[Sample(8)]),
                Answer(0x00a0_3c90, &[At(9)]),
                Slot(9, 0x34, &[Bits(0x200)]),
                Answer(0x007e_65a0, &[Bits(0x200)]),
                Answer(0x00ec_43fb, &[Sample(12), At(14)]),
                Answer(0x00a1_dc70, &[Sample(13)]),
                Answer(0x00a0_11b0, &[Bits(0x8028_283c), Sample(27)]),
                Answer(0x00a0_12d0, &[Sample(22)]),
                Answer(0x00a0_1350, &[Sample(24), Sample(26), Sample(36)]),
                Answer(0x00ec_62c0, &[Sample(28)]),
                Answer(0x0071_6aa0, &[Sample(29)]),
                Answer(0x00a0_11f0, &[Sample(30)]),
                Answer(0x0071_6a70, &[Sample(31)]),
                Answer(0x0071_7010, &[Sample(32)]),
                Answer(0x007e_6580, &[Sample(33)]),
                Answer(0x0040_3df0, &[Sample(34)]),
                Answer(0x007e_6700, &[Sample(38)]),
                Answer(0x00a1_dc20, &[Sample(39)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(9, 4),
                Region(14, 0x5c),
                Set32(Global(0x011d_aec4), Zero),
                Set32(Global(0x0107_04f0), Zero),
                Set32(Global(0x0107_04f4), Bits(0x37f4_141e)),
                Set32(Global(0x0107_04e8), Bits(0x0020_0000)),
                Set32(Global(0x0107_04ec), Bits(0xb7ba_a828)),
                Answer(0x00a0_9030, &[Zero]),
                Answer(0x004b_7210, &[Sample(5)]),
                Answer(0x00a0_1530, &[Bits(0x10)]),
                Answer(0x0058_6150, &[Sample(7)]),
                Answer(0x00a0_1b00, &[Sample(8)]),
                Answer(0x00a0_3c90, &[At(9)]),
                Slot(9, 0x34, &[Bits(0x200)]),
                Answer(0x007e_65a0, &[Bits(0x200)]),
                Answer(0x00ec_43fb, &[Sample(12), At(14)]),
                Answer(0x00a1_dc70, &[Sample(13)]),
                Answer(
                    0x00a0_11b0,
                    &[Bits(0x8028_283c), Bits(0x8003_5505), Sample(27)],
                ),
                Answer(0x00a0_1350, &[Sample(24), Sample(26), Sample(36)]),
                Answer(0x00ec_62c0, &[Sample(28)]),
                Answer(0x0071_6aa0, &[Sample(29)]),
                Answer(0x00a0_11f0, &[Sample(30)]),
                Answer(0x0071_6a70, &[Sample(31)]),
                Answer(0x0071_7010, &[Sample(32)]),
                Answer(0x007e_6580, &[Sample(33)]),
                Answer(0x0040_3df0, &[Sample(34)]),
                Answer(0x007e_6700, &[Sample(38)]),
                Answer(0x00a1_dc20, &[Sample(39)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(9, 4),
                Region(14, 0x5c),
                Set32(Global(0x011d_aec4), Zero),
                Set32(Global(0x0107_04f0), Zero),
                Set32(Global(0x0107_04f4), Bits(0xb7f4_141e)),
                Answer(0x00a0_9030, &[Zero]),
                Answer(0x004b_7210, &[Sample(5)]),
                Answer(0x00a0_1530, &[Bits(0x7f80_0001)]),
                Answer(0x0058_6150, &[Sample(7)]),
                Answer(0x00a0_1b00, &[Sample(8)]),
                Answer(0x00a0_3c90, &[At(9)]),
                Slot(9, 0x34, &[Bits(0x200)]),
                Answer(0x007e_65a0, &[Bits(0x200)]),
                Answer(0x00ec_43fb, &[Sample(12), At(14)]),
                Answer(0x00a1_dc70, &[Sample(13)]),
                Answer(0x00a0_11b0, &[Bits(0x8028_283c), Sample(27)]),
                Answer(0x00a0_12d0, &[Sample(22)]),
                Answer(0x00a0_1350, &[Sample(24), Sample(26), Sample(36)]),
                Answer(0x00ec_62c0, &[Sample(28)]),
                Answer(0x0071_6aa0, &[Sample(29)]),
                Answer(0x00a0_11f0, &[Sample(30)]),
                Answer(0x0071_6a70, &[Sample(31)]),
                Answer(0x0071_7010, &[Sample(32)]),
                Answer(0x007e_6580, &[Sample(33)]),
                Answer(0x0040_3df0, &[Sample(34)]),
                Answer(0x007e_6700, &[Sample(38)]),
                Answer(0x00a1_dc20, &[Sample(39)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn trait_select_menu_create_paths() {
    Diff::new(entry!(0x007e_7b60, menu_navigation::trait_select_menu_create() -> u32))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(2, 4),
                    Region(6, 0x88),
                    Set32(Global(0x011d_b00c), Sample(7)),
                    Set32(Global(0x0107_04f0), Zero),
                    Set32(Global(0x0107_04f4), Zero),
                    Answer(0x004b_7210, &[Sample(0)]),
                    Answer(0x007e_7d90, &[Sample(1), Zero]),
                    Answer(0x00a0_9030, &[At(2)]),
                    Slot(2, 0, &[Sample(3)]),
                    Answer(0x0058_6150, &[Sample(4)]),
                    Answer(0x00a0_1b00, &[Sample(5)]),
                    Answer(0x00a0_3c90, &[At(6)]),
                    Slot(6, 0x34, &[Zero]),
                    Answer(0x00a1_dc70, &[Sample(10)]),
                    Answer(0x007e_7da0, &[Bits(1)]),
                    Answer(0x007e_8470, &[Sample(15)]),
                    Answer(0x0045_7fe0, &[Sample(16)]),
                    Answer(0x0045_3a70, &[Sample(18)]),
                    Answer(0x00ad_7550, &[Sample(19)]),
                    Answer(0x00ad_8830, &[Sample(20)]),
                    Answer(0x0048_3710, &[Sample(21)]),
                    Answer(0x00a0_11b0, &[Zero]),
                    Answer(0x00a0_1530, &[Sample(28)]),
                    Answer(0x00a0_12d0, &[Sample(29)]),
                    Answer(0x00a1_dc20, &[Sample(30)]),
                ],
                &[
                    Arguments(&[]),
                    Region(6, 0x88),
                    Set32(Global(0x011d_b00c), Sample(7)),
                    Set32(Global(0x0107_04f0), Zero),
                    Set32(Global(0x0107_04f4), Zero),
                    Answer(0x004b_7210, &[Sample(0)]),
                    Answer(0x007e_7d90, &[Sample(1), Zero]),
                    Answer(0x00a0_9030, &[Zero]),
                    Answer(0x0058_6150, &[Sample(4)]),
                    Answer(0x00a0_1b00, &[Sample(5)]),
                    Answer(0x00a0_3c90, &[At(6)]),
                    Slot(6, 0x34, &[Zero]),
                    Answer(0x00a1_dc70, &[Sample(10)]),
                    Answer(0x007e_7da0, &[Bits(1)]),
                    Answer(0x007e_8470, &[Sample(15)]),
                    Answer(0x0045_7fe0, &[Sample(16)]),
                    Answer(0x0045_3a70, &[Sample(18)]),
                    Answer(0x00ad_7550, &[Sample(19)]),
                    Answer(0x00ad_8830, &[Sample(20)]),
                    Answer(0x0048_3710, &[Sample(21)]),
                    Answer(0x00a0_11b0, &[Zero]),
                    Answer(0x00a0_1530, &[Sample(28)]),
                    Answer(0x00a0_12d0, &[Sample(29)]),
                    Answer(0x00a1_dc20, &[Sample(30)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_b00c), Sample(7)),
                    Answer(0x004b_7210, &[Sample(0)]),
                    Answer(0x007e_7d90, &[Sample(1)]),
                    Answer(0x00a0_9030, &[Zero]),
                    Answer(0x0058_6150, &[Sample(4)]),
                    Answer(0x00a0_1b00, &[Sample(5)]),
                    Answer(0x00a0_3c90, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Region(6, 8),
                    Set32(Global(0x011d_b00c), Sample(7)),
                    Set32(Member(6, 4), Zero),
                    Answer(0x004b_7210, &[Sample(0)]),
                    Answer(0x007e_7d90, &[Sample(1), Bits(4)]),
                    Answer(0x00a0_9030, &[Zero]),
                    Answer(0x0058_6150, &[Sample(4)]),
                    Answer(0x00a0_1b00, &[Sample(5)]),
                    Answer(0x00a0_3c90, &[At(6)]),
                    Slot(6, 0x34, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Region(6, 4),
                    Set32(Global(0x011d_b00c), Sample(7)),
                    Answer(0x004b_7210, &[Sample(0)]),
                    Answer(0x007e_7d90, &[Sample(1), Zero]),
                    Answer(0x00a0_9030, &[Zero]),
                    Answer(0x0058_6150, &[Sample(4)]),
                    Answer(0x00a0_1b00, &[Sample(5)]),
                    Answer(0x00a0_3c90, &[At(6)]),
                    Slot(6, 0x34, &[Zero]),
                    Answer(0x00a1_dc70, &[Sample(10)]),
                    Answer(0x007e_7da0, &[Zero]),
                    Answer(0x005b_5e40, &[Sample(12)]),
                ],
                &[
                    Arguments(&[]),
                    Region(6, 0x88),
                    Set32(Global(0x011d_b00c), Sample(7)),
                    Set32(Global(0x0107_04f0), Zero),
                    Set32(Global(0x0107_04f4), Bits(0x0010_0100)),
                    Set32(Global(0x0107_04e8), Zero),
                    Set32(Global(0x0107_04ec), Zero),
                    Answer(0x004b_7210, &[Sample(0)]),
                    Answer(0x007e_7d90, &[Sample(1), Zero]),
                    Answer(0x00a0_9030, &[Zero]),
                    Answer(0x0058_6150, &[Sample(4)]),
                    Answer(0x00a0_1b00, &[Sample(5)]),
                    Answer(0x00a0_3c90, &[At(6)]),
                    Slot(6, 0x34, &[Zero]),
                    Answer(0x00a1_dc70, &[Sample(10)]),
                    Answer(0x007e_7da0, &[Bits(1)]),
                    Answer(0x007e_8470, &[Sample(15)]),
                    Answer(0x0045_7fe0, &[Sample(16)]),
                    Answer(0x0045_3a70, &[Sample(18)]),
                    Answer(0x00ad_7550, &[Sample(19)]),
                    Answer(0x00ad_8830, &[Sample(20)]),
                    Answer(0x0048_3710, &[Sample(21)]),
                    Answer(0x00a0_11b0, &[Bits(0xc032_5867), Zero]),
                    Answer(0x00a0_1530, &[Sample(28)]),
                    Answer(0x00a0_12d0, &[Sample(29)]),
                    Answer(0x00a1_dc20, &[Sample(30)]),
                ],
                &[
                    Arguments(&[]),
                    Region(6, 0x88),
                    Set32(Global(0x011d_b00c), Sample(7)),
                    Set32(Global(0x0107_04f0), Bits(0x0008_0000)),
                    Set32(Global(0x0107_04f4), Bits(0x8400_0000)),
                    Set32(Global(0x0107_04e8), Zero),
                    Set32(Global(0x0107_04ec), Bits(0x0010_0100)),
                    Answer(0x004b_7210, &[Sample(0)]),
                    Answer(0x007e_7d90, &[Sample(1), Zero]),
                    Answer(0x00a0_9030, &[Zero]),
                    Answer(0x0058_6150, &[Sample(4)]),
                    Answer(0x00a0_1b00, &[Sample(5)]),
                    Answer(0x00a0_3c90, &[At(6)]),
                    Slot(6, 0x34, &[Zero]),
                    Answer(0x00a1_dc70, &[Sample(10)]),
                    Answer(0x007e_7da0, &[Bits(1)]),
                    Answer(0x007e_8470, &[Sample(15)]),
                    Answer(0x0045_7fe0, &[Sample(16)]),
                    Answer(0x0045_3a70, &[Sample(18)]),
                    Answer(0x00ad_7550, &[Sample(19)]),
                    Answer(0x00ad_8830, &[Sample(20)]),
                    Answer(0x0048_3710, &[Sample(21)]),
                    Answer(0x00a0_11b0, &[Bits(0x3f80_8820), Bits(0x8009_1051)]),
                    Answer(0x00a1_dc20, &[Sample(30)]),
                ],
                &[
                    Arguments(&[]),
                    Region(6, 8),
                    Set32(Global(0x011d_b00c), Sample(7)),
                    Set32(Member(6, 4), Bits(0x4000)),
                    Answer(0x004b_7210, &[Sample(0)]),
                    Answer(0x007e_7d90, &[Sample(1), Zero]),
                    Answer(0x00a0_9030, &[Zero]),
                    Answer(0x0058_6150, &[Sample(4)]),
                    Answer(0x00a0_1b00, &[Sample(5)]),
                    Answer(0x00a0_3c90, &[At(6)]),
                    Slot(6, 0x34, &[Bits(0x20)]),
                    Slot(6, 0, &[Sample(32)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn trait_select_menu_do_gamepad_paths() {
    Diff::new(
        entry!(0x007e_81b0, menu_navigation::trait_select_menu_do_gamepad(Ptr, u32, u32) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(9), Sample(2)]),
                Region(0, 0x7c),
                Set32(Member(0, 0x78), Bits(0xd)),
            ],
            &[
                Arguments(&[At(0), Bits(9), Sample(2)]),
                Region(0, 0x7c),
                Set32(Member(0, 0x78), Bits(0x8000_000d)),
            ],
            &[
                Arguments(&[At(0), Bits(9), Sample(2)]),
                Region(0, 0x7c),
                Set32(Member(0, 0x78), Bits(5)),
                Answer(0x007e_8860, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(9), Sample(2)]),
                Region(0, 0x7c),
                Set32(Member(0, 0x78), Bits(0xe)),
                Slot(0, 0xc, &[Sample(8)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(1), Sample(2)]),
                Answer(0x007e_85c0, &[Sample(3)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(2), Sample(2)]),
                Answer(0x007e_85c0, &[Sample(4)]),
            ],
            &[Arguments(&[Bits(0x3430_0000), Bits(0xa), Sample(2)])],
            &[Arguments(&[
                Bits(0x3430_0000),
                Bits(0x8000_000a),
                Sample(2),
            ])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn vatsmenu_update_point_subtract_paths() {
    Diff::new(entry!(0x007f_4f30, menu_navigation::vatsmenu_update_point_subtract(u32) -> u8))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(2, 4),
                    Set32(Global(0x011d_ea3c), At(2)),
                    Slot(0, 0x1f4, &[Sample(1)]),
                    Slot(2, 0x1f4, &[Sample(3)]),
                    Answer(0x0043_9ef0, &[Sample(4)]),
                    Answer(0x0045_7990, &[Zero]),
                    Answer(0x008a_1710, &[Bits(1), Sample(7)]),
                    Answer(0x0064_50c0, &[Zero]),
                    Answer(0x0045_2370, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(2, 4),
                    Set32(Global(0x011d_ea3c), At(2)),
                    Slot(0, 0x1f4, &[Sample(1)]),
                    Slot(2, 0x1f4, &[Sample(3)]),
                    Answer(0x0043_9ef0, &[Sample(4)]),
                    Answer(0x0045_7990, &[Zero]),
                    Answer(0x008a_1710, &[Zero]),
                    Answer(0x0045_2370, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(2, 4),
                    Region(9, 4),
                    Set32(Global(0x011d_ea3c), At(2)),
                    Set32(Member(9, 0), Zero),
                    Slot(0, 0x1f4, &[Sample(1)]),
                    Slot(2, 0x1f4, &[Sample(3)]),
                    Answer(0x0043_9ef0, &[Sample(4)]),
                    Answer(0x0045_7990, &[Zero]),
                    Answer(0x008a_1710, &[Bits(0x8000_0000), Sample(7)]),
                    Answer(0x0064_50c0, &[Bits(0x80)]),
                    Answer(0x0040_3e20, &[At(9)]),
                    Answer(0x0045_2370, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(2, 4),
                    Region(9, 4),
                    Set32(Global(0x011d_ea3c), At(2)),
                    Set32(Member(9, 0), Bits(0xff80_0000)),
                    Slot(0, 0x1f4, &[Sample(1)]),
                    Slot(2, 0x1f4, &[Sample(3)]),
                    Answer(0x0043_9ef0, &[Sample(4)]),
                    Answer(0x0045_7990, &[Zero]),
                    Answer(0x008a_1710, &[Bits(0x8000_0000), Sample(7)]),
                    Answer(0x0064_50c0, &[Bits(0x80)]),
                    Answer(0x0040_3e20, &[At(9)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(2, 4),
                    Region(9, 4),
                    Set32(Global(0x011d_ea3c), At(2)),
                    Set32(Member(9, 0), Bits(0x0281_8300)),
                    Slot(0, 0x1f4, &[Sample(1)]),
                    Slot(2, 0x1f4, &[Sample(3)]),
                    Answer(0x0043_9ef0, &[Sample(4)]),
                    Answer(0x0045_7990, &[Zero]),
                    Answer(0x008a_1710, &[Bits(0x8000_0000), Sample(7)]),
                    Answer(0x0064_50c0, &[Bits(0x80)]),
                    Answer(0x0040_3e20, &[At(9)]),
                    Answer(0x0045_2370, &[Bits(1)]),
                    Slot(0, 0x224, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(2, 4),
                    Region(9, 4),
                    Set32(Global(0x011d_ea3c), At(2)),
                    Set32(Member(9, 0), Bits(0x0281_8300)),
                    Slot(0, 0x1f4, &[Sample(1)]),
                    Slot(2, 0x1f4, &[Sample(3)]),
                    Answer(0x0043_9ef0, &[Sample(4)]),
                    Answer(0x0045_7990, &[Zero]),
                    Answer(0x008a_1710, &[Bits(0x8000_0000), Sample(7)]),
                    Answer(0x0064_50c0, &[Bits(0x80)]),
                    Answer(0x0040_3e20, &[At(9)]),
                    Answer(0x0045_2370, &[Bits(0x10)]),
                    Slot(0, 0x224, &[Bits(1)]),
                    Answer(0x0047_6c90, &[Zero]),
                    Answer(0x0087_4480, &[Zero]),
                    Answer(0x005a_e3d0, &[Sample(19)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(2, 4),
                    Region(9, 4),
                    Set32(Global(0x011d_ea3c), At(2)),
                    Set32(Member(9, 0), Bits(0x0281_8300)),
                    Slot(0, 0x1f4, &[Sample(1)]),
                    Slot(2, 0x1f4, &[Sample(3)]),
                    Answer(0x0043_9ef0, &[Sample(4)]),
                    Answer(0x0045_7990, &[Zero]),
                    Answer(0x008a_1710, &[Bits(0x8000_0000), Sample(7)]),
                    Answer(0x0064_50c0, &[Bits(0x80)]),
                    Answer(0x0040_3e20, &[At(9)]),
                    Answer(0x0045_2370, &[Bits(1)]),
                    Slot(0, 0x224, &[Bits(2)]),
                    Answer(0x0047_6c90, &[Bits(0x200), Sample(14), Sample(16)]),
                    Answer(0x0044_6390, &[Zero, Zero]),
                    Answer(0x0087_4480, &[Zero]),
                    Answer(0x005a_e3d0, &[Sample(19)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(2, 4),
                    Region(9, 4),
                    Set32(Global(0x011d_ea3c), At(2)),
                    Set32(Member(9, 0), Bits(0x0281_8300)),
                    Slot(0, 0x1f4, &[Sample(1)]),
                    Slot(2, 0x1f4, &[Sample(3)]),
                    Answer(0x0043_9ef0, &[Sample(4)]),
                    Answer(0x0045_7990, &[Zero]),
                    Answer(0x008a_1710, &[Bits(0x8000_0000), Sample(7)]),
                    Answer(0x0064_50c0, &[Bits(0x80)]),
                    Answer(0x0040_3e20, &[At(9)]),
                    Answer(0x0045_2370, &[Bits(4)]),
                    Slot(0, 0x224, &[Bits(1)]),
                    Answer(0x0047_6c90, &[Bits(0x0010_0000), Sample(14)]),
                    Answer(0x0044_6390, &[Bits(0xb)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(2, 4),
                    Region(9, 4),
                    Set32(Global(0x011d_ea3c), At(2)),
                    Set32(Member(9, 0), Bits(0x0281_8300)),
                    Slot(0, 0x1f4, &[Sample(1)]),
                    Slot(2, 0x1f4, &[Sample(3)]),
                    Answer(0x0043_9ef0, &[Sample(4)]),
                    Answer(0x0045_7990, &[Zero]),
                    Answer(0x008a_1710, &[Bits(0x8000_0000), Sample(7)]),
                    Answer(0x0064_50c0, &[Bits(0x80)]),
                    Answer(0x0040_3e20, &[At(9)]),
                    Answer(0x0045_2370, &[Bits(8)]),
                    Slot(0, 0x224, &[Bits(4)]),
                    Answer(0x0047_6c90, &[Bits(2), Sample(14), Sample(16)]),
                    Answer(0x0044_6390, &[Zero, Bits(0xc)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(2, 4),
                    Region(9, 4),
                    Set32(Global(0x011d_ea3c), At(2)),
                    Set32(Member(9, 0), Bits(0x0281_8300)),
                    Slot(0, 0x1f4, &[Sample(1)]),
                    Slot(2, 0x1f4, &[Sample(3)]),
                    Answer(0x0043_9ef0, &[Sample(4)]),
                    Answer(0x0045_7990, &[Zero]),
                    Answer(0x008a_1710, &[Bits(0x8000_0000), Sample(7)]),
                    Answer(0x0064_50c0, &[Bits(0x80)]),
                    Answer(0x0040_3e20, &[At(9)]),
                    Answer(0x0045_2370, &[Bits(8)]),
                    Slot(0, 0x224, &[Bits(0x10)]),
                    Answer(0x0047_6c90, &[Bits(2), Sample(14), Sample(16)]),
                    Answer(0x0044_6390, &[Zero, Zero]),
                    Answer(0x0087_4480, &[Bits(0x3432_0000)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn fo_pipboy_manager_on_menu_close_paths() {
    Diff::new(entry!(
        0x007f_8170,
        menu_navigation::fo_pipboy_manager_on_menu_close(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(1, 4),
                Set32(Global(0x011d_ea3c), At(1)),
                Answer(0x008c_51c0, &[Sample(2)]),
                Answer(0x007f_a8d0, &[Sample(3)]),
                Answer(0x0095_0a60, &[Bits(1), Sample(10)]),
                Answer(0x0049_85f0, &[Zero]),
                Answer(0x0049_6080, &[Sample(6)]),
                Answer(0x0089_7910, &[Sample(7), Sample(9)]),
                Answer(0x0049_4740, &[Sample(8), Sample(11)]),
                Slot(1, 0x214, &[Zero]),
                Answer(0x0097_4d90, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Answer(0x008c_51c0, &[Sample(2)]),
                Answer(0x007f_a8d0, &[Sample(3)]),
                Answer(0x0095_0a60, &[Zero]),
                Answer(0x0097_4d90, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 4),
                Set32(Global(0x011d_ea3c), At(1)),
                Answer(0x008c_51c0, &[Sample(2)]),
                Answer(0x007f_a8d0, &[Sample(3)]),
                Answer(0x0095_0a60, &[Bits(0x8000_0000), Sample(10)]),
                Answer(0x0049_85f0, &[Bits(0x80)]),
                Answer(0x0089_7910, &[Sample(7), Sample(9)]),
                Answer(0x0049_4740, &[Sample(8), Sample(11)]),
                Slot(1, 0x214, &[Zero]),
                Answer(0x0097_4d90, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 4),
                Set32(Global(0x011d_ea3c), At(1)),
                Answer(0x008c_51c0, &[Sample(2)]),
                Answer(0x007f_a8d0, &[Sample(3)]),
                Answer(0x0095_0a60, &[Bits(0x8000_0000), Sample(10)]),
                Answer(0x0049_85f0, &[Bits(0x80)]),
                Answer(0x0089_7910, &[Sample(7), Sample(9)]),
                Answer(0x0049_4740, &[Sample(8), Sample(11), Sample(13)]),
                Slot(1, 0x214, &[Bits(1)]),
                Answer(0x0097_4d90, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 4),
                Set32(Global(0x011d_ea3c), At(1)),
                Set8(Global(0x011d_b378), Sample(24)),
                Answer(0x008c_51c0, &[Sample(2)]),
                Answer(0x007f_a8d0, &[Sample(3)]),
                Answer(0x0095_0a60, &[Bits(0x8000_0000), Sample(10)]),
                Answer(0x0049_85f0, &[Bits(0x80)]),
                Answer(0x0089_7910, &[Sample(7), Sample(9)]),
                Answer(0x0049_4740, &[Sample(8), Sample(11)]),
                Slot(1, 0x214, &[Zero]),
                Answer(0x0097_4d90, &[Bits(1)]),
                Answer(0x0045_3a70, &[Sample(15)]),
                Answer(0x00ad_7550, &[Sample(16)]),
                Answer(0x00ad_8830, &[Sample(17)]),
                Answer(0x0048_3710, &[Sample(18)]),
                Answer(0x00ad_88f0, &[Sample(19)]),
                Answer(0x00ad_8d10, &[Sample(20)]),
                Answer(0x007f_a010, &[Sample(21)]),
                Answer(0x0070_2dd0, &[Sample(22)]),
                Answer(0x007f_b0b0, &[Sample(23)]),
                Answer(0x007f_8160, &[Sample(25)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn forenderedmenu_test_set_app_culled_paths() {
    Diff::new(entry!(0x007f_b790, menu_navigation::forenderedmenu_test_set_app_culled(Ptr, u32, u32, u32) -> bool)).family(&LEAVES).goes_by_address(&[0x00a7_1080]).with_paths(&[&[Arguments(&[At(0), Sample(1), Zero, Zero]), Region(0,0x18), Set32(Member(0,4),Zero), Answer(0x0045_0f90, &[Sample(5)]), Answer(0x004b_7210, &[Sample(6)])], &[Arguments(&[At(0), Sample(1), Zero, Zero]), Region(0,0x18), Set32(Member(0,4),Bits(0x8000_0000)), Answer(0x0045_0f90, &[Sample(5)]), Answer(0x004b_7210, &[Sample(6)]), Answer(0x00e9_8f20, &[Sample(8)]), Answer(0x008b_6200, &[Bits(1), Sample(10)]), Answer(0x0045_8b30, &[Sample(13)]), Answer(0x0070_5fc0, &[Sample(14)]), Answer(0x006e_cd40, &[Sample(15)]), Answer(0x0079_2780, &[Sample(16)]), Answer(0x0079_2760, &[Sample(17)]), Answer(0x00ec_62c0, &[Sample(18), Sample(20)]), Answer(0x009a_9350, &[Sample(19)]), Answer(0x00a7_1080, &[Sample(21)]), Answer(0x00e9_8e20, &[Bits(1)]), Answer(0x0050_0940, &[Sample(23)]), Answer(0x0096_8670, &[Bits(1)]), Answer(0x0045_8b50, &[Bits(1)]), Answer(0x00e9_8fa0, &[Sample(45)])], &[Arguments(&[At(0), Sample(1), Zero, Zero]), Region(0,0x18), Set32(Member(0,4),Bits(0x8000_0000)), Answer(0x0045_0f90, &[Sample(5)]), Answer(0x004b_7210, &[Sample(6)]), Answer(0x00e9_8f20, &[Sample(8)]), Answer(0x008b_6200, &[Zero]), Answer(0x0045_c670, &[Sample(11)]), Answer(0x0066_29f0, &[Sample(12)]), Answer(0x0045_8b30, &[Sample(13)]), Answer(0x0070_5fc0, &[Sample(14)]), Answer(0x006e_cd40, &[Sample(15)]), Answer(0x0079_2780, &[Sample(16)]), Answer(0x0079_2760, &[Sample(17)]), Answer(0x00ec_62c0, &[Sample(18), Sample(20)]), Answer(0x009a_9350, &[Sample(19)]), Answer(0x00a7_1080, &[Sample(21)]), Answer(0x00e9_8e20, &[Bits(1)]), Answer(0x0050_0940, &[Sample(23)]), Answer(0x0096_8670, &[Bits(1)]), Answer(0x0045_8b50, &[Bits(1)]), Answer(0x00e9_8fa0, &[Sample(45)])], &[Arguments(&[At(0), Sample(1), Zero, Zero]), Region(0,0x18), Set32(Member(0,4),Bits(0x8000_0000)), Answer(0x0045_0f90, &[Sample(5)]), Answer(0x004b_7210, &[Sample(6)]), Answer(0x00e9_8f20, &[Sample(8)]), Answer(0x008b_6200, &[Zero]), Answer(0x0045_c670, &[Sample(11)]), Answer(0x0066_29f0, &[Sample(12)]), Answer(0x0045_8b30, &[Sample(13)]), Answer(0x0070_5fc0, &[Sample(14)]), Answer(0x006e_cd40, &[Sample(15)]), Answer(0x0079_2780, &[Sample(16)]), Answer(0x0079_2760, &[Sample(17)]), Answer(0x00ec_62c0, &[Sample(18), Sample(20)]), Answer(0x009a_9350, &[Sample(19)]), Answer(0x00a7_1080, &[Sample(21)]), Answer(0x00e9_8e20, &[Zero]), Answer(0x00e9_8fa0, &[Sample(45)])], &[Arguments(&[At(0), Sample(1), Zero, Zero]), Region(0,0x18), Set32(Member(0,4),Bits(0x8000_0000)), Answer(0x0045_0f90, &[Sample(5)]), Answer(0x004b_7210, &[Sample(6)]), Answer(0x00e9_8f20, &[Sample(8)]), Answer(0x008b_6200, &[Zero]), Answer(0x0045_c670, &[Sample(11)]), Answer(0x0066_29f0, &[Sample(12)]), Answer(0x0045_8b30, &[Sample(13)]), Answer(0x0070_5fc0, &[Sample(14)]), Answer(0x006e_cd40, &[Sample(15)]), Answer(0x0079_2780, &[Sample(16)]), Answer(0x0079_2760, &[Sample(17)]), Answer(0x00ec_62c0, &[Sample(18), Sample(20)]), Answer(0x009a_9350, &[Sample(19)]), Answer(0x00a7_1080, &[Sample(21)]), Answer(0x00e9_8e20, &[Bits(0x80)]), Answer(0x0050_0940, &[Sample(23)]), Answer(0x0096_8670, &[Zero]), Answer(0x00e9_8fa0, &[Sample(45)])], &[Arguments(&[At(0), Sample(1), At(2), At(3)]), Region(0,0x18), Region(26,8), Region(38,4), Region(39,0x10), Region(2,4), Region(3,4), Set32(Member(0,4),Bits(0x8000_0001)), Set32(Global(0x0107_84e0),Sample(30)), Set32(Global(0x0107_84e4),Sample(31)), Set32(Global(0x0107_84d8),Sample(32)), Set32(Global(0x0107_84dc),Sample(33)), Set32(Global(0x0107_4b98),Sample(34)), Set32(Global(0x0107_4b9c),Sample(35)), Set32(Global(0x0107_84d0),Sample(36)), Set32(Global(0x0107_84d4),Sample(37)), Set32(Global(0x0107_8128),Sample(41)), Set32(Global(0x0107_812c),Sample(42)), Answer(0x0045_0f90, &[Sample(5)]), Answer(0x004b_7210, &[Sample(6)]), Answer(0x00e9_8f20, &[Sample(8)]), Answer(0x008b_6200, &[Zero]), Answer(0x0045_c670, &[Sample(11)]), Answer(0x0066_29f0, &[Sample(12)]), Answer(0x0045_8b30, &[Sample(13)]), Answer(0x0070_5fc0, &[Sample(14)]), Answer(0x006e_cd40, &[Sample(15)]), Answer(0x0079_2780, &[Sample(16)]), Answer(0x0079_2760, &[Sample(17)]), Answer(0x00ec_62c0, &[Sample(18), Sample(20)]), Answer(0x009a_9350, &[Sample(19)]), Answer(0x00a7_1080, &[Sample(21)]), Answer(0x00e9_8e20, &[Bits(0x80)]), Answer(0x0050_0940, &[Sample(23)]), Answer(0x0096_8670, &[Bits(0x8000_0000)]), Answer(0x0045_8b50, &[Bits(0x8000_0001)]), Answer(0x0089_1170, &[At(26)]), Answer(0x0070_2680, &[Bits(1)]), Answer(0x0043_c4b0, &[At(38)]), Slot(38,0xd4, &[At(39)]), Answer(0x00e9_8fa0, &[Sample(45)])], &[Arguments(&[At(0), Sample(1), At(2), At(3)]), Region(0,0x18), Region(26,8), Region(38,4), Region(39,0x10), Region(2,4), Region(3,4), Set32(Member(0,4),Bits(0x8000_0001)), Set32(Global(0x0107_8128),Sample(41)), Set32(Global(0x0107_812c),Sample(42)), Answer(0x0045_0f90, &[Sample(5)]), Answer(0x004b_7210, &[Sample(6)]), Answer(0x00e9_8f20, &[Sample(8)]), Answer(0x008b_6200, &[Zero]), Answer(0x0045_c670, &[Sample(11)]), Answer(0x0066_29f0, &[Sample(12)]), Answer(0x0045_8b30, &[Sample(13)]), Answer(0x0070_5fc0, &[Sample(14)]), Answer(0x006e_cd40, &[Sample(15)]), Answer(0x0079_2780, &[Sample(16)]), Answer(0x0079_2760, &[Sample(17)]), Answer(0x00ec_62c0, &[Sample(18), Sample(20)]), Answer(0x009a_9350, &[Sample(19)]), Answer(0x00a7_1080, &[Sample(21)]), Answer(0x00e9_8e20, &[Bits(0x80)]), Answer(0x0050_0940, &[Sample(23)]), Answer(0x0096_8670, &[Bits(0x8000_0000)]), Answer(0x0045_8b50, &[Bits(0x8000_0001)]), Answer(0x0089_1170, &[At(26)]), Answer(0x0070_2680, &[Zero]), Answer(0x0043_c4b0, &[At(38)]), Slot(38,0xd4, &[At(39)]), Answer(0x00e9_8fa0, &[Sample(45)])]], true).run().assert_same();
}

#[test]
fn forenderedmenuracesex_update_set_culled_paths() {
    Diff::new(entry!(
        0x007f_df40,
        menu_navigation::forenderedmenuracesex_update_set_culled(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero]),
                Set8(Global(0x011a_d884), Sample(1)),
                Answer(0x0097_4d90, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14d),
                Region(9, 4),
                Region(14, 4),
                Region(17, 4),
                Region(20, 4),
                Region(12, 4),
                Set8(Global(0x011a_d884), Sample(1)),
                Set32(Member(0, 0x100), At(9)),
                Set32(Member(0, 0xfc), At(12)),
                Set32(Member(0, 0x10c), At(20)),
                Answer(0x0097_4d90, &[Bits(0x80)]),
                Answer(0x0068_38b0, &[Bits(1), Sample(4), Sample(7)]),
                Answer(0x0045_0f90, &[Sample(5), Sample(29)]),
                Answer(0x0043_d410, &[Sample(6)]),
                Answer(0x00a5_9c60, &[Sample(8)]),
                Slot(9, 0xe8, &[Sample(11), Sample(13)]),
                Answer(0x0045_0b80, &[At(14), At(17), Sample(33)]),
                Slot(14, 0xe8, &[Sample(15)]),
                Answer(
                    0x0066_b0d0,
                    &[Sample(16), Sample(30), Sample(31), Sample(32), Sample(37)],
                ),
                Answer(0x0055_85e0, &[Sample(18)]),
                Slot(17, 0xe8, &[Sample(19)]),
                Slot(20, 0xdc, &[Sample(21)]),
                Answer(0x0043_8170, &[Sample(22)]),
                Slot(12, 0x9c, &[Sample(23)]),
                Answer(0x0044_0460, &[Sample(24), Sample(27)]),
                Answer(0x0043_81b0, &[Sample(25)]),
                Answer(0x0043_fa80, &[Sample(26)]),
                Answer(0x00b5_d180, &[Sample(34)]),
                Answer(0x007f_b0b0, &[Sample(35)]),
                Answer(0x007f_e950, &[Sample(36)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14d),
                Region(9, 4),
                Region(14, 4),
                Region(17, 4),
                Region(20, 4),
                Region(12, 4),
                Set8(Global(0x011a_d884), Sample(1)),
                Set32(Member(0, 0x100), At(9)),
                Set32(Member(0, 0xfc), At(12)),
                Set32(Member(0, 0x10c), At(20)),
                Answer(0x0097_4d90, &[Bits(0x80)]),
                Answer(0x0068_38b0, &[Zero]),
                Slot(9, 0xe8, &[Sample(11), Sample(13)]),
                Answer(0x0045_0b80, &[At(14), At(17), Sample(33)]),
                Slot(14, 0xe8, &[Sample(15)]),
                Answer(
                    0x0066_b0d0,
                    &[Sample(16), Sample(30), Sample(31), Sample(32), Sample(37)],
                ),
                Answer(0x0055_85e0, &[Sample(18)]),
                Slot(17, 0xe8, &[Sample(19)]),
                Slot(20, 0xdc, &[Sample(21)]),
                Answer(0x0043_8170, &[Sample(22)]),
                Slot(12, 0x9c, &[Sample(23)]),
                Answer(0x0044_0460, &[Sample(24), Sample(27)]),
                Answer(0x0043_81b0, &[Sample(25)]),
                Answer(0x0043_fa80, &[Sample(26)]),
                Answer(0x0045_0f90, &[Sample(29)]),
                Answer(0x00b5_d180, &[Sample(34)]),
                Answer(0x007f_b0b0, &[Sample(35)]),
                Answer(0x007f_e950, &[Sample(36)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn fo_rendered_terminal_on_menu_open_paths() {
    Diff::new(entry!(
        0x007f_f650,
        menu_navigation::fo_rendered_terminal_on_menu_open(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(2, 4),
                Region(0, 0xed),
                Set32(Global(0x011d_b63c), Zero),
                Answer(0x0055_85e0, &[Sample(1), Sample(3)]),
                Answer(0x0045_0b80, &[At(2)]),
                Slot(2, 0xdc, &[Sample(4)]),
                Answer(0x0043_d410, &[Sample(5)]),
                Answer(0x00a5_9c60, &[Sample(6)]),
                Answer(0x0068_38b0, &[Bits(1), Sample(8)]),
                Answer(0x0045_0f90, &[Sample(9)]),
                Answer(0x007f_b040, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(2, 4),
                Region(0, 0xed),
                Set32(Global(0x011d_b63c), Zero),
                Answer(0x0055_85e0, &[Sample(1), Sample(3)]),
                Answer(0x0045_0b80, &[At(2)]),
                Slot(2, 0xdc, &[Sample(4)]),
                Answer(0x0043_d410, &[Sample(5)]),
                Answer(0x00a5_9c60, &[Sample(6)]),
                Answer(0x0068_38b0, &[Zero]),
                Answer(0x007f_b040, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(2, 4),
                Region(0, 0xed),
                Set32(Global(0x011d_b63c), Bits(1)),
                Set32(Global(0x0101_7130), Sample(14)),
                Answer(0x0055_85e0, &[Sample(1), Sample(3)]),
                Answer(0x0045_0b80, &[At(2)]),
                Slot(2, 0xdc, &[Sample(4)]),
                Answer(0x0043_d410, &[Sample(5)]),
                Answer(0x00a5_9c60, &[Sample(6)]),
                Answer(0x0068_38b0, &[Zero]),
                Answer(0x007f_b040, &[Sample(10)]),
                Answer(0x00b4_dfd0, &[Sample(15)]),
                Answer(0x0054_b800, &[Sample(16)]),
                Answer(0x0047_6ae0, &[Sample(17)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hacking_menu_hacking_menu_paths() {
    Diff::new(entry!(0x0076_54f0, menu_navigation::hacking_menu_hacking_menu(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x1db),
                Answer(0x00a1_c4a0, &[Sample(1)]),
                Answer(0x0072_6c90, &[Sample(3)]),
                Answer(0x00ec_782f, &[Sample(4)]),
                Answer(0x0048_f200, &[Sample(5), Sample(6), Sample(8)]),
                Answer(0x0068_0890, &[Sample(7)]),
                Answer(0x0040_3d30, &[Sample(11), Sample(44)]),
                Answer(0x00ad_9060, &[Sample(28)]),
                Answer(
                    0x00ae_5680,
                    &[Sample(29), Sample(32), Sample(35), Sample(38), Sample(41)],
                ),
                Answer(
                    0x0041_8900,
                    &[Sample(30), Sample(33), Sample(36), Sample(39), Sample(42)],
                ),
                Answer(
                    0x0048_3710,
                    &[Sample(31), Sample(34), Sample(37), Sample(40), Sample(43)],
                ),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn race_sex_menu_race_sex_menu_paths() {
    Diff::new(entry!(0x007a_c1f0, menu_navigation::race_sex_menu_race_sex_menu(Ptr) -> Ptr))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x124),
                Set32(Global(0x011f_426c), Sample(18)),
                Set32(Global(0x011f_4270), Sample(20)),
                Set32(Global(0x011f_4274), Sample(22)),
                Answer(0x00a1_c4a0, &[Sample(1)]),
                Answer(0x0040_37b0, &[Sample(3), Sample(4)]),
                Answer(0x0040_1050, &[Sample(5)]),
                Answer(0x0063_3c90, &[Sample(6)]),
                Answer(0x005e_0560, &[Sample(7)]),
                Answer(0x00ec_782f, &[Sample(8), Sample(9)]),
                Answer(0x0040_3d30, &[Sample(10), Sample(11)]),
                Answer(0x00ad_9060, &[Sample(27)]),
                Answer(
                    0x00ae_5680,
                    &[Sample(28), Sample(32), Sample(36), Sample(40)],
                ),
                Answer(
                    0x0041_8900,
                    &[Sample(29), Sample(33), Sample(37), Sample(41)],
                ),
                Answer(
                    0x004f_15a0,
                    &[Sample(30), Sample(34), Sample(38), Sample(42)],
                ),
                Answer(
                    0x0048_3710,
                    &[Sample(31), Sample(35), Sample(39), Sample(43)],
                ),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn fopipboymanager_initialize_tint_color_paths() {
    Diff::new(entry!(
        0x007f_7fb0,
        menu_navigation::fopipboymanager_initialize_tint_color(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x10), Region(0, 0xd0)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn fopipboymanager_initialize_background_color_paths() {
    Diff::new(entry!(
        0x007f_7fe0,
        menu_navigation::fopipboymanager_initialize_background_color(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x10), Region(0, 0xb8)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn fo_rendered_menu_race_sex_destruct_paths() {
    Diff::new(entry!(
        0x007f_ed10,
        menu_navigation::fo_rendered_menu_race_sex_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(
                0x0066_b0d0,
                &[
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
            Answer(
                0x0045_cec0,
                &[
                    Sample(16),
                    Sample(17),
                    Sample(18),
                    Sample(19),
                    Sample(20),
                    Sample(21),
                ],
            ),
            Answer(0x00ec_5fce, &[Sample(22), Sample(23)]),
            Answer(0x007f_ad10, &[Sample(24)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}
