use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::{ai, cell_refs, dispatch, pathing, scene, scripts};

#[test]
fn avoidance_without_threat_nodes() {
    Diff::new(entry!(0x009d_82e0, ai::move_ai::build_avoidance(Ptr, Ptr)))
        .family_with_doubles(&ai::AI)
        .family(&scene::SCENE)
        .family_with_doubles(&dispatch::DISPATCH)
        .family(&pathing::PATHING)
        .family_with_doubles(&cell_refs::CELL_REFS)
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
    .family_with_doubles(&ai::AI)
    .family(&engine_core::typed::leaf::LEAVES)
    .family_with_doubles(&cell_refs::CELL_REFS)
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
    .goes_by_address(&[0x0052_7a80])
    .family_with_doubles(&ai::AI)
    .family(&engine_core::typed::leaf::LEAVES)
    .family_with_doubles(&cell_refs::CELL_REFS)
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
    .family_with_doubles(&ai::AI)
    .family(&engine_core::typed::leaf::LEAVES)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .family(&pathing::PATHING)
    .family_with_doubles(&dispatch::DISPATCH)
    .family_with_doubles(&engine_typed::forms::FORMS)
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

#[test]
fn hiding_timeout_and_cover_changes() {
    Diff::new(entry!(0x009d_6140, ai::hiding::update(Ptr)))
        .goes_by_address(&[0x0052_7a40])
        .family_with_doubles(&ai::AI)
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&cell_refs::CELL_REFS)
        .family(&pathing::PATHING)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::facegen::FACEGEN)
        .family_with_doubles(&engine_typed::interface::INTERFACE)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6]), Input::Flag, Input::Flag])
        .setup(|e, c| {
            for page in [0x0101_2000, 0x0101_7000, 0x011c_f000, 0x011f_1000] {
                e.map(page, 0x1000);
            }
            e.mem.set_f64(0x0101_2070, 1.);
            e.mem.set_f64(0x0101_7a10, 4096.);
            e.mem.set_f32(0x011c_fde8, 100.);
            let mode = c.word(0);
            e.mem.set_f32(
                0x011f_1bf0,
                match mode {
                    0 => 15.,
                    1 => 6.,
                    _ => 9.,
                },
            );
            let p = e.mem.alloc(0x80);
            let vt = e.mem.alloc(0x200);
            let controller = e.mem.alloc(0x200);
            let state = e.mem.alloc(0x300);
            let actor = e.mem.alloc(0x100);
            let target = e.mem.alloc(0x100);
            let record = e.mem.alloc(0x40);
            e.mem.set_u32(p + 4, controller);
            e.mem.set_u32(controller + 0xbc, actor);
            e.mem.set_u32(controller + 0x9c, state);
            e.mem.set_u32(p + 0x10, 2);
            e.mem.set_f32(p + 0x18, 5.);
            e.mem.set_f32(p + 0x1c, 5.);
            e.mem.set_u8(p + 0x3c, c.word(1).to_le_bytes()[0]);
            e.mem.set_u8(p + 0x3d, c.word(2).to_le_bytes()[0]);
            e.mem.set_u8(state + 0xd8, 1);
            e.mem.set_u8(state + 0x71, u8::from(mode >= 3));
            if mode == 2 {
                e.mem.set_u32(state + 0xc4, record);
                e.mem.set_u8(record, 1);
            }
            if mode >= 4 {
                e.mem.set_u32(controller + 0xc0, target);
            }
            if mode == 6 {
                e.mem.set_f32(state + 0xa0, 8.);
            }
            e.mem.set_u32(actor, vt);
            e.mem.set_u32(target, vt);
            e.mem
                .set_f32(target + 48, if mode == 4 { 50. } else { 125. });
            e.mem.set_u32(vt + 0x1f4, 0xdead_1300);
            e.register_double(0xdead_1300, |_, a| (a[0] + 48).into_ret());
            e.register_double(0x0052_7a40, |e, a| {
                let dx = f64::from(e.mem.f32(a[0]) - e.mem.f32(a[1]));
                (dx * dx).into_ret()
            });
            vec![p]
        })
        .goes_by_address(&[0x005d_43c0, 0x0041_d460])
        .run()
        .assert_same();
}

