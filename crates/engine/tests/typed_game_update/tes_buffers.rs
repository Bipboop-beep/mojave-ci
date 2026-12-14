//! Buffer movement, eviction and retention in TES.
#[allow(dead_code)]
#[path = "../typed_cell_refs/terrain_fixture.rs"]
mod terrain_fixture;
use super::{cell, ret, tes, Pass, DATA_HANDLER, GRIDS_TO_LOAD};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::game_update::{tes_buffers as buffers, GAME_UPDATE};
use engine_typed::{ai, cell_refs, crt, distant_terrain, multibound};

const INTERIOR_CAPACITY: u32 = 0x011c_3e38;
const EXTERIOR_CAPACITY: u32 = 0x011c_3c90;
const VALUE: u32 = 4;
const INTERIOR: u32 = 0x38;
const EXTERIOR: u32 = 0x3c;
const WORD: u32 = 4;
const CELL_FLAGS: u32 = 0x24;
const CELL_STATE: u32 = 0x26;
const CELL_DATA: u32 = 0x48;
const CELL_WORLD: u32 = 0xc0;
const WORLD: u32 = 0x88;
const TERRAIN: u32 = 0x3c;
const UNLOAD: u32 = 0x0046_2290;
const PINNED: u32 = 0x0055_7090;
const PLAIN: u8 = 3;
const ATTACHING: u8 = 5;
const LOADED: u8 = 6;
const SIDE: u32 = 2;

fn compare(diff: Diff) -> Diff {
    diff.family(&GAME_UPDATE)
        .goes_by_address(&[0x0045_1570, 0x0055_7090])
        .family(&leaf::LEAVES)
        .family(&multibound::MULTIBOUND)
        .family(&cell_refs::CELL_REFS)
        .family(&distant_terrain::DISTANT_TERRAIN)
        .family(&crt::CRT)
        .family(&ai::AI)
        // The native grid coordinate readers inline GetExteriorData.
        .ignore_calls(&[0x0054_45d0])
}

fn table(e: &mut Engine, t: u32, at: u32, setting: u32, cells: &[u32]) -> u32 {
    let n = u32::try_from(cells.len()).unwrap();
    e.mem.set_u32(setting + VALUE, n);
    let base = e.mem.alloc(WORD * n.max(1));
    e.mem.set_u32(t + at, base);
    for (i, c) in cells.iter().enumerate() {
        e.mem.set_u32(base + WORD * u32::try_from(i).unwrap(), *c);
    }
    base
}

fn setup(e: &mut Engine, current: u32, interiors: &[u32], exteriors: &[u32]) -> u32 {
    const HANDLER: u32 = 0x0350_0000;
    for setting in [INTERIOR_CAPACITY, EXTERIOR_CAPACITY, GRIDS_TO_LOAD] {
        e.map(setting, VALUE + WORD);
    }
    e.map(DATA_HANDLER, WORD);
    e.mem.set_u32(DATA_HANDLER, HANDLER);
    e.mem.set_u32(GRIDS_TO_LOAD + VALUE, SIDE);
    e.register(UNLOAD, |_, _| Ret::default());
    e.register(PINNED, |_, _| ret(0));
    let t = tes(e, 0, current);
    table(e, t, INTERIOR, INTERIOR_CAPACITY, interiors);
    table(e, t, EXTERIOR, EXTERIOR_CAPACITY, exteriors);
    t
}

fn exterior(e: &mut Engine, state: u8) -> u32 {
    let c = cell(e, false, false, &[], &[]);
    e.mem.set_u8(c + CELL_STATE, state);
    c
}

const A: u32 = 0x0351_0000;
const B: u32 = 0x0352_0000;
const C: u32 = 0x0353_0000;
const D: u32 = 0x0354_0000;
const SEARCH: &[u32] = &[0, A, B, C, D];

#[test]
fn membership_uses_the_right_buffer() {
    Diff::new(entry!(0x0045_4bd0, buffers::contains_interior(u32,u32) -> bool))
        .pass(membership)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_4e20, buffers::contains_exterior(u32,u32) -> bool))
        .pass(membership)
        .run()
        .assert_same();
}

