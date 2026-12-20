//! Combat factory dispatch, argument defaults and allocation failure.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::factories;

#[test]
fn indexed_state() {
    Diff::new(entry!(0x0098_4470,factories::indexed_state(Ptr,u32)->u32))
        .inputs(&[
            Input::Of(&[0, 1, 16, 0x4000_0001, u32::MAX]),
            Input::Of(&[0, 0x55aa, 0x8000_0000, u32::MAX]),
        ])
        .setup(|e, c| {
            let table = e.mem.alloc(128) + 8;
            let index = c.word(0);
            let slot = match index {
                u32::MAX => table - 4,
                0 => table,
                16 => table + 64,
                _ => table + 4,
            };
            e.mem.set_u32(slot, c.word(1));
            vec![table.wrapping_sub(0x3fff8), index]
        })
        .run()
        .assert_same();
}

fn factory_world(e: &mut Engine, kind: u32, fail: bool) -> Vec<u32> {
    e.map(0x0101_2000, 0x1000);
    e.mem.set_f32(0x0101_2054, -1.0);
    e.map(0x0109_1000, 0x1000);
    e.map(0x0109_0000, 0x1000);
    e.mem.set_f32(0x0109_0bc0, f32::MAX);
    e.mem.set_f32(0x0109_14d0, f32::MAX);
    e.map(0x011f_4000, 0x1000);
    e.register_double(0x00aa_3e40, move |e, a| {
        if fail { 0u32 } else { e.mem.alloc(a[1]) }.into_ret()
    });
    e.register_double(0x005b_5e40, |_, _| 0u32.into_ret());
    vec![kind]
}

#[test]
fn create_goal() {
    Diff::new(entry!(0x0098_4490,factories::create_goal(u32)->Ptr))
        .family(&engine_typed::crt::CRT)
        .family(&engine_typed::ai::AI)
        .goes_by_address(&[0x0068_0890])
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::animation::ANIMATION)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_core::typed::leaf::LEAVES)
        .inputs(&[
            Input::Of(&[
                0,
                1,
                2,
                3,
                4,
                5,
                6,
                7,
                8,
                9,
                10,
                11,
                12,
                13,
                14,
                15,
                16,
                u32::MAX,
            ]),
            Input::Flag,
        ])
        .setup(|e, c| factory_world(e, c.word(0), c.word(1) != 0))
        .run()
        .assert_same();
}

#[test]
fn create_procedure() {
    Diff::new(entry!(0x0099_6f10,factories::create_procedure(u32)->u32))
        .family(&engine_typed::crt::CRT)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::animation::ANIMATION)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_core::typed::leaf::LEAVES)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, u32::MAX]),
            Input::Flag,
        ])
        .setup(|e, c| factory_world(e, c.word(0), c.word(1) != 0))
        .run()
        .assert_same();
}
