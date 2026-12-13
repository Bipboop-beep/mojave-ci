//! Exercise each path separately, retaining the object graph, callback results,
//! and virtual slots that make that path reachable.
use engine as _;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf::LEAVES;
use engine_core::{entry, Engine, Ptr, Ret};

#[path = "typed_lifecycle/snapshot.rs"]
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

#[path = "typed_branches/ai.rs"]
mod ai;

#[path = "typed_branches/cell_refs.rs"]
mod cell_refs;

#[path = "typed_branches/dispatch.rs"]
mod dispatch;

#[path = "typed_branches/forms.rs"]
mod forms;

#[path = "typed_branches/havok.rs"]
mod havok;

#[path = "typed_branches/interface.rs"]
mod interface;

#[path = "typed_branches/interface_steps.rs"]
mod interface_steps;

#[path = "typed_branches/magic.rs"]
mod magic;

#[path = "typed_branches/misc.rs"]
mod misc;

#[path = "typed_branches/scripts.rs"]
mod scripts;

#[path = "typed_branches/operations_ai.rs"]
mod operations_ai;

#[path = "typed_branches/operations_cell_refs.rs"]
mod operations_cell_refs;

#[path = "typed_branches/operations_dispatch.rs"]
mod operations_dispatch;

#[path = "typed_branches/operations_forms.rs"]
mod operations_forms;

#[path = "typed_branches/operations_havok.rs"]
mod operations_havok;

#[path = "typed_branches/operations_interface.rs"]
mod operations_interface;

#[path = "typed_branches/operations_magic.rs"]
mod operations_magic;

#[path = "typed_branches/operations_misc.rs"]
mod operations_misc;

#[path = "typed_branches/operations_scripts.rs"]
mod operations_scripts;

#[path = "typed_branches/components_ai.rs"]
mod components_ai;

#[path = "typed_branches/components_cell_refs.rs"]
mod components_cell_refs;

#[path = "typed_branches/components_dispatch.rs"]
mod components_dispatch;

#[path = "typed_branches/components_forms.rs"]
mod components_forms;

#[path = "typed_branches/components_havok.rs"]
mod components_havok;

#[path = "typed_branches/components_interface.rs"]
mod components_interface;

#[path = "typed_branches/components_magic.rs"]
mod components_magic;

#[path = "typed_branches/components_misc.rs"]
mod components_misc;

#[path = "typed_branches/framed_interface.rs"]
mod framed_interface;

#[path = "typed_branches/control_interface.rs"]
mod control_interface;

#[path = "typed_branches/lanes_interface.rs"]
mod lanes_interface;

#[path = "typed_branches/streams_interface.rs"]
mod streams_interface;

#[path = "typed_branches/components_scripts.rs"]
mod components_scripts;

/// Record every dispatch that consumes a stepped thread's time slice.
fn slice_steps(e: &mut Engine, addr: u32, args: &[u32]) -> (Ret, Vec<u32>) {
    use std::cell::RefCell;
    thread_local! { static STEPS: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) }; }
    e.slice_left = 0;
    e.slice_hook = Some(|_, at| STEPS.with_borrow_mut(|steps| steps.push(at)));
    let result = e.call(addr, args);
    e.slice_hook = None;
    (result, STEPS.take())
}

#[test]
fn checking_alert_spends_only_the_callers_step() {
    use engine_typed::ai::AI;
    const GET_ALERT: u32 = 0x008d_80a0;
    const FLAGS: u32 = 0x30;
    const ALERT: u8 = 8;
    for spec in ["off", "ai"] {
        let mut e = Engine::new_untyped_for_test();
        e.typed_apply_for_test(&[&AI], spec);
        assert_eq!(e.typed_direct(AI.id, GET_ALERT), spec == "ai");
        let process = e.mem.alloc(FLAGS + 1);
        for flags in [0, ALERT] {
            e.mem.set_u8(process + FLAGS, flags);
            let (answer, steps) = slice_steps(&mut e, GET_ALERT, &[process]);
            assert_eq!(answer.bool(), flags != 0);
            assert_eq!(steps, [GET_ALERT], "{spec}");
        }
    }
}

#[test]
fn clone_thread_keeps_the_calls_inside_the_inline_helper_stepped() {
    use engine_typed::cell_refs::CELL_REFS;
    const CHECK_THREAD: u32 = 0x0044_6f40;
    const THREAD_ID: u32 = 0x0044_ddc0;
    const CURRENT_THREAD: u32 = 0x0040_fc90;
    const RELEASE_FIRST: u32 = 0x0044_2600;
    const READ_SEMAPHORE: u32 = 0x0055_9450;
    const RELEASE: u32 = 0x0044_2550;
    const WAIT_SECOND: u32 = 0x0044_2510;
    const WAIT: u32 = 0x0044_24e0;
    const ID: u32 = 8;
    for spec in ["off", "cell_refs"] {
        let mut e = Engine::new_untyped_for_test();
        e.typed_apply_for_test(&[&CELL_REFS], spec);
        assert_eq!(
            e.typed_direct(CELL_REFS.id, CHECK_THREAD),
            spec == "cell_refs"
        );
        for callee in [CURRENT_THREAD, RELEASE, WAIT] {
            e.register(callee, |_, _| Ret::default());
        }
        let thread = e.mem.alloc(0x20);
        for id in [0, 1] {
            e.mem.set_u32(thread + ID, id);
            let mut expected = vec![CHECK_THREAD, THREAD_ID, CURRENT_THREAD];
            if id != 0 {
                expected.extend([RELEASE_FIRST, READ_SEMAPHORE, RELEASE, WAIT_SECOND, WAIT]);
            }
            assert_eq!(
                slice_steps(&mut e, CHECK_THREAD, &[thread]).1,
                expected,
                "{spec}"
            );
        }
    }
}

#[path = "typed_branches/control_scripts.rs"]
mod control_scripts;

#[path = "typed_branches/lanes_scripts.rs"]
mod lanes_scripts;

#[path = "typed_branches/streams_scripts.rs"]
mod streams_scripts;