#[test]
fn cover_waiting_holding_and_expiry() {
    Diff::new(entry!(0x009d_25b0, ai::in_cover::update(Ptr)))
        .family_with_doubles(&ai::AI)
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&cell_refs::CELL_REFS)
        .family(&pathing::PATHING)
        .family(&engine_typed::magic::MAGIC)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&dispatch::DISPATCH)
        .inputs(&[
            Input::Of(&[3, 7, 8]),
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Flag,
        ])
        .setup(|e, c| {
            for page in [
                0x0101_1000,
                0x0101_2000,
                0x0101_6000,
                0x0101_d000,
                0x0109_1000,
                0x011f_1000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f64(0x0101_1590, 2.);
            e.mem.set_f64(0x0101_db80, 4.);
            e.mem.set_f32(0x0101_62c0, 2.);
            e.mem.set_f64(0x0109_1138, 256.);
            e.mem.set_f32(0x011f_1bf0, 10.);
            let p = e.mem.alloc(0x80);
            let vt = e.mem.alloc(0x200);
            let controller = e.mem.alloc(0x200);
            let state = e.mem.alloc(0x300);
            let actor = e.mem.alloc(0x100);
            let target = e.mem.alloc(0x100);
            let cover = e.mem.alloc(0x100);
            let mode = c.word(1);
            e.mem.set_u32(p + 4, controller);
            e.mem.set_u32(controller + 0xbc, actor);
            e.mem.set_u32(controller + 0xc0, target);
            e.mem.set_u32(controller + 0x9c, state);
            e.mem.set_u32(p + 0x10, c.word(0));
            e.mem.set_u32(p + 0x14, cover);
            // Using the secondary slot lets us observe the failure paths without deleting the tested cover.
            if mode != 0 {
                e.mem.set_u32(state + 0xe8, cover);
            }
            e.mem.set_u8(state + 0x71, 1);
            e.mem.set_u8(state + 0x72, u8::from(mode >= 3));
            e.mem.set_f32(p + 0x3c, 5.);
            e.mem.set_f32(p + 0x44, 8.);
            e.mem.set_f32(p + 0x48, if mode == 1 { 1. } else { 5. });
            e.mem.set_f32(p + 0x5c, if mode == 1 { 1. } else { 8. });
            e.mem.set_f32(p + 0x60, if mode == 2 { 10. } else { 5. });
            if mode >= 4 {
                e.mem.set_f32(p + 0x64, if mode == 4 { 9. } else { 1. });
                e.mem.set_f32(p + 0x68, 2.);
            }
            e.mem.set_u32(actor, vt);
            e.mem.set_u32(target, vt);
            e.mem
                .set_f32(target + 48, if c.word(2) == 0 { 5. } else { 200. });
            e.mem.set_u32(vt + 0x1f4, 0xdead_1300);
            e.register_double(0xdead_1300, |_, a| (a[0] + 48).into_ret());
            vec![p]
        })
        .run()
        .assert_same();
}

