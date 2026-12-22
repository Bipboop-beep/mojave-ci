//! TES transitions with empty tree and texture maps and real counted locks.
use super::{ret, Pass};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input, MAIN_THREAD, OTHER_THREADS};
use engine_core::typed::leaf;
use engine_typed::game_update::{tes_cells as cells, GAME_UPDATE};
use engine_typed::{crt, dispatch, render, scene};

const ROUNDING_BY_THREAD: [u16; 2] = [MAIN_THREAD, OTHER_THREADS];
const WORD: u32 = 4;
const TES_SIZE: u32 = 0xc4;
const CELL_FLAGS: u32 = 0x24;
const BYTES: &[u32] = &[0, 1, 0x80, 0xff];
const FLAGS: &[u32] = &[0, 0x10, 0x20, 0x4000_0002, u32::MAX];

fn compare(diff: Diff) -> Diff {
    diff.family(&GAME_UPDATE).family(&leaf::LEAVES)
}

fn object(e: &mut Engine, offset: u32, word: u32) -> u32 {
    let base = e.mem.alloc(offset + WORD);
    e.mem.set_u32(base + offset, word);
    base
}

const LOADED_FLAGS: u32 = 0x10;
const FORM_FLAGS: u32 = 0x48;

fn flag_test(diff: Diff, offset: u32, reference: bool) -> Diff {
    const DATA: u32 = 0x64;
    const ADDRESS: u32 = 0x0062_4700;
    compare(diff)
        .inputs(&[Input::Of(FLAGS), Input::Of(FLAGS)])
        .setup(move |e, case| {
            e.register(ADDRESS, |_, a| ret(a[0] + FORM_FLAGS));
            let base = object(e, offset, case.word(0));
            let this = if reference {
                object(e, DATA, if case.word(0) == 0 { 0 } else { base })
            } else {
                base
            };
            vec![this, case.word(1)]
        })
}

#[test]
fn reference_has_flags() {
    Diff::new(entry!(0x0045_23e0, cells::reference_has_flags(u32, u32) -> bool))
        .pass(|d| flag_test(d, LOADED_FLAGS, true))
        .run()
        .assert_same();
}

#[test]
fn loaded_has_flags() {
    Diff::new(entry!(0x0045_2420, cells::loaded_has_flags(u32, u32) -> bool))
        .pass(|d| flag_test(d, LOADED_FLAGS, false))
        .run()
        .assert_same();
}

#[test]
fn form_has_flags() {
    Diff::new(entry!(0x0045_2460, cells::form_has_flags(u32, u32) -> bool))
        .pass(|d| flag_test(d, FORM_FLAGS, false))
        .goes_by_address(&[0x0062_4700])
        .run()
        .assert_same();
}

const LOCK: u32 = 0x011f_4480;
const LOCK_COUNT: u32 = LOCK + WORD;
const CHECK: u32 = 0x011c_70e9;
const ALLOW: u32 = 0xb5;
const THREAD: u32 = 7;

fn cleanup_world(e: &mut Engine, check: u32, allowed: u32) {
    const MANAGER: u32 = 0x011d_5c48;
    const ENTRIES: u32 = 0x011f_4468;
    const PERMITTED: u32 = 0x005d_4a40;
    const THREAD_ID: u32 = 0x00fd_f1d0;
    e.map(MANAGER, WORD);
    let manager = object(e, 0, 0);
    e.mem.set_u32(MANAGER, manager);
    e.map(ENTRIES, LOCK_COUNT + WORD - ENTRIES);
    e.mem.set_u32(ENTRIES, 0);
    e.mem.set_u32(LOCK, THREAD);
    e.mem.set_u32(LOCK_COUNT, 1);
    e.register(THREAD_ID, |_, _| ret(THREAD));
    e.map(CHECK, 1);
    e.mem.set_u8(CHECK, check as u8);
    e.register_double(PERMITTED, move |_, _| ret(allowed));
}

fn cleanup(diff: Diff) -> Diff {
    compare(diff)
        .family(&dispatch::DISPATCH)
        .family(&scene::SCENE)
        .family(&render::RENDER)
}

