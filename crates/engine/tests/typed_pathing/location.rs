use super::*;

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

fn location_families(d: Diff) -> Diff {
    beyond_common(d.common())
}

fn beyond_common(d: Diff) -> Diff {
    d.family_with_doubles(&CELL_REFS)
        .family_with_doubles(&engine_typed::game_update::GAME_UPDATE)
        // The array construction and destruction, which the C runtime tests run.
        .goes_by_address(&[0x0040_6d90, 0x00ec_7595, 0x00ec_75b1])
}

#[test]
fn loc_new_from_reference() {
    Diff::new(entry!(
        0x006d_cd70,
        location::new_from_reference(Ptr<_>, Ptr) -> Ptr<_>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .by(location_families)
    .plain(0x006d_cd70)
    .family_with_doubles(&engine_typed::ai_queries::AI_QUERIES)
    .family_with_doubles(&engine_typed::ai::AI)
    .family_with_doubles(&engine_typed::multibound::MULTIBOUND)
    .family(&EXTRA_DATA)
    .goes_by_address(&[0x0045_af00])
    .inputs(&[Input::Of(&[0, 1, 3, 4])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        loc_map_inner(e);
        let p = point(e, [ONE, TWO, TEN]);
        let r = loc_reference(e, p);
        let c = cell(e, false);
        let ws = e.mem.u32(c + CELL_WORLD_SPACE);
        match case.word(0) {
            0 => {
                e.mem.set_u32(CASE_BLK + 8, c);
                e.mem.set_u32(CASE_BLK + 0xc, ws);
            }
            2 => {
                e.mem.set_u32(0x011d_ea3c, r);
                e.mem.set_u32(CASE_BLK + 0x10, c);
            }
            3 => {
                e.mem.set_u32(0x011d_ea3c, r);
                e.mem.set_u32(CASE_BLK + 0x14, ws);
            }
            _ => {}
        }
        vec![raw_location(e), r]
    })
    .run()
    .assert_same();
}

/// The same constructor for the player character in the `TES` singleton's interior cell (the
/// set-up's cell branch).
#[test]
fn loc_new_from_reference_cell() {
    Diff::new(entry!(
        0x006d_cd70,
        location::new_from_reference(Ptr<_>, Ptr) -> Ptr<_>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .by(location_families)
    .plain(0x006d_cd70)
    .family_with_doubles(&engine_typed::ai_queries::AI_QUERIES)
    .family_with_doubles(&engine_typed::ai::AI)
    .family_with_doubles(&engine_typed::multibound::MULTIBOUND)
    .translation_calls_plainly(&[0x006b_7850, 0x006b_78b0])
    .ignore_calls(&[0x006b_78b0])
    .local_at(0x0085_3130, 2, 4)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[2])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        loc_map_inner(e);
        let p = point(e, [ONE, TWO, TEN]);
        let r = loc_reference(e, p);
        let c = cell(e, false);
        e.mem.set_u32(0x011d_ea3c, r);
        e.mem.set_u32(CASE_BLK + 0x10, c);
        let _ = case;
        vec![raw_location(e), r]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_new_at_reference() {
    Diff::new(entry!(
        0x006d_ce10,
        location::new_at_reference(Ptr<_>, u32, Ptr) -> Ptr<_>
    ))
    .family_with_doubles(&engine_typed::ai_queries::AI_QUERIES)
    .goes_by_address(LOCKFREE_HELPERS)
    .by(location_families)
    .plain(0x006d_ce10)
    .family(&EXTRA_DATA)
    .goes_by_address(&[0x0045_af00])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        loc_map_inner(e);
        let p = point(e, [ONE, TWO, TEN]);
        let r = loc_reference(e, p);
        let c = cell(e, false);
        let ws = e.mem.u32(c + CELL_WORLD_SPACE);
        if case.word(0) == 0 {
            e.mem.set_u32(CASE_BLK + 8, c);
            e.mem.set_u32(CASE_BLK + 0xc, ws);
        }
        vec![raw_location(e), p, r]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_new_at_cell() {
    Diff::new(entry!(
        0x006d_ce60,
        location::new_at_cell(Ptr<_>, u32, u32) -> Ptr<_>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .by(location_families)
    .plain(0x006d_ce60)
    .translation_calls_plainly(&[0x006b_7850, 0x006b_78b0])
    .ignore_calls(&[0x006b_78b0])
    .local_at(0x0085_3130, 2, 4)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        loc_map_inner(e);
        let p = point(e, [ONE, TWO, TEN]);
        let c = if case.word(0) == 0 { 0 } else { cell(e, true) };
        vec![raw_location(e), p, c]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_new_at_world_space() {
    Diff::new(entry!(
        0x006d_cea0,
        location::new_at_world_space(Ptr<_>, u32, u32) -> Ptr<_>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .by(location_families)
    .plain(0x006d_cea0)
    .family(&EXTRA_DATA)
    .goes_by_address(&[0x0045_af00])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        loc_map_inner(e);
        let p = point(e, [ONE, TWO, TEN]);
        let c = cell(e, false);
        let ws = if case.word(0) == 0 {
            0
        } else {
            e.mem.u32(c + CELL_WORLD_SPACE)
        };
        vec![raw_location(e), p, ws]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_set_chosen_by_position() {
    Diff::new(entry!(
        0x006d_cfe0,
        location::set_chosen_by_position(Ptr<_>, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .by(location_families)
    .plain(0x006d_cfe0)
    .inputs(&[Input::Of(&[0, 1, 2, 0xff])])
    .setup(|e, case| {
        stand_ins(e);
        let l = loc_at(e, [ONE, TWO, TEN], 0, 0, 0, 0, 0, 0xffff, 3);
        vec![l, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_new_in_triangle() {
    Diff::new(entry!(
        0x006d_d010,
        location::new_in_triangle(Ptr<_>, u32, u32, u16) -> Ptr<_>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .by(location_families)
    .plain(0x006d_d010)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 0xffff])])
    .setup(|e, case| {
        let w = world(e);
        let p = point(e, [ONE, TWO, HALF]);
        let info = if case.word(0) == 0 {
            w.info
        } else {
            w.other_info
        };
        vec![raw_location(e), p, info, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_new_from_location() {
    Diff::new(entry!(
        0x006d_d0d0,
        location::new_from_location(Ptr<_>, u32, Ptr<_>) -> Ptr<_>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .by(location_families)
    .translation_calls_plainly(&[0x006d_d610, 0x006d_d4f0])
    .plain(0x006d_d0d0)
    .translation_calls_plainly(&[0x006b_7850, 0x006b_78b0])
    .ignore_calls(&[0x006b_78b0])
    .local_at(0x0085_3130, 2, 4)
    .by(loc_mesh_branch)
    .family(&EXTRA_DATA)
    .goes_by_address(&[0x0046_4ff0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        let w = world(e);
        loc_map_inner(e);
        let p = point(e, [ONE, TWO, HALF]);
        let (info, list, cell, world_, key, triangle, flags) = match case.word(0) {
            // No info: the mesh does not load, the set-up falls back.
            0 => (0, 0, cell(e, false), 0, 0, 0xffff, 0),
            // An info with a mesh and a triangle for the position.
            1 => (w.info, 0, 0, w.other_info, 0x123, 1, 2),
            // An info whose mesh does not load.
            _ => (w.other_info, 0, cell(e, true), 0, 0, 0xffff, 0),
        };
        e.mem.set_u32(w.other_info + 0x54, 0);
        let other = loc_at(
            e,
            [ONE, TWO, HALF],
            info,
            list,
            cell,
            world_,
            key,
            triangle,
            flags,
        );
        vec![raw_location(e), p, other]
    })
    .goes_by_address(&[0x005e_eda0])
    .run()
    .assert_same();
}

#[test]
fn loc_new_from_world_location() {
    Diff::new(entry!(
        0x006d_d220,
        location::new_from_world_location(Ptr<_>, u32) -> Ptr<_>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .by(location_families)
    .plain(0x006d_d220)
    .family(&EXTRA_DATA)
    .goes_by_address(&[0x0045_af00])
    .inputs(&[Input::Of(&[1])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        loc_map_inner(e);
        let wl = e.mem.alloc(0x10);
        point_at(e, wl, [ONE, TWO, TEN]);
        let c = cell(e, false);
        e.mem.set_u32(CASE_BLK + 0x18, 0);
        e.mem
            .set_u32(CASE_BLK + 0x1c, e.mem.u32(c + CELL_WORLD_SPACE));
        let _ = case;
        vec![raw_location(e), wl]
    })
    .family_with_doubles(&engine_typed::forms::FORMS)
    .local_at(0x0052_7990, 1, 4)
    .local_at(0x0052_7990, 2, 4)
    .run()
    .assert_same();
}

/// The same constructor with the world location's cell (the set-up's cell branch).
#[test]
fn loc_new_from_world_location_cell() {
    Diff::new(entry!(
        0x006d_d220,
        location::new_from_world_location(Ptr<_>, u32) -> Ptr<_>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .by(location_families)
    .plain(0x006d_d220)
    .translation_calls_plainly(&[0x006b_7850, 0x006b_78b0])
    .ignore_calls(&[0x006b_78b0])
    .local_at(0x0085_3130, 2, 4)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        loc_map_inner(e);
        let wl = e.mem.alloc(0x10);
        point_at(e, wl, [ONE, TWO, TEN]);
        let c = cell(e, false);
        e.mem.set_u32(CASE_BLK + 0x18, c);
        e.mem.set_u32(CASE_BLK + 0x1c, 0);
        vec![raw_location(e), wl]
    })
    .family_with_doubles(&engine_typed::forms::FORMS)
    .local_at(0x0052_7990, 1, 4)
    .local_at(0x0052_7990, 2, 4)
    .run()
    .assert_same();
}

#[test]
fn loc_setup_data() {
    Diff::new(entry!(
        0x006d_d280,
        location::setup_data(Ptr<_>, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .by(location_families)
    .plain(0x006d_d280)
    .family(&EXTRA_DATA)
    .goes_by_address(&[0x0045_af00])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        loc_map_inner(e);
        let p = point(e, [ONE, TWO, TEN]);
        let ws = ws_of(e);
        let i1 = e.mem.alloc(0x58);
        let i2 = e.mem.alloc(0x58);
        let entries = [i1, i2];
        let count = case.word(0);
        let list = if count == 0 {
            0
        } else {
            loc_list(e, &entries[..(count - 1) as usize])
        };
        let tes = e.mem.u32(0x011d_ea10);
        let map = e.mem.u32(tes + TES_NAVMESH_INFO_MAP);
        let inner = e.mem.u32(map + 0x2c + 0x10);
        e.mem.set_u32(inner + 0x10, list);
        vec![raw_location(e), p, 0, ws]
    })
    .run()
    .assert_same();
}

/// The set-up's cell branch: a cell the test accepts, or one it rejects (the worldspace of the
/// cell is stored instead).
#[test]
fn loc_setup_data_cell() {
    Diff::new(entry!(
        0x006d_d280,
        location::setup_data(Ptr<_>, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .by(location_families)
    .plain(0x006d_d280)
    .translation_calls_plainly(&[0x006b_7850, 0x006b_78b0])
    .ignore_calls(&[0x006b_78b0])
    .local_at(0x0085_3130, 2, 4)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        loc_map_inner(e);
        let p = point(e, [ONE, TWO, TEN]);
        let c = if case.word(0) == 0 {
            0
        } else {
            cell(e, case.word(0) == 2)
        };
        vec![raw_location(e), p, c, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_set_info() {
    Diff::new(entry!(0x006d_d3e0, location::set_info(Ptr<_>, u32)))
        .goes_by_address(LOCKFREE_HELPERS)
        .by(location_families)
        .plain(0x006d_d3e0)
        .family(&EXTRA_DATA)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let w = world(e);
            let info = if case.word(0) == 0 {
                w.info
            } else {
                w.other_info
            };
            vec![loc_at(e, [ONE, TWO, TEN], 0, 0, 0, 0, 0, 0xffff, 0), info]
        })
        .run()
        .assert_same();
}

#[test]
fn loc_set_location() {
    Diff::new(entry!(0x006d_d460, location::set_location(Ptr<_>, u32)))
        .goes_by_address(LOCKFREE_HELPERS)
        .by(location_families)
        .plain(0x006d_d460)
        .family(&EXTRA_DATA)
        .goes_by_address(&[0x0045_af00])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            loc_stubs(e);
            loc_double_globals(e);
            loc_map_inner(e);
            let p = point(e, [ONE, TWO, TEN]);
            let ws = ws_of(e);
            // The key for coord the case's word sets; the stored key matches it for case 1.
            e.mem.set_u32(
                CASE_BLK,
                match case.word(0) {
                    0 => 0x111,
                    1 => 0x222,
                    _ => 0x333,
                },
            );
            let key = match case.word(0) {
                1 => 0,
                _ => 0x999,
            };
            let ws = if case.word(0) == 0 { 0 } else { ws };
            let l = loc_at(e, [HALF, TEN, TWO], 0, 0, 0, ws, key, 1, 0);
            vec![l, p]
        })
        .run()
        .assert_same();
}

#[test]
fn loc_set_triangle() {
    Diff::new(entry!(0x006d_d4d0, location::set_triangle(Ptr<_>, u16)))
        .goes_by_address(LOCKFREE_HELPERS)
        .by(location_families)
        .plain(0x006d_d4d0)
        .inputs(&[Input::Of(&[0, 1, 0xffff])])
        .setup(|e, case| {
            stand_ins(e);
            vec![
                loc_at(e, [ONE, TWO, TEN], 0, 0, 0, 0, 0, 3, 0),
                case.word(0),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn loc_best_info() {
    Diff::new(entry!(0x006d_d540, location::best_info(Ptr<_>) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .by(location_families)
        .plain(0x006d_d540)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            stand_ins(e);
            let info = e.mem.alloc(0x58);
            let list = loc_list(e, &[info]);
            let (info_f, list_f, flags) = match case.word(0) {
                0 => (info, 0, 0),
                1 => (0, list, 1),
                2 => (0, list, 0),
                _ => (0, 0, 0),
            };
            vec![loc_at(
                e,
                [ONE, TWO, TEN],
                info_f,
                list_f,
                0,
                0,
                0,
                0xffff,
                flags,
            )]
        })
        .run()
        .assert_same();
}

#[test]
fn loc_chosen_by_position() {
    Diff::new(entry!(
        0x006d_d5a0,
        location::chosen_by_position(Ptr<_>) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .by(location_families)
    .plain(0x006d_d5a0)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0xff])])
    .setup(|e, case| {
        stand_ins(e);
        vec![loc_at(
            e,
            [ONE, TWO, TEN],
            0,
            0,
            0,
            0,
            0,
            0xffff,
            case.word(0) as u8,
        )]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_nav_mesh_infos() {
    Diff::new(entry!(
        0x006d_d5c0,
        location::nav_mesh_infos(Ptr<_>, u32) -> bool
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .by(location_families)
    .plain(0x006d_d5c0)
    .family_with_doubles(&engine_typed::ai::AI)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        let info = e.mem.alloc(0x58);
        let list = loc_list(e, &[info]);
        let out = array(e, 0, 0, 0);
        let (info_f, list_f) = match case.word(0) {
            0 => (info, 0),
            1 => (0, list),
            _ => (0, 0),
        };
        vec![
            loc_at(e, [ONE, TWO, TEN], info_f, list_f, 0, 0, 0, 0xffff, 0),
            out,
        ]
    })
    .goes_by_address(&[0x006f_2290])
    .run()
    .assert_same();
}

#[test]
fn loc_clear_triangle() {
    Diff::new(entry!(0x006d_dbe0, location::clear_triangle(Ptr<_>)))
        .goes_by_address(LOCKFREE_HELPERS)
        .by(location_families)
        .plain(0x006d_dbe0)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            vec![loc_at(e, [ONE, TWO, TEN], 0, 0, 0, 0, 0, 3, 1)]
        })
        .run()
        .assert_same();
}

#[test]
fn loc_is_valid_location() {
    Diff::new(entry!(
        0x006d_ed70,
        location::is_valid_location(Ptr<_>, f32) -> bool
    ))
    .by(location_families)
    .family_with_doubles(&engine_typed::scripts::SCRIPTS)
    .translation_calls_plainly(&[0x006d_d6a0])
    .control_words(ROUNDING_BY_THREAD)
    .local_at(0x005c_3420, 1, 12)
    .local_at(0x006d_7490, 1, 12)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, 0x8000_0000, 0xbe00_0001, 0x3e00_0003, 0x7f80_1234]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        e.map(0x0101_2000, 0x1000);
        e.mem.set_u64(0x0101_2060, 0.0f64.to_bits());
        let exit = case.word(0);
        e.register(0x006d_d6f0, |_, _| ret(0));
        e.register_double(0x006d_7490, move |e, a| {
            let call = e.mem.u32(CASE_BLK);
            assert!(call < 4);
            e.mem.set_u32(CASE_BLK, call + 1);
            for axis in 0..3 {
                log(e, 0x006d_7490 + axis, e.mem.u32(a[1] + 4 * axis));
            }
            ret(u32::from(exit != call + 1))
        });
        let world = world(e);
        let info = loc_info(e, world.mesh, false, 0, &[]);
        let location = loc_at(
            e,
            [0x4000_0001, 0xbf00_0003, 0x3e4c_cccd],
            info,
            0,
            0,
            0,
            0,
            if exit == 0 { 0xffff } else { 1 },
            0,
        );
        vec![location, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_within() {
    Diff::new(entry!(
        0x006d_eeb0,
        location::within(Ptr<_>, Ptr<_>, f32) -> bool
    ))
    .by(location_families)
    .plain(0x006d_eeb0)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[
            0,
            0x8000_0000,
            0x3fc0_0001,
            0x4100_0007,
            0xc180_0001,
            0x7f80_1234,
        ]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        let interior = cell(e, true);
        let exterior = ws_of(e);
        let (cell, world, key, other_cell, other_world, other_key) = match case.word(0) {
            0 => (interior, 0, 0, interior, 0, 0),
            1 => (interior, 0, 0, 0, 0, 0),
            2 => (0, exterior, 0x123, 0, exterior, 0x123),
            3 => (0, exterior, 0x123, 0, exterior, 0x321),
            _ => (0, exterior, 0x123, 0, 0, 0x123),
        };
        let this = loc_at(
            e,
            [0x3f80_0001, 0x4020_0003, 0xbf00_000b],
            0,
            0,
            cell,
            world,
            key,
            0xffff,
            0,
        );
        let other = loc_at(
            e,
            [0x4020_0001, 0x4060_0001, 0x3f00_0003],
            0,
            0,
            other_cell,
            other_world,
            other_key,
            0xffff,
            0,
        );
        vec![this, other, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_save_game() {
    Diff::new(entry!(0x006d_ef40, location::save_game(Ptr<_>, u32)))
        .goes_by_address(LOCKFREE_HELPERS)
        .by(location_families)
        .plain(0x006d_ef40)
        .family_with_doubles(&engine_typed::save::SAVE)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            stand_ins(e);
            loc_stubs(e);
            let info = e.mem.alloc(0x58);
            e.mem.set_u32(info, 0x0abc_0000);
            let (info_f, list_f) = if case.word(0) == 0 {
                (info, 0)
            } else {
                (0, loc_list(e, &[info]))
            };
            let buffer = e.mem.alloc(0x40);
            let c = ws_of(e);
            vec![
                loc_at(e, [ONE, TWO, TEN], info_f, list_f, c, 0, 0x123, 2, 1),
                buffer,
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn loc_load_game() {
    Diff::new(entry!(0x006d_f010, location::load_game(Ptr<_>, u32)))
        .goes_by_address(LOCKFREE_HELPERS)
        .by(location_families)
        .plain(0x006d_f010)
        .family(&EXTRA_DATA)
        .family_with_doubles(&engine_typed::save::SAVE)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .local_at(0x0086_48e0, 1, 4)
        .local_at(0x0086_4980, 1, 1)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            stand_ins(e);
            loc_stubs(e);
            loc_double_globals(e);
            loc_map_inner(e);
            // The save image the load reads: position, the info's id, the cell and worldspace
            // form ids, the key, the triangle, the flags, the list byte.
            let mut image = Vec::new();
            for w in [ONE, TWO, TEN, 0x0abc_0000, 0x11, 0x22, 0x123] {
                image.extend_from_slice(&w.to_le_bytes());
            }
            image.extend_from_slice(&0x237u16.to_le_bytes());
            image.extend_from_slice(&[0x61, u8::from(case.word(0) != 0)]);
            let cell = cell(e, true);
            let world = e.mem.u32(cell + CELL_WORLD_SPACE);
            let mode = case.word(0);
            e.register_double(0x0048_39c0, move |_, a| {
                ret(match a[0] {
                    0x11 if mode < 3 => cell,
                    0x22 if mode == 1 => world,
                    _ => 0,
                })
            });
            e.mem.write(CASE_BLK + 0x100, &image);
            e.mem.set_u32(CASE_BLK + 0x60, 0);
            e.mem.set_u32(CASE_BLK + 0x64, 0);
            let buffer = e.mem.alloc(0x40);
            let l = raw_location(e);
            if mode == 4 {
                // Reads that write nothing: the game cleared its two locals before them.
                e.register(0x0086_48e0, |e, a| {
                    assert_eq!(e.mem.u32(a[1]), 0);
                    ret(0)
                });
                e.register_double(0x0086_4980, move |e, a| {
                    if a[2] == 1 && a[1] != l + 0x26 {
                        assert_eq!(e.mem.u8(a[1]), 0);
                    }
                    ret(0)
                });
            }
            vec![l, buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn loc_scrap_array_new() {
    Diff::new(entry!(0x006d_f180, location::scrap_array_new(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .by(location_families)
        .plain(0x006d_f180)
        .family_with_doubles(&engine_typed::scripts::SCRIPTS)
        .family_with_doubles(&engine_typed::draw_f::DRAW_F)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            loc_stubs(e);
            vec![e.mem.alloc(0x14)]
        })
        .run()
        .assert_same();
}
fn resolution_families(d: Diff) -> Diff {
    d.by(location_families)
        .family(&EXTRA_DATA)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .family_with_doubles(&engine_typed::ai::AI)
        .family_with_doubles(&engine_typed::scripts::SCRIPTS)
        .family_with_doubles(&engine_typed::draw_f::DRAW_F)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .goes_by_address(&[0x0046_4ff0, 0x006f_2290])
}

#[test]
fn loc_resolve_by_position() {
    Diff::new(entry!(
        0x006d_e250,
        location::resolve_by_position(Ptr<_>) -> bool
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .by(resolution_families)
    .by(loc_mesh_branch)
    .plain(0x006d_e250)
    .control_words(ROUNDING_BY_THREAD)
    .local_at(0x005e_0510, 0, 16)
    .local_at(0x006e_5330, 1, 16)
    .local_at(0x007c_b2e0, 1, 4)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        let world = world(e);
        loc_map_inner(e);
        let bounds = loc_bounds(e, case.word(0) == 2);
        let with_bounds = loc_info(e, world.mesh, false, bounds, &[]);
        let no_bounds = loc_info(e, world.mesh, false, 0, &[]);
        let disabled = loc_info(e, world.mesh, true, 0, &[]);
        let failed_load = loc_info(e, 0, false, 0, &[]);
        let (info, list, flags) = match case.word(0) {
            0 => (0, 0, 2),
            1 => (with_bounds, 0, 0),
            2 => (0, loc_list(e, &[with_bounds]), 0),
            3 => (0, loc_list(e, &[with_bounds, no_bounds, with_bounds]), 0),
            4 => (0, 0, 0),
            5 => (disabled, 0, 0),
            6 => (0, loc_list(e, &[]), 0),
            7 => (0, loc_list(e, &[no_bounds, failed_load]), 0),
            _ => {
                e.mem.set_u32(world.mesh + 8, 0x20);
                (0, loc_list(e, &[no_bounds, failed_load]), 0)
            }
        };
        vec![loc_at(
            e,
            [0x3f80_0001, 0x3fff_ffff, 0x3f00_0003],
            info,
            list,
            0,
            0,
            0,
            0xffff,
            flags,
        )]
    })
    .run()
    .assert_same();
}

#[test]
fn loc_neighbours_reach_all() {
    Diff::new(entry!(
        0x006d_e490,
        location::neighbours_reach_all(Ptr<_>) -> bool
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .by(resolution_families)
    .plain(0x006d_e490)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        let infos: [u32; 5] = std::array::from_fn(|_| e.mem.alloc(0x5c));
        let [first, second, third, fourth, stranger] = infos;
        let info = if case.word(0) == 0 { first } else { 0 };
        let list = match case.word(0) {
            0 | 1 => 0,
            2 => loc_list(e, &[]),
            3 => loc_list(e, &[first]),
            4 => loc_list(e, &[first, second]),
            5 => loc_list(e, &[first, second, third, fourth]),
            _ => loc_list(e, &[first, second, third]),
        };
        for (info, offset, pointers) in [
            (first, 0x34, [second, stranger]),
            (second, 0x24, [third, first]),
            (third, 0x24, [fourth, second]),
        ] {
            if case.word(0) >= 4 {
                let data = e.mem.alloc(8);
                for (i, pointer) in pointers.into_iter().enumerate() {
                    e.mem.set_u32(data + 4 * i as u32, pointer);
                }
                e.mem.set_u32(info + offset + 4, data);
                e.mem.set_u32(info + offset + 8, 2);
                e.mem.set_u32(info + offset + 0xc, 2);
            }
        }
        if case.word(0) == 6 {
            e.mem.set_u32(second + 0x24 + 8, 0);
        }
        vec![loc_at(e, [ONE, TWO, TEN], info, list, 0, 0, 0, 0xffff, 0)]
    })
    .run()
    .assert_same();
}
#[test]
fn loc_resolve_closest() {
    Diff::new(entry!(
        0x006d_dc00,
        location::resolve_closest(Ptr<_>) -> bool
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .by(location_families)
    .by(loc_mesh_branch)
    .family(&EXTRA_DATA)
    .family_with_doubles(&engine_typed::dispatch::DISPATCH)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        loc_double_globals(e);
        e.mem.set_f32(0x0101_e2bc, 0.1);
        e.mem.set_f32(0x0101_77e8, 0.9);
        let mode = case.word(0);
        let meshes: [u32; 5] = std::array::from_fn(|i| {
            let mesh = e.mem.alloc(0x108);
            e.mem.set_u32(mesh + 0x1c, 20);
            e.mem.set_u32(mesh + 0x40, u32::from(i != 0));
            e.mem.set_u16(mesh + 0x44, 0x21 + i as u16);
            let centre = match i {
                1 => [0x4120_0004, 0xc120_0009, 0x3e00_0001],
                2 => [0x4040_0003, 0xc080_0007, 0x437a_0001],
                _ => [0x4010_0007, 0xc000_0001, 0x3f00_0005],
            };
            point_at(e, mesh + 0x48, centre);
            mesh
        });
        let infos: [u32; 5] = std::array::from_fn(|i| loc_info(e, meshes[i], i == 4, 0, &[]));
        let missing = loc_info(e, 0, false, 0, &[]);
        let (info, list, triangle) = match mode {
            0 => (0, 0, 0xffff),
            1 => (infos[1], 0, 0x991),
            2 => (missing, 0, 0xffff),
            3 => (infos[0], 0, 0xffff),
            4 | 5 | 10 => (infos[1], 0, 0xffff),
            6 => (0, loc_list(e, &[]), 0xffff),
            7 => (
                0,
                loc_list(e, &[infos[4], missing, infos[0], infos[3]]),
                0xffff,
            ),
            8 => (0, loc_list(e, &[infos[1], infos[2], infos[3]]), 0xffff),
            9 => (0, loc_list(e, &[infos[3]]), 0xffff),
            _ => (0, loc_list(e, &[infos[2], infos[3]]), 0xffff),
        };
        let location = loc_at(
            e,
            [0x3f80_0001, 0xc020_0003, 0x4335_0001],
            info,
            list,
            0,
            0,
            0,
            triangle,
            0,
        );
        e.register_double(0x006d_d280, move |_, a| {
            assert_eq!(a, &[location, location + 4, 0, 0]);
            ret(0)
        });
        e.register_double(0x0069_ad00, move |e, a| {
            let mesh = e.mem.u32(a[0] + 0x54);
            let attempts = e.mem.u32(CASE_BLK + 0xb0);
            e.mem.set_u32(CASE_BLK + 0xb0, attempts + 1);
            if mesh == 0 || (mode == 9 && attempts > 0) {
                return ret(0);
            }
            e.mem.set_u32(a[1], mesh);
            ret(1)
        });
        e.register_double(0x0069_6cf0, move |e, a| {
            assert_eq!(a[1], location + 4);
            if e.mem.u32(a[0] + 0x40) == 0 {
                return ret(0);
            }
            e.mem.set_u16(a[2], e.mem.u16(a[0] + 0x44));
            e.mem.set_u8(a[3], u8::from(matches!(mode, 4 | 7)));
            ret(1)
        });
        e.register_double(0x0055_8220, move |e, a| {
            for axis in 0..3 {
                e.mem
                    .set_u32(a[1] + 4 * axis, e.mem.u32(a[0] + 0x48 + 4 * axis));
            }
            if mode == 5 {
                e.mem.set_u16(location + 0x24, 0x53);
            }
            ret(a[1])
        });
        e.register_double(0x0069_8160, move |e, a| {
            assert_eq!(a[3], u32::MAX);
            if mode == 5 {
                assert_eq!(a[2], 0x53);
            }
            e.mem.set_u32(a[1], u32::from(mode != 10));
            point_at(e, a[1] + 8, [0x4120_0001, 0xc180_0005, 0x3f4c_cccf]);
            ret(a[1])
        });
        e.register_double(0x0045_cbc0, move |_, _| {
            ret_f(if mode == 11 {
                160.0000152587890625
            } else {
                8.000000953674316
            })
        });
        vec![location]
    })
    .run()
    .assert_same();
}
#[test]
fn loc_print_debug_text() {
    Diff::new(entry!(
        0x006d_e790,
        location::print_debug_text(Ptr<_>, u32, u32)
    ))
    .common_without_leaves()
    // The stand-in for the list's count empties a field, so a value kept from before it shows.
    .family_with_doubles(&leaf::LEAVES)
    .by(beyond_common)
    .family_with_doubles(&engine_typed::crt::CRT)
    .family_with_doubles(&engine_typed::dispatch::DISPATCH)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        let mode = case.word(0);
        let cell = e.mem.alloc(0x40);
        let world = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x134);
        let name_slot = VT_FN + 0x130;
        e.mem.set_u32(vtable + 0x130, name_slot);
        e.mem.set_u32(cell, vtable);
        e.mem.set_u32(world, vtable);
        let info = e.mem.alloc(0x5c);
        let other = e.mem.alloc(0x5c);
        e.mem.set_u32(info, 0x07c1_2789);
        e.mem.set_u32(other, 0x03ab_d452);
        let list = if mode == 11 {
            loc_list(e, &[info])
        } else {
            loc_list(e, &[info, other])
        };
        let (info_field, list_field, cell_field, world_field, triangle) = match mode {
            0 => (info, 0, 0, 0, 0x725),
            1 => (info, 0, 0, 0, 0xffff),
            2 => (0, 0, cell, 0, 0xffff),
            3 => (0, list, 0, 0, 0xffff),
            4 | 5 => (0, 0, 0, world, 0xffff),
            10 => (info, loc_list(e, &[]), cell, 0, 0xffff),
            _ => (info, list, 0, 0, 0xffff),
        };
        let location = loc_at(
            e,
            [0xc580_0003, 0x45ff_ffff, 0x7f80_4321],
            info_field,
            list_field,
            cell_field,
            world_field,
            0x324,
            triangle,
            0x52,
        );
        let buffer = e.mem.alloc(0x100);
        let cell_name = e.mem.alloc(8);
        let world_name = e.mem.alloc(8);
        e.mem.write(cell_name, b"Cell\0");
        e.mem.write(world_name, b"World\0");
        e.register_double(name_slot, move |e, a| {
            e.mem.set_u32(location + 0xc, 0x4020_0007);
            assert!(a[0] == cell || a[0] == world);
            ret(if a[0] == cell { cell_name } else { world_name })
        });
        e.register_double(0x0058_7550, move |e, a| {
            assert_eq!(a, &[world, location + 4]);
            e.mem.set_u32(location + 4, 0xc590_0007);
            ret(if mode == 4 { cell } else { 0 })
        });
        e.register_double(0x0044_ddc0, move |e, a| {
            if a[0] == list && matches!(mode, 6..=9 | 11) {
                e.mem.set_u32(location + 0x10, 0);
            }
            ret(e.mem.u32(a[0] + 8))
        });
        e.register_double(0x0069_0800, move |_, a| {
            assert_eq!(a[0], info);
            ret(if matches!(mode, 6 | 11) { 0 } else { world })
        });
        e.register_double(0x006b_7770, move |_, a| {
            assert_eq!(a[0], info);
            ret(if mode == 9 { 0 } else { cell })
        });
        e.register_double(0x0040_8b20, move |_, a| {
            assert_eq!(a, &[cell_name, 0x0101_1584]);
            ret(u32::from(mode == 7))
        });
        e.register(0x0040_6d50, |e, a| {
            log(e, 0x0040_6d50, a[1]);
            ret(0)
        });
        e.register_double(0x0040_6d00, move |e, a| {
            if a[0] == buffer {
                let expected = match mode {
                    0 => 0x0106_cdec,
                    1 => 0x0106_cdd8,
                    2 | 3 | 10 => 0x0106_ce4c,
                    4 => 0x0106_ce28,
                    5 => 0x0106_ce08,
                    6 | 11 => 0x0106_cdb4,
                    7 => 0x0106_cd8c,
                    _ => 0x0106_cd68,
                };
                assert_eq!(a[2], expected);
            }
            for &word in &a[1..] {
                log(e, 0x0040_6d00, word);
            }
            ret(0)
        });
        vec![location, buffer, 0x100]
    })
    .run()
    .assert_same();
}