#[test]
fn search_start_fade_and_look_around() {
    Diff::new(entry!(0x009d_8d40, ai::search::update(Ptr)))
        .family_with_doubles(&ai::AI)
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&cell_refs::CELL_REFS)
        .family(&pathing::PATHING)
        .family(&engine_typed::magic::MAGIC)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&dispatch::DISPATCH)
        .inputs(&[
            Input::Of(&[0, 4, 5, 6, 7, 9]),
            Input::Of(&[0, 1, 2]),
            Input::Flag,
        ])
        .setup(|e, c| {
            for page in [0x0101_2000, 0x0101_6000, 0x011f_1000] {
                e.map(page, 0x1000);
            }
            e.mem.set_f64(0x0101_2070, 1.);
            e.mem.set_f32(0x0101_62c0, 2.);
            e.mem.set_f32(0x011f_1bf0, 10.);
            let p = e.mem.alloc(0x80);
            let controller = e.mem.alloc(0x200);
            let state = e.mem.alloc(0x300);
            let actor = e.mem.alloc(0x200);
            let group = e.mem.alloc(0x200);
            let process = e.mem.alloc(0x500);
            let mode = c.word(1);
            e.mem.set_u32(p + 4, controller);
            e.mem.set_u32(controller + 0xbc, actor);
            e.mem.set_u32(controller + 0x9c, state);
            e.mem.set_u32(controller + 0x80, group);
            e.mem.set_u32(controller + 0x144, 4);
            if mode != 0 {
                e.mem.set_u32(actor + 0x68, process);
            }
            e.mem
                .set_f32(process + 0x3ec, if mode == 1 { 0. } else { 1. });
            e.mem.set_u32(p + 0x10, c.word(0));
            e.mem.set_u32(p + 0x3c, 0);
            e.mem.set_f32(p + 0x1c, 5.);
            e.mem
                .set_f32(p + 0x20, if c.word(2) == 0 { 5. } else { 2. });
            e.mem.set_f32(group + 0xe0, if mode == 0 { 6. } else { 1. });
            if mode == 2 {
                e.mem.set_u32(group + 0xfc, actor);
            }
            vec![p]
        })
        .goes_by_address(&[0x005d_43c0, 0x0041_d460])
        .run()
        .assert_same();
}

#[test]
fn search_travel_wait_failure_and_arrival() {
    Diff::new(entry!(0x009d_8d40, ai::search::update(Ptr)))
        .family_with_doubles(&ai::AI)
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&cell_refs::CELL_REFS)
        .family(&pathing::PATHING)
        .family(&engine_typed::magic::MAGIC)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family_with_doubles(&dispatch::DISPATCH)
        .inputs(&[Input::Of(&[1, 2, 3, 8]), Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            for page in [
                0x0101_2000,
                0x0101_6000,
                0x0101_d000,
                0x011c_f000,
                0x011f_1000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(0x011f_1bf0, 10.);
            e.mem.set_f64(0x0101_db88, 30.);
            let p = e.mem.alloc(0x80);
            let controller = e.mem.alloc(0x200);
            let state = e.mem.alloc(0x300);
            let actor = e.mem.alloc(0x200);
            let group = e.mem.alloc(0x300);
            let mover = e.mem.alloc(0x200);
            let path = e.mem.alloc(0x100);
            e.mem.set_u32(p + 4, controller);
            e.mem.set_u32(controller + 0xbc, actor);
            e.mem.set_u32(controller + 0x9c, state);
            e.mem.set_u32(controller + 0x80, group);
            e.mem.set_u32(actor + 0x190, mover);
            e.mem.set_u32(p + 0x10, c.word(0));
            for off in [0x14, 0x24] {
                e.mem.set_f32(p + off, 9.);
                e.mem.set_f32(p + off + 4, 3.);
            }
            e.mem.set_u8(mover + 0x70, u8::from(c.word(1) == 1));
            e.mem.set_u8(mover + 0x74, u8::from(c.word(1) == 0));
            e.mem.set_u32(mover + 0x6c, 6);
            e.mem.set_u32(mover + 0x20, path);
            e.mem.set_u32(path + 0x10, 1);
            e.mem.set_i32(path + 0x18, -1);
            vec![p]
        })
        // The mover reads the path pointer, node count and path flags in place.
        .ignore_calls(&[0x005a_4320, 0x0055_9450, 0x0076_b610, 0x006b_05d0])
        .run()
        .assert_same();
}

const RANGED_G91_SITE: u32 = 0x009d_10f3;
const RANGED_G91_MODE: u32 = 0x011a_0800;

fn ranged_g91_seam(e: &mut Engine, _: &[u32]) -> Option<u32> {
    match e.mem.u32(RANGED_G91_MODE) {
        1 => Some(1),
        2 => Some(0x100),
        _ => None,
    }
}