#[test]
fn cleanup_preserves_slice_steps() {
    use std::cell::RefCell;

    const CLEANUP: u32 = 0x0045_2490;
    const ACQUIRE: u32 = 0x0040_fbf0;
    const FLUSH: u32 = 0x0066_4cd0;
    const PURGE: u32 = 0x00a6_1cd0;
    const RELEASE: u32 = 0x0040_fba0;
    thread_local! {
        static STEPS: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    }
    for spec in ["off", "game_update"] {
        let mut e = Engine::new_untyped_for_test();
        e.typed_apply_for_test(&[&GAME_UPDATE], spec);
        cleanup_world(&mut e, 0, 0);
        for addr in [ACQUIRE, FLUSH, PURGE, RELEASE] {
            e.register(addr, |_, _| Ret::default());
        }
        assert_eq!(
            e.typed_direct(GAME_UPDATE.id, CLEANUP),
            spec == "game_update"
        );
        let tes = object(&mut e, ALLOW, 0);
        e.slice_left = 0;
        e.slice_hook = Some(|_, addr| STEPS.with_borrow_mut(|steps| steps.push(addr)));
        e.call(CLEANUP, &[tes, 1]);
        assert_eq!(
            STEPS.take(),
            [CLEANUP, ACQUIRE, FLUSH, PURGE, FLUSH, RELEASE],
            "{spec}"
        );
    }
}

