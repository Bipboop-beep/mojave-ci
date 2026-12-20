use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::{ai, cell_refs, dispatch, pathing, scene, scripts};

#[test]
fn avoidance_without_threat_nodes() {
    Diff::new(entry!(0x009d_82e0, ai::move_ai::build_avoidance(Ptr, Ptr)))
        .family(&ai::AI)
        .family(&scene::SCENE)
        .family(&dispatch::DISPATCH)
        .family(&pathing::PATHING)
        .family(&cell_refs::CELL_REFS)
        .family(&scripts::SCRIPTS)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[0x0042_ea20])
        .inputs(&[
            Input::Of(&[u32::MAX, 0, 1, 2, 3]),
            Input::Of(&[0, 0x4050_0000, 0xc010_0000]),
        ])
        .setup(|e, c| {
            for page in [0x0101_2000, 0x011a_5000, 0x011f_1000] {
                e.map(page, 0x1000);
            }
            let manager = e.mem.alloc(32);
            let p = e.mem.alloc(0x100);
            let actor = e.mem.alloc(0x400);
            let vt = e.mem.alloc(0x200);
            let controller = e.mem.alloc(0x300);
            let state = e.mem.alloc(0x300);
            let out = e.mem.alloc(4);
            e.mem.set_u32(actor, vt);
            e.mem.set_u32(vt + 0x1f4, 0xdead_1230);
            e.register_double(0xdead_1230, |_, a| (a[0] + 0x30).into_ret());
            // The actor's combat style suppresses threat-map avoidance.
            e.register_double(0x0042_ea20, |_, a| a[0].into_ret());
            e.mem.set_u32(actor + 0x44 + 0xa8, 0x10);
            e.mem.set_u32(0x011f_1958, manager);
            e.mem.set_u32(0x011f_1bf0, c.word(1));
            e.mem.set_f32(0x0101_2054, -1.0);
            e.mem.set_u32(p + 4, controller);
            e.mem.set_u32(controller + 0xbc, actor);
            e.mem.set_u32(controller + 0xc0, actor);
            e.mem.set_u32(controller + 0x9c, state);
            e.mem.set_u32(p + 0x3c, c.word(0));
            vec![p, out]
        })
        .run()
        .assert_same();
}

#[test]
fn display_movement_and_timers() {
    Diff::new(entry!(
        0x009d_8520,
        ai::move_ai::display_move(Ptr, u32, u32, u32)
    ))
    .family(&ai::AI)
    .family(&engine_core::typed::leaf::LEAVES)
    .family(&cell_refs::CELL_REFS)
    .family(&pathing::PATHING)
    .family(&scripts::SCRIPTS)
    .goes_by_address(&[0x0042_5fd0, 0x0041_d460])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
    ])
    .setup(|e, c| {
        e.map(0x0101_2000, 0x1000);
        e.map(0x011f_1000, 0x1000);
        e.mem.set_f32(0x011f_1bf0, 12.25);
        let p = e.mem.alloc(0x100);
        let vt = e.mem.alloc(0x200);
        let controller = e.mem.alloc(0x200);
        let actor = e.mem.alloc(0x200);
        let printer = e.mem.alloc(4);
        let space = e.mem.alloc(0x200);
        let target = e.mem.alloc(0x100);
        for obj in [printer, space, target] {
            e.mem.set_u32(obj, vt);
        }
        e.mem.set_u32(vt + 0x14, 0xdead_1100);
        e.mem.set_u32(vt + 0x130, 0xdead_1200);
        e.mem.set_u32(vt + 0x1f4, 0xdead_1300);
        e.register_double(0xdead_1100, |_, _| 0u32.into_ret());
        e.register_double(0xdead_1200, |_, a| (a[0] + 32).into_ret());
        e.register_double(0xdead_1300, |_, a| (a[0] + 48).into_ret());
        e.register_double(0x0047_4cb0, |e, a| e.mem.u32(a[0] + 8).into_ret());
        e.register_double(0x0055_d520, |_, _| 0x1234u32.into_ret());
        e.mem.set_u32(p + 4, controller);
        e.mem.set_u32(controller + 0xbc, actor);
        e.mem.set_u32(p + 16, c.word(0));
        if c.word(1) != 0 {
            e.mem.set_u32(p + 0x20, space);
        }
        if c.word(1) == 1 {
            e.mem.set_u32(actor + 0x40, space);
        }
        if c.word(2) != 0 {
            e.mem.set_u32(p + 0x38, target);
        }
        e.mem.set_u32(target + 8, u32::from(c.word(2) == 2));
        e.mem.set_u32(target + 12, 0xdead_beef);
        e.mem.set_f32(target + 48, -2.5);
        e.mem.set_f32(p + 0x18, 3.75);
        e.mem.set_f32(p + 0x40, 2.0);
        e.mem.set_f32(p + 0x44, 1.25);
        e.mem.set_f32(p + 0x70, 4.0);
        if c.word(3) != 0 {
            e.mem.set_f32(p + 0x78, 3.0);
        }
        vec![p, printer, 23, 39]
    })
    .run()
    .assert_same();
}