#[test]
fn ranged_update_and_g91_seam() {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    Diff::new(entry!(0x009d_0a30, ai::ranged::update(Ptr)))
        .family_with_doubles(&ai::AI)
        .family(&engine_typed::ai_queries::AI_QUERIES)
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::animation::ANIMATION)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::collision::COLLISION)
        .family(&engine_typed::crt::CRT)
        .family_with_doubles(&dispatch::DISPATCH)
        .family(&engine_typed::draw_f::DRAW_F)
        .family(&engine_typed::extra_data::EXTRA_DATA)
        .family(&engine_typed::facegen::FACEGEN)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family(&engine_typed::havok::HAVOK)
        .family_with_doubles(&engine_typed::interface::INTERFACE)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::multibound::MULTIBOUND)
        .family(&engine_typed::pathing::PATHING)
        .family(&scene::SCENE)
        .family(&scripts::SCRIPTS)
        .family(&engine_typed::sky::SKY)
        .goes_by_address(&[
            0x0052_5a90,
            0x0062_e230,
            0x0064_5c80,
            0x0097_ee90,
            0x0043_90c0,
            0x0070_f490,
            0x0051_f5f0,
            0x0064_5c60,
            0x00fd_f044,
        ])
        .ignore_calls(&[0x0040_19d0, 0x00ec_6054, 0x00ed_27c5, 0x00ec_605d])
        .inputs(&[
            // jip mode: 0 = off, 1 = installed only, 2 = fixes + Some(1),
            // 3 = fixes + Some(0x100), 4 = fixes + None
            Input::Of(&[0, 1, 2, 3, 4]),
            // target present (1) or null (0)
            Input::Flag,
            // procedure state: 0 idle, 1 firing, 2 cooldown, 3 suppressive
            Input::Of(&[0, 1, 2, 3]),
            // weapon present (1) or missing (0)
            Input::Flag,
        ])
        .setup(|e, c| {
            for page in [
                0x0101_1000,
                0x0101_2000,
                0x0101_6000,
                0x0101_7000,
                0x0101_a000,
                0x0101_e000,
                0x0101_f000,
                0x0102_3000,
                0x0108_4000,
                0x0109_0000,
                0x011a_0000,
                0x011c_3000,
                0x011c_5000,
                0x011c_6000,
                0x011c_a000,
                0x011c_e000,
                0x011c_f000,
                0x011d_e000,
                0x011d_f000,
                0x011f_1000,
                0x011f_4000,
                0x0126_7000,
                0x0126_8000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(0x0101_62c0, 2.0);
            e.mem.set_u64(0x0101_7cf8, 0x3eb0_c6f7_a000_0000);
            e.mem.set_f64(0x0101_a6b0, -1.0);
            e.mem.set_f32(0x0101_e580, 15.0);
            e.mem.set_f32(0x0101_ff50, core::f32::consts::TAU);
            e.mem.set_f32(0x0109_0e90, f32::MAX);
            e.mem.set_f64(0x0101_1588, 0.5);
            e.mem.set_f64(0x0101_2060, 0.0);
            e.mem.set_f64(0x0102_3128, core::f64::consts::PI / 180.0);
            e.mem.set_f32(0x011f_1bf0, 10.0);
            let p = e.mem.alloc(0x60);
            let controller = e.mem.alloc(0x200);
            let attacker = e.mem.alloc(0x200);
            let target = e.mem.alloc(0x200);
            let weapon = e.mem.alloc(0x200);
            let style = e.mem.alloc(0x100);
            let group = e.mem.alloc(0x100);
            let animation = e.mem.alloc(0x100);
            let object = e.mem.alloc(0x100);
            let projectile = e.mem.alloc(0x100);
            let position = e.mem.alloc(0x10);
            let target_pos = e.mem.alloc(0x10);
            e.mem.set_f32(position, 0.0);
            e.mem.set_f32(position + 4, 0.0);
            e.mem.set_f32(position + 8, 0.0);
            e.mem.set_f32(target_pos, 100.0);
            e.mem.set_f32(target_pos + 4, 25.0);
            e.mem.set_f32(target_pos + 8, 0.0);
            let state = e.mem.alloc(0x120);
            let actor_vt = e.mem.alloc(0x800);
            let obj_vt = e.mem.alloc(0x800);
            let dialogue_mgr = e.mem.alloc(0x40);
            let combat_mgr = e.mem.alloc(0x40);

            e.mem.set_u32(0x011f_1708, dialogue_mgr);
            e.mem.set_u32(0x011f_1958, combat_mgr);

            // Provide safe defaults for any vtable slot invoked by sub-helpers.
            e.register_double(0xdead_0000, |_, _| 0u32.into_ret());
            for off in (0..0x800).step_by(4) {
                e.mem.set_u32(actor_vt + off, 0xdead_0000);
            }
            for off in (0..0x800).step_by(4) {
                e.mem.set_u32(obj_vt + off, 0xdead_0000);
            }
            e.mem.set_u32(actor_vt + 0x1d8, 0xdead_01d8);
            e.mem.set_u32(actor_vt + 0x1dc, 0xdead_01dc);
            e.mem.set_u32(actor_vt + 0x1e4, 0xdead_01e4);
            e.mem.set_u32(actor_vt + 0x1f4, 0xdead_01f4);
            e.mem.set_u32(obj_vt + 0x3f8, 0xdead_03f8);
            e.mem.set_u32(obj_vt + 0x3e4, 0xdead_03e4);
            e.mem.set_u32(obj_vt + 0x438, 0xdead_0438);
            e.mem.set_u32(obj_vt + 0x43c, 0xdead_043c);
            e.register_double(0xdead_01d8, |_, a| a[1].into_ret());
            e.register_double(0xdead_01dc, |_, a| a[1].into_ret());
            e.register_double(0xdead_01e4, move |_, _| animation.into_ret());
            e.register_double(0xdead_01f4, move |_, a| {
                if a[0] == target {
                    target_pos.into_ret()
                } else {
                    position.into_ret()
                }
            });
            e.register_double(0xdead_03f8, |_, _| 1u32.into_ret());
            e.register_double(0xdead_03e4, |_, _| u32::MAX.into_ret());
            e.register_double(0xdead_0438, |_, _| 1u32.into_ret());
            e.register_double(0xdead_043c, |_, _| 0u32.into_ret());

            e.mem.set_u32(attacker, actor_vt);
            e.mem.set_u32(attacker + 0x68, object);
            e.mem.set_u32(target, actor_vt);
            e.mem.set_u32(object, obj_vt);
            let cell = e.mem.alloc(0x100);
            e.mem.set_u32(attacker + 0x40, cell);
            e.mem.set_u32(target + 0x40, cell);

            e.mem.set_u32(p + 4, controller);
            e.mem.set_u32(p + 0x10, c.word(2));
            e.mem.set_u32(controller + 0x80, group);
            e.mem.set_u32(controller + 0x9c, state);
            e.mem.set_u32(controller + 0xbc, attacker);
            e.mem
                .set_u32(controller + 0xc0, if c.word(1) != 0 { target } else { 0 });
            e.mem
                .set_u32(controller + 0xf0, if c.word(3) != 0 { weapon } else { 0 });
            e.mem.set_u32(controller + 0xf4, style);

            e.register_double(0x0052_5a90, move |_, _| projectile.into_ret());
            e.register_double(0x0064_5c80, |_, _| 0u32.into_ret());
            e.register_double(0x0097_ee90, |_, _| 0u32.into_ret());
            e.register_double(0x0043_90c0, |_, _| 0u32.into_ret());
            e.register_double(0x0070_f490, |_, _| 0u32.into_ret());
            e.register_double(0x0051_f5f0, |_, _| 0x20u32.into_ret());
            e.register_double(0x0064_5c60, |_, _| 1.0f32.to_bits().into_ret());
            let fallback_buf = e.mem.alloc(0x40);
            e.register_double(0x00fd_f044, move |_, _| fallback_buf.into_ret());

            e.on_site(SiteSlot::new(Owner::Jip, RANGED_G91_SITE), ranged_g91_seam);
            match c.word(0) {
                0 => {
                    e.set_jip_patches(0);
                    e.mem.set_u32(RANGED_G91_MODE, 1);
                }
                1 => {
                    e.set_jip_patches(jip_patches::INSTALLED);
                    e.mem.set_u32(RANGED_G91_MODE, 1);
                }
                2 => {
                    e.set_jip_patches(jip_patches::INSTALLED | jip_patches::FIXES);
                    e.mem.set_u32(RANGED_G91_MODE, 1);
                }
                3 => {
                    e.set_jip_patches(jip_patches::INSTALLED | jip_patches::FIXES);
                    e.mem.set_u32(RANGED_G91_MODE, 2);
                }
                _ => {
                    e.set_jip_patches(jip_patches::INSTALLED | jip_patches::FIXES);
                    e.mem.set_u32(RANGED_G91_MODE, 0);
                }
            }
            vec![p]
        })
        .run()
        .assert_same();
}