#[test]
fn cleanup_uses_both_purge_gates() {
    Diff::new(entry!(
        0x0045_2490,
        cells::clean_up_unused_textures(u32, u8)
    ))
    .pass(cleanup)
    .goes_by_address(&[0x005d_4a40])
    .inputs(&[Input::Flag, Input::Flag, Input::Of(BYTES), Input::Flag])
    .setup(|e, case| {
        cleanup_world(e, case.word(0), case.word(1));
        vec![object(e, ALLOW, case.word(2)), case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn purge_permitted() {
    Diff::new(entry!(0x0045_2540, cells::purge_permitted(u32) -> u8))
        .pass(cleanup)
        .goes_by_address(&[0x005d_4a40])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            cleanup_world(e, case.word(0), case.word(1));
            vec![0]
        })
        .run()
        .assert_same();
}

#[test]
fn cleanup_lock_counts() {
    Diff::new(entry!(0x0045_2510, cells::lock_cleanup()))
        .pass(cleanup_lock_counts_setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_2530, cells::unlock_cleanup()))
        .pass(cleanup_lock_counts_setup)
        .run()
        .assert_same();
}

fn cleanup_lock_counts_setup(diff: Diff) -> Diff {
    cleanup(diff)
        .inputs(&[Input::Of(&[1, 2])])
        .setup(|e, case| {
            cleanup_world(e, 0, 0);
            e.mem.set_u32(LOCK_COUNT, case.word(0));
            vec![]
        })
}

fn member(diff: Diff, offset: u32, words: &'static [u32]) -> Diff {
    compare(diff)
        .inputs(&[Input::Of(words)])
        .setup(move |e, case| vec![object(e, offset, case.word(0))])
}

#[test]
fn allow_unused_purge() {
    Diff::new(entry!(0x0045_24f0, cells::allow_unused_purge(u32) -> u8))
        .pass(|d| member(d, ALLOW, BYTES))
        .run()
        .assert_same();
}

#[test]
fn same_grid_centre() {
    const PAIRS: &[(f32, f32)] = &[(0., -0.), (1., 1.), (1., 1.0000001), (f32::NAN, f32::NAN)];
    Diff::new(entry!(0x0045_2df0, cells::same_grid_centre(u32, u32) -> bool))
        .pass(compare)
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let (x, other_x) = PAIRS[case.word(0) as usize];
            let (y, other_y) = PAIRS[case.word(1) as usize];
            let a = object(e, WORD, y.to_bits());
            let b = object(e, WORD, other_y.to_bits());
            e.mem.set_f32(a, x);
            e.mem.set_f32(b, other_x);
            vec![a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn wind_value() {
    const WIND: u32 = 0x011f_940c;
    Diff::new(entry!(0x0045_2e70, cells::wind_value(u8) -> f32))
        .pass(compare)
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Of(BYTES),
            Input::Of(&[0, 1, 0x3f80_0001, 0x7fc0_0001]),
        ])
        .setup(|e, case| {
            e.map(WIND, 2 * WORD);
            e.mem.set_u32(WIND, case.word(1));
            e.mem.set_f32(WIND + WORD, -2.25);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_flag_byte() {
    const FLAG: u32 = 0x0119_b8c8;
    Diff::new(entry!(0x0045_2480, cells::tree_update_flag() -> u8))
        .pass(compare)
        .inputs(&[Input::Of(BYTES)])
        .setup(|e, case| {
            e.map(FLAG, 1);
            e.mem.set_u8(FLAG, case.word(0) as u8);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn grid_flag_stores() {
    Diff::new(entry!(0x0045_2e40, cells::set_grid_load_flag(u8)))
        .pass(grid_flag_stores_setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_4440, cells::set_no_extra_scale(u8)))
        .pass(grid_flag_stores_setup)
        .run()
        .assert_same();
}

fn grid_flag_stores_setup(diff: Diff) -> Diff {
    const MOVING: u32 = 0x011a_f70c;
    const SWITCHING: u32 = 0x011f_9427;

    compare(diff).inputs(&[Input::Of(BYTES)]).setup(|e, case| {
        for at in [MOVING, SWITCHING] {
            e.map(at, WORD);
            e.mem.set_u32(at, 0xa5a5_a5a5);
        }
        case.words()
    })
}

#[test]
fn dirty_grid_string() {
    const DIRTY: u32 = 0x7d;
    Diff::new(entry!(0x0045_2e50, cells::dirty_grid_string(u32)))
        .pass(compare)
        .inputs(&[Input::Of(BYTES)])
        .setup(|e, case| {
            let t = e.mem.alloc(TES_SIZE);
            e.mem.set_u8(t + DIRTY, case.word(0) as u8);
            vec![t]
        })
        .run()
        .assert_same();
}

const CONTEXT_FLAGS: u32 = 0x244;
#[test]
fn keeps_current_grid() {
    Diff::new(entry!(0x0045_2e90, cells::keeps_current_grid(u32) -> bool))
        .pass(|d| member(d, CONTEXT_FLAGS, FLAGS))
        .run()
        .assert_same();
}

#[test]
fn set_grid_loading() {
    Diff::new(entry!(0x0045_3500, cells::set_grid_loading(u32, u8)))
        .pass(compare)
        .inputs(&[Input::Of(FLAGS), Input::Of(BYTES)])
        .setup(|e, case| vec![object(e, CONTEXT_FLAGS, case.word(0)), case.word(1)])
        .run()
        .assert_same();
}

#[test]
fn cancel_exterior_loads() {
    const LOADER: u32 = 0x011c_9618;
    const CANCEL: u32 = 0x0052_8540;
    Diff::new(entry!(0x0045_2eb0, cells::cancel_exterior_loads(u32)))
        .pass(compare)
        .goes_by_address(&[0x0052_8540])
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.map(LOADER, WORD);
            e.mem.set_u32(LOADER, case.word(0));
            e.register(CANCEL, |_, _| Ret::default());
            vec![0]
        })
        .run()
        .assert_same();
}

#[test]
fn collision_listener() {
    const LISTENER_SIZE: u32 = 0xc;
    const LISTENER: u32 = 0x011c_c224;
    const ALLOCATE: u32 = 0x00aa_3e40;
    const CONSTRUCT: u32 = 0x0062_3430;
    Diff::new(entry!(0x0045_3720, cells::collision_listener() -> u32))
        .goes_by_address(&[CONSTRUCT])
        .pass(compare)
        .family(&crt::CRT)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            e.map(LISTENER, WORD);
            let block = e.mem.alloc(LISTENER_SIZE);
            e.mem
                .set_u32(LISTENER, if case.word(0) == 0 { 0 } else { block });
            let success = case.word(1) != 0;
            e.register_double(ALLOCATE, move |_, _| ret(if success { block } else { 0 }));
            e.register(CONSTRUCT, |e, a| {
                e.mem.set_u32(LISTENER, a[0]);
                ret(a[0])
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn location_names() {
    Diff::new(entry!(0x0045_43a0, cells::cell_location_name(u32) -> u32))
        .pass(location_names_setup)
        .goes_by_address(&[0x0040_8da0])
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_4b50, cells::world_location_name(u32) -> u32))
        .pass(location_names_setup)
        .goes_by_address(&[0x0040_8da0])
        .run()
        .assert_same();
}

fn location_names_setup(diff: Diff) -> Diff {
    const CELL_MARKER: u32 = 0x58;
    const WORLD_MARKER: u32 = 0xe0;
    const NAME: u32 = 0x0040_8da0;

    compare(diff)
        .inputs(&[Input::Of(&[CELL_MARKER, WORLD_MARKER])])
        .setup(|e, case| {
            let text = e.mem.alloc(WORD);
            let base = e.mem.alloc(WORLD_MARKER + WORD);
            e.mem.set_u32(base + case.word(0), text);
            e.register(NAME, |e, a| ret(e.mem.u32(a[0])));
            vec![base]
        })
}

#[test]
fn reference_count() {
    const COUNT: u32 = 0x005a_e380;
    Diff::new(entry!(0x0045_4400, cells::reference_count(u32) -> u32))
        .pass(compare)
        .inputs(&[Input::Of(&[0, 7])])
        .setup(|e, case| {
            let count = case.word(0);
            e.register_double(COUNT, move |_, _| ret(count));
            vec![e.mem.alloc(TES_SIZE)]
        })
        .goes_by_address(&[0x005a_e380])
        .run()
        .assert_same();
}

#[test]
fn interior_at() {
    const INTERIOR_BUFFER: u32 = 0x38;
    Diff::new(entry!(0x0045_4420, cells::interior_at(u32, i32) -> u32))
        .pass(compare)
        .inputs(&[Input::Of(&[u32::MAX, 0, 1])])
        .setup(|e, case| {
            let array = e.mem.alloc(3 * WORD);
            for i in 0..3 {
                e.mem.set_u32(array + i * WORD, i + 1);
            }
            vec![object(e, INTERIOR_BUFFER, array + WORD), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn shows_sky() {
    Diff::new(entry!(0x0045_4b10, cells::shows_sky(u32) -> bool))
        .pass(|d| member(d, CELL_FLAGS, BYTES))
        .run()
        .assert_same();
}

#[test]
fn has_terrain_root() {
    Diff::new(entry!(0x0045_4b70, cells::has_terrain_root(u32) -> bool))
        .pass(|d| member(d, WORD, FLAGS))
        .run()
        .assert_same();
}

#[test]
fn sky_mode() {
    const SET_MODE: u32 = 0x0063_a3f0;
    const SKY: u32 = 0x68;
    const BUILT: u32 = 0xf8;
    const NO_CELL: u32 = u32::MAX;
    Diff::new(entry!(0x0045_5400, cells::set_sky_mode(u32, u32)))
        .goes_by_address(&[SET_MODE])
        .pass(compare)
        .family(&scene::SCENE)
        .inputs(&[Input::Flag, Input::Of(&[NO_CELL, 0, 1, 0x80, 0x81])])
        .setup(|e, case| {
            e.register(SET_MODE, |_, _| Ret::default());
            let sky = object(e, BUILT, case.word(0));
            let cell = if case.word(1) == NO_CELL {
                0
            } else {
                object(e, CELL_FLAGS, case.word(1))
            };
            vec![object(e, SKY, sky), cell]
        })
        .run()
        .assert_same();
}

#[test]
fn geometry_face_count() {
    const DATA: u32 = 0xb8;
    Diff::new(entry!(0x0045_67b0, cells::geometry_face_count(u32) -> u16))
        .pass(compare)
        .inputs(&[Input::Of(FLAGS)])
        .setup(|e, case| {
            let data = object(e, FACE_COUNT, case.word(0));
            vec![object(e, DATA, data)]
        })
        .run()
        .assert_same();
}

const FACE_COUNT: u32 = 0x40;
#[test]
fn data_face_count() {
    Diff::new(entry!(0x0045_67e0, cells::data_face_count(u32) -> u16))
        .pass(|d| member(d, FACE_COUNT, FLAGS))
        .run()
        .assert_same();
}

#[test]
fn cell_water_uses_only_the_water_bit() {
    const ADDRESS: u32 = 0x0062_4700;
    Diff::new(entry!(0x0045_2440, cells::is_cell_water(u32) -> bool))
        .pass(compare)
        .inputs(&[Input::Of(&[0, 0x4000_0000, 0xbfff_ffff, u32::MAX])])
        .setup(|e, case| {
            e.register(ADDRESS, |_, a| ret(a[0] + FORM_FLAGS));
            vec![object(e, FORM_FLAGS, case.word(0))]
        })
        .goes_by_address(&[0x0062_4700])
        .run()
        .assert_same();
}
