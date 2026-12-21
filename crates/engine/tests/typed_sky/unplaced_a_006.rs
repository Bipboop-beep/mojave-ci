//! Differential tests for `unplaced-a-006`'s sky constructors (`00633080` and `0063fa10`).

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::ANIMATION;
use engine_typed::scene::SCENE;
use engine_typed::sky::{unplaced_a_006, SKY};

const SENTINEL: u8 = 0x6b;

fn alloc_sentinel(e: &mut Engine, size: u32) -> u32 {
    let address = e.mem.alloc(size);
    for offset in 0..size {
        e.mem.set_u8(address + offset, SENTINEL);
    }
    address
}

#[test]
fn atmosphere_construct_initializes_base_and_pointers() {
    Diff::new(entry!(
        0x0063_3080,
        unplaced_a_006::atmosphere_construct(Ptr) -> Ptr
    ))
    .family(&SKY)
    .family(&ANIMATION)
    .family(&SCENE)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x20);
        if case.word(0) == 0 {
            e.mem.set_u32(this + 0x18, 0);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn sky_task_construct_sets_vtable_owner_and_forwards_queue_calls() {
    Diff::new(entry!(
        0x0063_fa10,
        unplaced_a_006::sky_task_construct(Ptr, u32, u32) -> Ptr
    ))
    .family(&SKY)
    .goes_by_address(&[0x00c3_ce60, 0x00c3_cee0, 0x00c3_cf60])
    .inputs(&[
        Input::Of(&[0, 0x1122_3344, 0xdead_beef]),
        Input::Of(&[0, 0x5566_7788]),
    ])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x40);
        let log = alloc_sentinel(e, 0x40);
        e.mem.set_u32(log, 0);
        let record = move |e: &mut Engine, tag: u32, arg0: u32, arg1: u32| {
            let n = e.mem.u32(log);
            e.mem.set_u32(log + 4 + n * 12, tag);
            e.mem.set_u32(log + 8 + n * 12, arg0);
            e.mem.set_u32(log + 12 + n * 12, arg1);
            e.mem.set_u32(log, n + 1);
        };
        e.register(0x00c3_ce60, move |e, a| {
            record(e, 1, a[0], a[1]);
            e.mem.set_u32(a[0], 0xaaaa_0001);
            e.mem.set_u32(a[0] + 0x10, a[1]);
            a[0].into_ret()
        });
        e.register(0x00c3_cee0, move |e, a| {
            record(e, 2, a[0], a[1]);
            e.mem.set_u32(a[0] + 0x14, a[1]);
            Ret::default()
        });
        e.register(0x00c3_cf60, move |e, a| {
            record(e, 3, a[0], a[1]);
            e.mem.set_u32(a[0] + 0x18, a[1]);
            Ret::default()
        });
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}