#[test]
fn engage_target_update_states() {
    Diff::new(entry!(0x009d_3b80, ai::engage_target::update(Ptr)))
        .family_with_doubles(&ai::AI)
        .family(&engine_typed::ai_queries::AI_QUERIES)
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::animation::ANIMATION)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&dispatch::DISPATCH)
        .family(&engine_typed::extra_data::EXTRA_DATA)
        .family(&engine_typed::facegen::FACEGEN)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family_with_doubles(&engine_typed::interface::INTERFACE)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::pathing::PATHING)
        .family(&scripts::SCRIPTS)
        .goes_by_address(&[
            0x004d_ff00,
            0x00aa_5140,
            0x00aa_5230,
            0x0099_e190,
            0x009a_0260,
            0x00fd_f060,
            0x00fd_f1c0,
            0x00fd_f1c4,
        ])
        .ignore_calls(&[0x0055_9450])
        .inputs(&[
            // eState: 0, 1, 2, 3, 4, 5, 6, 7, 8
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
            // target present (1) or null (0)
            Input::Flag,
            // controller byte d5 (can engage)
            Input::Flag,
            // the two hold bytes, +31 and +32
            Input::Of(&[0, 1, 2, 3]),
        ])
        .max_cases(144)
        .setup(|e, c| {
            for page in [
                0x0101_1000,
                0x0101_2000,
                0x0101_6000,
                0x0101_7000,
                0x0101_a000,
                0x0101_d000,
                0x0101_e000,
                0x0102_3000,
                0x0102_9000,
                0x0104_e000,
                0x0106_b000,
                0x0107_1000,
                0x0108_e000,
                0x0109_0000,
                0x0109_1000,
                0x0119_e000,
                0x011a_0000,
                0x011a_4000,
                0x011a_c000,
                0x011c_4000,
                0x011c_e000,
                0x011c_f000,
                0x011d_e000,
                0x011f_1000,
                0x011f_4000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(0x011f_1bf0, 10.0);
            e.mem.set_f32(0x0101_62c0, 2.0);
            e.mem.set_f64(0x0101_1588, 0.5);
            e.mem.set_f64(0x0101_2060, 0.0);
            e.mem.set_f64(0x0101_a6b0, -1.0);
            e.mem.set_f64(0x0101_db88, 30.0);
            e.mem.set_f32(0x0109_0e90, f32::MAX);

            let p = e.mem.alloc(0x80);
            let controller = e.mem.alloc(0x200);
            let attacker = e.mem.alloc(0x200);
            let target = e.mem.alloc(0x200);
            let weapon = e.mem.alloc(0x200);
            let state = e.mem.alloc(0x200);
            let object = e.mem.alloc(0x100);
            let mover = e.mem.alloc(0x100);
            e.mem.set_u32(attacker + 0x190, mover);
            e.mem.set_f32(0x0102_90b8, 2.0);
            // The movement flags of the mover's states.
            for (n, flags) in [0x100, 0x100, 0x400, 0x200, 0x200].into_iter().enumerate() {
                e.mem.set_u32(0x011a_4884 + 4 * n as u32, flags);
            }
            // `TES` with an empty navigation mesh map.
            let tes = e.mem.alloc(0x100);
            let nav_mesh_map = e.mem.alloc(0x100);
            e.mem.set_u32(0x011d_ea10, tes);
            e.mem.set_u32(tes + 0xbc, nav_mesh_map);
            let actor_vt = e.mem.alloc(0x800);
            let obj_vt = e.mem.alloc(0x800);
            let pos = e.mem.alloc(0x10);

            e.register_double(0xdead_0000, |_, _| 0u32.into_ret());
            for off in (0..0x800).step_by(4) {
                e.mem.set_u32(actor_vt + off, 0xdead_0000);
                e.mem.set_u32(obj_vt + off, 0xdead_0000);
            }
            e.mem.set_u32(actor_vt + 0x1f4, 0xdead_01f4);
            e.register_double(0xdead_01f4, move |_, _| pos.into_ret());

            e.mem.set_u32(attacker, actor_vt);
            // The values the process caches, asked of the actor.
            e.mem.set_u32(attacker + 0xa8, actor_vt);
            e.mem.set_u32(attacker + 0x68, object);
            // Its child cell table: no parent cell there either, so no world space.
            e.mem.set_u32(attacker + 0x18, obj_vt);
            e.mem.set_u32(target, actor_vt);
            e.mem.set_u32(object, obj_vt);
            e.mem.set_u32(mover, obj_vt);

            e.mem.set_u32(p + 4, controller);
            e.mem.set_u32(p + 0x10, c.word(0));
            e.mem.set_u8(p + 0x31, (c.word(3) & 1) as u8);
            e.mem.set_u8(p + 0x32, (c.word(3) >> 1) as u8);
            e.mem.set_u32(state + 0x1c4, controller);
            e.mem.set_u32(controller + 0x9c, state);
            e.mem.set_u32(controller + 0xbc, attacker);
            e.mem
                .set_u32(controller + 0xc0, if c.word(1) != 0 { target } else { 0 });
            e.mem.set_u8(controller + 0xd5, u8::from(c.word(2) != 0));
            let style = e.mem.alloc(0x100);
            e.mem.set_u32(controller + 0xf4, style);
            e.mem.set_u32(controller + 0xf0, weapon);

            e.register_double(0x004d_ff00, |_, _| 0u32.into_ret());
            e.register_double(0x0099_e190, |_, _| 0u32.into_ret());
            e.register_double(0x009a_0260, |_, _| 0u32.into_ret());
            e.register_double(0x00fd_f060, |_, _| 0u32.into_ret());
            // The mover fills in the path request and starts it, functions with tests of their own.
            e.register_double(0x009d_bc90, |_, _| 0u32.into_ret());
            e.register_double(0x009d_ba30, |_, _| 1u32.into_ret());
            // `InterlockedIncrement` and `InterlockedDecrement`, for the path request's references.
            for (import, step) in [(0x00fd_f1c0, 1u32), (0x00fd_f1c4, u32::MAX)] {
                e.register_double(import, move |e, a| {
                    let count = e.mem.u32(a[0]).wrapping_add(step);
                    e.mem.set_u32(a[0], count);
                    count.into_ret()
                });
            }

            vec![p]
        })
        .run()
        .assert_same();
}