fn membership(diff: Diff) -> Diff {
    compare(diff)
        .inputs(&[Input::Of(SEARCH), Input::Flag])
        .setup(|e, case| {
            let n = case.word(1) as usize;
            let t = setup(e, 0, &[A, 0, B][..3 * n], &[C, D][..2 * n]);
            vec![t, case.word(0)]
        })
}

#[test]
fn add_interior_moves_or_evicts() {
    Diff::new(entry!(0x0045_4c20, buffers::add_interior(u32, u32)))
        .goes_by_address(&[0x0046_2290])
        .pass(compare)
        .inputs(&[Input::Of(SEARCH), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let t = setup(e, 0, &[A, 0, C][..case.word(1) as usize], &[]);
            vec![t, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn add_interior_rechecks_capacity_after_finding_a_cell() {
    Diff::new(entry!(0x0045_4c20, buffers::add_interior(u32, u32)))
        .pass(compare)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let t = setup(e, 0, &[A, B], &[]);
            let _left = case.word(0) + 1;
            vec![t, if case.word(0) == 0 { A } else { B }]
        })
        .run()
        .assert_same();
}

#[test]
fn remove_interior_clears_the_tail_even_after_a_miss() {
    Diff::new(entry!(0x0045_5330, buffers::remove_interior(u32, u32)))
        .goes_by_address(&[0x0046_2290])
        .pass(compare)
        .inputs(&[Input::Of(SEARCH)])
        .setup(|e, case| vec![setup(e, 0, &[A, B, C], &[]), case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn unload_interiors_respects_current_and_pinned() {
    Diff::new(entry!(0x0045_4d50, buffers::unload_interiors(u32,u8) -> i32))
        .goes_by_address(&[0x0046_2290])
        .pass(compare)
        .inputs(&[Input::Of(SEARCH), Input::Flag])
        .setup(|e, case| {
            let t = setup(e, case.word(0), &[A, 0, B, C], &[]);
            e.register(PINNED, |_, a| ret(u32::from(a[0] == B)));
            vec![t, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn add_to_buffer_routes_interiors_and_exteriors() {
    const NO_CELL: u32 = u32::MAX;
    Diff::new(entry!(0x0045_4b90, buffers::add_to_buffer(u32, u32)))
        .goes_by_address(&[0x0046_2290])
        .pass(compare)
        .inputs(&[Input::Of(&[NO_CELL, 0, 1])])
        .setup(|e, case| {
            let t = setup(e, 0, &[A, B], &[0; (SIDE * SIDE) as usize]);
            let c = exterior(e, PLAIN);
            e.mem.set_u8(c + CELL_FLAGS, case.word(0).to_le_bytes()[0]);
            vec![t, if case.word(0) == NO_CELL { 0 } else { c }]
        })
        .run()
        .assert_same();
}

#[test]
fn add_exterior_keeps_the_loaded_square() {
    Diff::new(entry!(0x0045_4e70, buffers::add_exterior(u32, u32)))
        .goes_by_address(&[0x0046_2290])
        .pass(compare)
        .inputs(&[
            Input::Of(&[PLAIN as u32, ATTACHING as u32, LOADED as u32]),
            Input::Of(&[0, 1, 2, 3, 4]),
        ])
        .setup(|e, case| {
            let c = exterior(e, u8::try_from(case.word(0)).unwrap());
            let slots: &[u32] = match case.word(1) {
                0 => &[A, B, C, D],
                1 => &[A, B, C, D, A, B],
                2 => &[A, B, C, D, A, 0],
                3 => &[A, B, C, 0, A, B],
                _ => &[A, B, C, D, A, c],
            };
            vec![setup(e, 0, &[], slots), c]
        })
        .run()
        .assert_same();
}

#[test]
fn move_after_loaded_stops_at_holes_and_unloaded_cells() {
    Diff::new(entry!(0x0045_5130, buffers::move_after_loaded(u32, u32)))
        .pass(compare)
        .inputs(&[Input::Of(SEARCH), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let loaded = exterior(e, LOADED);
            let idle = exterior(e, PLAIN);
            let last = [loaded, idle, 0][case.word(1) as usize];
            let first = if case.word(0) == D { 0 } else { idle };
            let t = setup(e, 0, &[], &[first, A, loaded, last]);
            vec![t, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn sort_exteriors_checks_both_edges_of_each_axis() {
    const GRID_X: u32 = 0x24;
    const GRID_Y: u32 = 0x28;
    const QUEUED_X: u32 = 0x2c;
    const QUEUED_Y: u32 = 0x30;
    const X: i32 = -18;
    const Y: i32 = 32;
    const DELTAS: &[u32] = &[(-2i32) as u32, u32::MAX, 0, 1, 2];
    Diff::new(entry!(0x0045_4fc0, buffers::sort_exteriors(u32)))
        .pass(compare)
        .inputs(&[Input::Of(DELTAS), Input::Of(DELTAS), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let c = exterior(e, PLAIN);
            let xy = e.mem.alloc(WORD * 2);
            e.mem.set_u32(c + CELL_DATA, xy);
            e.mem.set_i32(xy, X + case.word(0) as i32);
            e.mem.set_i32(xy + WORD, Y + case.word(1) as i32);
            let far = exterior(e, PLAIN);
            let end = if case.word(2) == 2 { 0 } else { c };
            let t = setup(e, 0, &[], &[A, B, C, D, far, c, end, far]);
            e.mem
                .set_i32(t + GRID_X, if case.word(2) == 0 { X } else { 0 });
            e.mem.set_i32(t + GRID_Y, 0);
            e.mem.set_i32(t + QUEUED_X, X);
            e.mem.set_i32(t + QUEUED_Y, Y);
            vec![t]
        })
        .run()
        .assert_same();
}

#[test]
fn unload_exteriors_filters_by_state_pin_and_world() {
    const WORLD_SIZE: u32 = 0x100;
    Diff::new(entry!(0x0045_5200, buffers::unload_exteriors(u32,u8,u32) -> i32))
        .goes_by_address(&[0x0046_2290])
        .pass(compare)
        .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let world = e.mem.alloc(WORLD_SIZE);
            if case.word(2) == 2 {
                let terrain = e.mem.alloc(WORLD_SIZE);
                e.mem.set_u32(world + TERRAIN, terrain);
            }
            let loaded = exterior(e, LOADED);
            let pinned = exterior(e, PLAIN);
            let local = exterior(e, PLAIN);
            let foreign = exterior(e, PLAIN);
            for c in [loaded, pinned, local] {
                e.mem.set_u32(c + CELL_WORLD, world);
            }
            e.mem.set_u32(foreign + CELL_WORLD, D);
            let t = setup(e, 0, &[], &[loaded, pinned, 0, local, foreign]);
            e.mem
                .set_u32(t + WORLD, if case.word(2) == 0 { 0 } else { world });
            e.register_double(PINNED, move |_, a| ret(u32::from(a[0] == pinned)));
            vec![t, case.word(0), if case.word(1) == 0 { 0 } else { world }]
        })
        .run()
        .assert_same();
}

#[test]
fn unload_reloads_the_slot_after_the_pin_test() {
    Diff::new(entry!(0x0045_5200, buffers::unload_exteriors(u32,u8,u32) -> i32))
        .goes_by_address(&[0x0046_2290])
        .pass(compare)
        .inputs(&[Input::Of(&[B, C])])
        .setup(|e, case| {
            let t = setup(e, 0, &[], &[A]);
            let slots = e.mem.u32(t + EXTERIOR);
            let replacement = case.word(0);
            e.register_double(PINNED, move |e, _| {
                e.mem.set_u32(slots, replacement);
                ret(0)
            });
            vec![t, 0, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn contains_selects_a_buffer_by_the_interior_bit() {
    Diff::new(entry!(0x0045_3490, buffers::contains(u32,u32) -> u8))
        .pass(compare)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let c = exterior(e, PLAIN);
            e.mem
                .set_u8(c + CELL_FLAGS, u8::try_from(case.word(0)).unwrap());
            let (inside, outside) = if case.word(1) == 1 { (c, A) } else { (B, c) };
            let t = setup(e, 0, &[inside], &[outside]);
            vec![t, if case.word(1) == 0 { 0 } else { c }]
        })
        .run()
        .assert_same();
}

#[test]
fn grid_checks_slots_and_looks_up_missing_cells() {
    const GRID: u32 = 8;
    const GRID_X: u32 = 0x24;
    const GRID_Y: u32 = 0x28;
    const X: i32 = -5;
    const Y: i32 = 10;
    Diff::new(entry!(0x0045_2ed0, buffers::all_cells_in_grid_loaded(u32) -> bool))
        .pass(compare)
        .goes_by_address(&[0x0085_3130])
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 1, SIDE]),
            Input::Of(&[0, A, D]),
            Input::Of(&[0, B, D]),
        ])
        .setup(|e, case| {
            let t = setup(e, 0, &[], &[A, B, C]);
            const WORLD_BYTES: u32 = 0xec;
            e.map(C, WORLD_BYTES);
            e.map(super::TES_OBJECT, WORD);
            let owner = tes(e, 0, 0);
            e.mem.set_u32(super::TES_OBJECT, owner);
            e.mem
                .set_u32(owner + WORLD, if case.word(0) == 0 { 0 } else { C });
            let g = super::grid(
                e,
                case.word(1),
                &[A, case.word(2), C, 0][..(case.word(1) * case.word(1)) as usize],
            );
            e.mem.set_u32(t + GRID, g);
            e.mem.set_i32(t + GRID_X, X);
            e.mem.set_i32(t + GRID_Y, Y);
            let answer = case.word(3);
            terrain_fixture::world_lookup_with(e, true, move |_, _| ret(answer));
            vec![t]
        })
        .run()
        .assert_same();
}

#[test]
fn unload_one_searches_past_pinned_cells_only_indoors() {
    const GRID: u32 = 8;
    const GRID_RESET: u32 = 0x00ff_4008;
    const RESET_SLOT: u32 = 8;
    const RESET_FIRST: u32 = 0x0045_1570;
    const GRID_FLAG: u32 = 0x0118_9184;
    const WORLD_SIZE: u32 = 0x100;
    Diff::new(entry!(0x0045_3a80, buffers::unload_one(u32) -> bool))
        .goes_by_address(&[0x0046_2290])
        .pass(compare)
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, A, B]),
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Flag,
        ])
        .setup(|e, case| {
            let idle = exterior(e, PLAIN);
            let loaded = exterior(e, LOADED);
            let pinned = exterior(e, PLAIN);
            let slots = match case.word(2) {
                0 => [0, 0, 0, 0, 0, 0],
                1 => [loaded, 0, pinned, idle, 0, 0],
                2 => [0, 0, 0, 0, idle, loaded],
                3 => [0, 0, 0, 0, idle, pinned],
                4 => [0, 0, 0, 0, idle, 0],
                _ => [idle, 0, 0, 0, 0, 0],
            };
            let current = if case.word(0) == 0 { 0 } else { A };
            let t = setup(e, current, &[case.word(1), 0, current], &slots);
            let g = super::grid(e, SIDE, &[]);
            let vt = e.mem.alloc(RESET_SLOT + WORD);
            e.mem.set_u32(vt + RESET_SLOT, GRID_RESET);
            e.mem.set_u32(g, vt);
            e.mem.set_u32(t + GRID, g);
            e.map(GRID_FLAG, 1);
            for f in [GRID_RESET, RESET_FIRST] {
                e.register(f, |_, _| Ret::default());
            }
            if case.word(3) != 0 {
                let w = e.mem.alloc(WORLD_SIZE);
                let manager = e.mem.alloc(WORLD_SIZE);
                e.mem.set_u32(w + TERRAIN, manager);
                e.mem.set_u32(t + WORLD, w);
            }
            e.register_double(PINNED, move |_, a| ret(u32::from(a[0] == pinned)));
            vec![t]
        })
        .run()
        .assert_same();
}
