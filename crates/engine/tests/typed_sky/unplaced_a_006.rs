//! Differential tests for `unplaced-a-006`'s sky constructors (`00633080` and `0063fa10`).

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::ANIMATION;
use engine_typed::lockfree::LOCKFREE;
use engine_typed::scene::SCENE;
use engine_typed::sky::{unplaced_a_006, SKY};

#[path = "../unplaced_a_006/fixtures.rs"]
mod fixtures;
use fixtures::{alloc_sentinel, make_log, push_log};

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
    .family_with_doubles(&LOCKFREE)
    .inputs(&[
        Input::Of(&[0, 0x1122_3344, 0xdead_beef]),
        Input::Of(&[0, 0x5566_7788]),
    ])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x40);
        let log = make_log(e);
        e.register_double(0x00c3_ce60, move |e, a| {
            push_log(e, log, 1, a[0], a[1]);
            e.mem.set_u32(a[0], 0xaaaa_0001);
            e.mem.set_u32(a[0] + 0x10, a[1]);
            a[0].into_ret()
        });
        e.register_double(0x00c3_cee0, move |e, a| {
            push_log(e, log, 2, a[0], a[1]);
            e.mem.set_u32(a[0] + 0x14, a[1]);
            Ret::default()
        });
        e.register_double(0x00c3_cf60, move |e, a| {
            push_log(e, log, 3, a[0], a[1]);
            e.mem.set_u32(a[0] + 0x18, a[1]);
            Ret::default()
        });
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}