#[test]
fn move_update_states() {
    Diff::new(entry!(0x009d_6ca0, ai::move_update::update(Ptr)))
        .family_with_doubles(&ai::AI)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&cell_refs::CELL_REFS)
        .family_with_doubles(&dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family(&engine_typed::pathing::PATHING)
        .family(&scene::SCENE)
        .family(&scripts::SCRIPTS)
        .family(&engine_typed::sky::SKY)
        .goes_by_address(&[0x0042_ea20, 0x006d_d220, 0x0097_ee90, 0x00fd_f1c0])
        .ignore_calls(&[0x005a_4320, 0x0055_9450, 0x0076_b610, 0x006b_05d0])
        .inputs(&[
            // eState: 1 moving, 2 moving using cover, 3 hiding
            Input::Of(&[1, 2, 3]),
            // target present (1) or null (0)
            Input::Flag,
            // iLocation: 0, 1, 0xf, and 2, the one that searches for cover on the way
            Input::Of(&[0, 1, 0xf, 2]),
        ])
        .setup(|e, c| {
            for page in [
                0x0101_2000,
                0x0101_6000,
                0x0101_d000,
                0x0104_e000,
                0x0106_b000,
                0x0106_c000,
                0x0109_1000,
                0x0119_e000,
                0x011a_0000,
                0x011a_5000,
                0x011c_3000,
                0x011c_e000,
                0x011c_f000,
                0x011d_e000,
                0x011f_1000,
                0x011f_4000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(0x011f_1bf0, 10.0);
            e.mem.set_f64(0x0101_db88, 30.0);
            e.mem.set_f64(0x0106_cd60, 16384.0);

            let p = e.mem.alloc(0x100);
            let controller = e.mem.alloc(0x200);
            let attacker = e.mem.alloc(0x200);
            let target = e.mem.alloc(0x200);
            let state = e.mem.alloc(0x200);
            let mover = e.mem.alloc(0x100);
            let path = e.mem.alloc(0x100);
            e.mem.set_u32(mover + 0x6c, 6);
            e.mem.set_u32(mover + 0x20, path);
            e.mem.set_u32(path + 0x10, 1);
            e.mem.set_i32(path + 0x18, -1);
            let process = e.mem.alloc(0x200);
            let manager = e.mem.alloc(0x100);
            let group = e.mem.alloc(0x100);
            let cell = e.mem.alloc(0x100);
            let tes = e.mem.alloc(0x100);
            let vt = e.mem.alloc(0x400);
            let pos = e.mem.alloc(0x10);
            e.mem.set_u32(0x011d_ea10, tes);
            e.mem.set_u32(0x011f_1958, manager);
            e.mem.set_u32(cell, vt);
            e.mem.set_u32(attacker + 0x40, cell);

            e.register_double(0xdead_0000, |_, _| 0u32.into_ret());
            for off in (0..0x400).step_by(4) {
                e.mem.set_u32(vt + off, 0xdead_0000);
            }
            e.mem.set_u32(vt + 0x1f4, 0xdead_01f4);
            e.register_double(0xdead_01f4, move |_, _| pos.into_ret());

            e.mem.set_u32(attacker, vt);
            e.mem.set_u32(attacker + 0x44 + 0xa8, 0x10);
            e.mem.set_u32(process, vt);
            e.mem.set_u32(attacker + 0x68, process);
            e.mem.set_u32(target, vt);
            e.mem.set_u32(attacker + 0x190, mover);
            e.mem.set_u8(mover + 0x70, 1);
            e.mem.set_u32(p + 4, controller);
            e.mem.set_u32(p + 0x10, c.word(0));
            e.mem.set_u32(p + 0x3c, c.word(2));
            // Eight bytes a location; the third says whether it searches for cover.
            e.mem.set_u8(0x011a_5652 + 2 * 8, 1);
            e.mem
                .set_u32(state + 0x90, if c.word(2) == 2 { 2 } else { 0 });
            e.mem.set_i32(p + 0x60, -1);
            let style = e.mem.alloc(0x100);
            e.mem.set_u32(controller + 0x80, group);
            e.mem.set_u32(controller + 0x9c, state);
            e.mem.set_u32(controller + 0xf4, style);
            e.mem.set_u32(controller + 0xbc, attacker);
            e.mem
                .set_u32(controller + 0xc0, if c.word(1) != 0 { target } else { 0 });
            e.mem.set_u32(state + 0x1c4, controller);

            let loc_buf = e.mem.alloc(0x40);
            e.register_double(0x0042_ea20, |_, a| a[0].into_ret());
            e.register_double(0x006d_d220, move |_, _| loc_buf.into_ret());
            e.register_double(0x00fd_f1c0, |_, _| 0u32.into_ret());
            e.register_double(0x0097_ee90, |_, _| 0u32.into_ret());

            vec![p]
        })
        .run()
        .assert_same();
}