#[test]
fn engage_target_diagnostics() {
    Diff::new(entry!(
        0x009d_5410,
        ai::engage_debug::display(Ptr, u32, u32, u32)
    ))
    .family(&ai::AI)
    .family(&engine_core::typed::leaf::LEAVES)
    .family(&cell_refs::CELL_REFS)
    .family(&pathing::PATHING)
    .family(&engine_typed::magic::MAGIC)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
        Input::Of(&[0, 254, 255]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, c| {
        for page in [
            0x0101_2000,
            0x0101_7000,
            0x0102_0000,
            0x0102_3000,
            0x011f_1000,
        ] {
            e.map(page, 0x1000);
        }
        e.mem.set_f64(0x0102_0998, 5.0);
        e.mem.set_f64(0x0102_31d8, 256.);
        e.mem.set_f64(0x0101_7b70, 2.0);
        e.mem.set_f32(0x011f_1bf0, 10.0);
        let p = e.mem.alloc(0x80);
        let vt = e.mem.alloc(0x200);
        let controller = e.mem.alloc(0x200);
        let printer = e.mem.alloc(4);
        let target = e.mem.alloc(0x100);
        e.mem.set_u32(printer, vt);
        e.mem.set_u32(target, vt);
        e.mem.set_u32(vt + 0x14, 0xdead_1100);
        e.mem.set_u32(vt + 0x1f4, 0xdead_1300);
        e.register_double(0xdead_1100, |_, _| 0u32.into_ret());
        e.register_double(0xdead_1300, |_, a| (a[0] + 48).into_ret());
        e.register_double(0x0052_7a80, |e, a| {
            f64::from(e.mem.f32(a[0]) - e.mem.f32(a[1])).into_ret()
        });
        e.mem.set_u32(p + 4, controller);
        e.mem.set_u32(p + 16, c.word(0));
        if c.word(2) != 0 {
            e.mem.set_u32(controller + 0xc0, target);
        }
        e.mem.set_f32(target + 48, 25.);
        e.mem.set_f32(p + 0x14, 2.);
        e.mem.set_f32(p + 0x18, 40.);
        e.mem.set_f32(p + 0x24, 0.5);
        e.mem
            .set_f32(p + 0x2c, if c.word(2) == 2 { 1. } else { 0. });
        e.mem.set_u8(p + 0x30, u8::from(c.word(2) != 0));
        e.mem.set_u8(p + 0x33, c.word(1).to_le_bytes()[0]);
        e.mem.set_f32(p + 0x60, [5., 6., 9.][c.word(2) as usize]);
        vec![p, printer, 23, 39]
    })
    .goes_by_address(&[0x005d_43c0, 0x0041_d460])
    .run()
    .assert_same();
}

#[test]
fn search_diagnostics() {
    Diff::new(entry!(
        0x009d_9fd0,
        ai::search_debug::display(Ptr, Ptr, u32, u32)
    ))
    .family(&ai::AI)
    .family(&engine_core::typed::leaf::LEAVES)
    .family(&cell_refs::CELL_REFS)
    .family(&pathing::PATHING)
    .family(&dispatch::DISPATCH)
    .family(&engine_typed::forms::FORMS)
    .family(&engine_typed::game_update::GAME_UPDATE)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, c| {
        for page in [0x0101_2000, 0x0101_7000, 0x011f_1000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(0x0101_2054, -1.);
        e.mem.set_f64(0x0101_7a40, 100.);
        e.mem.set_f64(0x0101_7b70, 20.);
        e.mem.set_f32(0x011f_1bf0, 10.);
        let p = e.mem.alloc(0x80);
        let vt = e.mem.alloc(0x200);
        let controller = e.mem.alloc(0x200);
        let group = e.mem.alloc(0x200);
        let actor = e.mem.alloc(0x100);
        let printer = e.mem.alloc(4);
        let door = e.mem.alloc(0x100);
        let handler = e.mem.alloc(0x40);
        e.mem.set_u32(printer, vt);
        e.mem.set_u32(door, vt);
        e.mem.set_u32(vt + 0x14, 0xdead_1100);
        e.mem.set_u32(vt + 0x1f4, 0xdead_1300);
        e.mem.set_u32(vt + 0x130, 0xdead_1400);
        e.register_double(0xdead_1100, |_, _| 0u32.into_ret());
        e.register_double(0xdead_1300, |_, a| (a[0] + 48).into_ret());
        e.register_double(0xdead_1400, |_, a| (a[0] + 16).into_ret());
        e.mem.set_u32(p + 4, controller);
        e.mem.set_u32(controller + 0xbc, actor);
        e.mem.set_u32(controller + 0x80, group);
        e.mem.set_u32(p + 16, c.word(0));
        e.mem.set_u32(p + 0x38, door);
        e.mem.set_f32(p + 0x2c, 1.25);
        e.mem.set_f32(door + 0x34, -123.);
        if c.word(1) != 0 {
            e.mem.set_u32(p + 0x3c, door);
            e.mem.set_u32(group + 0xd4, handler);
            e.mem.set_f32(handler + 0x18, 0.625);
        }
        if c.word(1) > 1 {
            e.mem.set_f32(p + 0x1c, 8.);
        }
        if c.word(1) == 3 {
            e.mem.set_u32(group + 0xfc, door);
        }
        e.mem.set_f32(p + 0x20, 6.);
        e.mem.set_f32(group + 0xe0, 5.);
        e.mem.set_f32(group + 0xe4, 15.);
        e.mem.set_u32(group + 0xd0, 3);
        e.mem.set_f32(group + 0x10c, 17.5);
        vec![p, printer, 23, 39]
    })
    .goes_by_address(&[0x005d_43c0, 0x0041_d460])
    .run()
    .assert_same();
}
