//! The differential tests of `engine_typed::cell_refs::tes` (the batch cell-024, `004523e0` to
//! `00457910`): the grid update and cell loading, the cell buffers, the cell switches, the
//! test-all-cells run, the texture-image cache and the land helpers, each against its translation.
//!
//! Every test builds its world from scratch: the globals a function reads are mapped and set, the
//! objects it follows are allocated with their fields written, and every callee it hands work to
//! is either a stand-in registered in the setup or a translation that runs as itself.

#[path = "typed_cell_refs/loaded_scene.rs"]
mod loaded_scene;
#[path = "typed_ai/locks.rs"]
mod locks;
#[allow(dead_code)]
#[path = "typed_cell_refs/terrain_fixture.rs"]
mod terrain_fixture;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::cell_refs::tes;
use engine_typed::cell_refs::CELL_REFS;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// Maps every page these functions' globals and settings live in.
fn map_common(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0109_b000,
        0x0118_6000,
        0x0118_9000,
        0x0119_b000,
        0x011a_9000,
        0x011a_d000,
        0x011a_f000,
        0x011c_3000,
        0x011c_5000,
        0x011c_6000,
        0x011c_7000,
        0x011c_9000,
        0x011c_a000,
        0x011c_c000,
        0x011d_5000,
        0x011d_8000,
        0x011d_d000,
        0x011d_e000,
        0x011d_f000,
        0x011e_0000,
        0x011f_1000,
        0x011f_4000,
        0x011f_6000,
        0x011f_9000,
        0x0120_2000,
        0x0126_7000,
        0x0126_f000,
    ] {
        e.map(page, 0x1000);
    }
}

/// Puts a setting object's value at its `+4`.
fn put_setting(e: &mut Engine, setting: u32, value: u32) {
    e.map(setting & !0xfff, 0x1000);
    e.mem.set_u32(setting + 4, value);
}

fn put_setting_f32(e: &mut Engine, setting: u32, value: f32) {
    e.map(setting & !0xfff, 0x1000);
    e.mem.set_f32(setting + 4, value);
}

fn put_setting_u8(e: &mut Engine, setting: u32, value: u8) {
    e.map(setting & !0xfff, 0x1000);
    e.mem.set_u8(setting + 4, value);
}

/// A `TES` object of its own with every field these tests set.
fn tes_object(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0xc4);
    let grid = e.mem.alloc(0x28);
    let interior = e.mem.alloc(0x40);
    let exterior = e.mem.alloc(0x40);
    e.mem.set_u32(this + 0x08, grid);
    e.mem.set_u32(this + 0x38, interior);
    e.mem.set_u32(this + 0x3c, exterior);
    this
}

// ---------------------------------------------------------------------------
// The small tests of a form's flags and the texture clean-up.
// ---------------------------------------------------------------------------

#[test]
fn fn_00452420_reads_the_loaded_data_flags() {
    Diff::new(entry!(0x0045_2420, engine_typed::game_update::tes_cells::loaded_has_flags(u32, u32) -> bool))
        .family_with_doubles(&CELL_REFS)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            let data = e.mem.alloc(0x20);
            e.mem.set_u32(data + 0x10, case.word(0));
            vec![data, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_004523e0_tests_the_reference_loaded_data() {
    Diff::new(entry!(0x0045_23e0, engine_typed::game_update::tes_cells::reference_has_flags(u32, u32) -> bool))
        .family_with_doubles(&CELL_REFS)
        .goes_by_address(&[0x0045_2420])
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let refr = e.mem.alloc(0x80);
            let loaded = if case.word(0) % 3 == 0 {
                0
            } else {
                let data = e.mem.alloc(0x20);
                e.mem.set_u32(data + 0x10, case.word(0));
                data
            };
            e.mem.set_u32(refr + 0x64, loaded);
            vec![refr, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00452460_tests_a_form_flags_word() {
    Diff::new(
        entry!(0x0045_2460, engine_typed::game_update::tes_cells::form_has_flags(u32, u32) -> bool),
    )
    .family_with_doubles(&CELL_REFS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let form = e.mem.alloc(0x50);
        e.mem.set_u32(form + 0x48, case.word(0));
        vec![form, case.word(0)]
    })
    .goes_by_address(&[0x0062_4700])
    .run()
    .assert_same();
}

#[test]
fn fn_00452440_tests_the_no_attach_flag() {
    Diff::new(
        entry!(0x0045_2440, engine_typed::game_update::tes_cells::is_cell_water(u32) -> bool),
    )
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0045_2460])
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let form = e.mem.alloc(0x50);
        e.mem.set_u32(form + 0x48, case.word(0));
        vec![form]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00452480_reads_its_global() {
    Diff::new(entry!(0x0045_2480, engine_typed::game_update::tes_cells::tree_update_flag() -> u8))
        .family_with_doubles(&CELL_REFS)
        .inputs(&[])
        .setup(|e, _| {
            map_common(e);
            e.set_global(0x0119_b8c8, 0x5au8);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_004524f0_reads_the_purge_flag() {
    Diff::new(
        entry!(0x0045_24f0, engine_typed::game_update::tes_cells::allow_unused_purge(u32) -> u8),
    )
    .family_with_doubles(&CELL_REFS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        map_common(e);
        let this = tes_object(e);
        e.mem.set_u8(this + 0xb5, case.word(0) as u8);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00452510_takes_the_lock() {
    Diff::new(entry!(
        0x0045_2510,
        engine_typed::game_update::tes_cells::lock_cleanup()
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0040_fbf0])
    .inputs(&[])
    .setup(|e, _| {
        map_common(e);
        e.register(0x0040_fbf0, nothing);
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00452530_releases_the_lock() {
    Diff::new(entry!(
        0x0045_2530,
        engine_typed::game_update::tes_cells::unlock_cleanup()
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0040_fba0])
    .inputs(&[])
    .setup(|e, _| {
        map_common(e);
        e.register(0x0040_fba0, nothing);
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00452540_decides_whether_purging_is_allowed() {
    Diff::new(
        entry!(0x0045_2540, engine_typed::game_update::tes_cells::purge_permitted(u32) -> u8),
    )
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x005d_4a40])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        map_common(e);
        e.mem.set_u8(0x011c_70e9, case.word(0) as u8);
        e.register(0x005d_4a40, |_, _| ret(0));
        let this = tes_object(e);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_clean_up_unused_textures_purges_when_allowed() {
    Diff::new(entry!(
        0x0045_2490,
        engine_typed::game_update::tes_cells::clean_up_unused_textures(u32, u8)
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0045_2540])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        map_common(e);
        e.mem.set_u8(0x011c_70e9, 1);
        e.register(0x005d_4a40, |_, _| ret(0));
        e.register(0x0066_4cd0, nothing);
        e.register(0x00a6_1cd0, nothing);
        let this = tes_object(e);
        e.mem.set_u8(this + 0xb5, case.word(0) as u8);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The grid helpers and the small accessors.
// ---------------------------------------------------------------------------

/// Words that make the two float pairs equal, different, and one NaN.
const FLOAT_WORDS: &[u32] = &[0x3f80_0000, 0x4000_0000, 0x7fc0_0000, 0x8000_0000];

/// A page the free stand-ins answer from (the setup writes what each case needs).
const CONTROL: u32 = 0x0300_0000;

fn answer_at_control(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(CONTROL).wrapping_add(a[0] & 0xf))
}

fn flags_at_control(_: &mut Engine, _: &[u32]) -> Ret {
    ret(CONTROL + 0x100)
}

fn answer_control(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(CONTROL))
}

/// A fixed slot address the grid-array stand-in answers.
const SLOT: u32 = CONTROL + 0x200;

fn answer_slot(_: &mut Engine, _: &[u32]) -> Ret {
    ret(SLOT)
}

#[test]
fn fn_00452df0_compares_two_float_pairs() {
    Diff::new(entry!(0x0045_2df0, engine_typed::game_update::tes_cells::same_grid_centre(u32, u32) -> bool))
        .family_with_doubles(&CELL_REFS)
        .inputs(&[Input::Of(FLOAT_WORDS), Input::Of(FLOAT_WORDS)])
        .setup(|e, case| {
            let a = e.mem.alloc(8);
            let b = e.mem.alloc(8);
            e.mem.set_u32(a, case.word(0));
            e.mem.set_u32(a + 4, case.word(1));
            e.mem.set_u32(b, case.word(1));
            e.mem.set_u32(b + 4, case.word(0));
            vec![a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00452e40_stores_its_global() {
    Diff::new(entry!(
        0x0045_2e40,
        engine_typed::game_update::tes_cells::set_grid_load_flag(u8)
    ))
    .family_with_doubles(&CELL_REFS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        map_common(e);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00452e50_sets_the_grid_string_flag() {
    Diff::new(entry!(
        0x0045_2e50,
        engine_typed::game_update::tes_cells::dirty_grid_string(u32)
    ))
    .family_with_doubles(&CELL_REFS)
    .inputs(&[])
    .setup(|e, _| {
        let this = tes_object(e);
        e.mem.set_u8(this + 0x7d, 0);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00452e70_reads_one_of_two_floats() {
    Diff::new(entry!(0x0045_2e70, engine_typed::game_update::tes_cells::wind_value(u8) -> f32))
        .family_with_doubles(&CELL_REFS)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            map_common(e);
            e.mem.set_f32(0x011f_940c, 1.5);
            e.mem.set_f32(0x011f_9410, -2.25);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00452e90_tests_the_script_context_flag() {
    Diff::new(
        entry!(0x0045_2e90, engine_typed::game_update::tes_cells::keeps_current_grid(u32) -> bool),
    )
    .family_with_doubles(&CELL_REFS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let this = e.mem.alloc(0x250);
        e.mem.set_u32(this + 0x244, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_cancel_exterior_cell_loads_calls_the_loader() {
    Diff::new(entry!(
        0x0045_2eb0,
        engine_typed::game_update::tes_cells::cancel_exterior_loads(u32)
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x006e_bde0])
    .inputs(&[])
    .setup(|e, _| {
        map_common(e);
        // The loader's queue is empty: `00527fc0` asks its iterator whether it is done
        // (`00527ffa call 0x6ebde0`) and leaves at once (`00528004 jne 0x52805c`).
        const ITERATOR_DONE: u32 = 0x006e_bde0;
        e.register(ITERATOR_DONE, |_, _| ret(1));
        let loader = e.mem.alloc(0x20);
        e.set_global(0x011c_9618, loader);
        let this = tes_object(e);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_004536e0_reads_the_wind_speed() {
    Diff::new(entry!(0x0045_36e0, tes::fn_004536e0(Ptr) -> f32))
        .family_with_doubles(&CELL_REFS)
        .inputs(&[Input::Of(FLOAT_WORDS)])
        .setup(|e, case| {
            let sky = e.mem.alloc(0x100);
            e.mem.set_u32(sky + 0xcc, case.word(0));
            vec![sky]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00453700_reads_the_wind_angle() {
    Diff::new(entry!(0x0045_3700, tes::fn_00453700(Ptr) -> f32))
        .family_with_doubles(&CELL_REFS)
        .inputs(&[Input::Of(FLOAT_WORDS)])
        .setup(|e, case| {
            let sky = e.mem.alloc(0x100);
            e.mem.set_u32(sky + 0xd0, case.word(0));
            vec![sky]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00453720_finds_or_makes_the_collision_listener() {
    Diff::new(
        entry!(0x0045_3720, engine_typed::game_update::tes_cells::collision_listener() -> u32),
    )
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0040_1000, 0x0062_3430])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        map_common(e);
        if case.word(0) != 0 {
            e.set_global(0x011c_c224, 0x6000_0000u32);
        } else {
            e.set_global(0x011c_c224, 0u32);
            e.register(0x0040_1000, |_, _| ret(0x6100_0000));
            e.register(0x0062_3430, |_, a| ret(a[0] + 0x40));
        }
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00454380_stores_a_byte() {
    Diff::new(entry!(
        0x0045_4380,
        engine_typed::game_update::tes_helpers::set_world_toggle(u32, u8)
    ))
    .family_with_doubles(&CELL_REFS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let this = e.mem.alloc(0x20);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_004543a0_reads_a_location_name() {
    Diff::new(
        entry!(0x0045_43a0, engine_typed::game_update::tes_cells::cell_location_name(u32) -> u32),
    )
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0055_9450])
    .inputs(&[])
    .setup(|e, _| {
        let this = e.mem.alloc(0x100);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00454400_counts_the_reference_list() {
    Diff::new(
        entry!(0x0045_4400, engine_typed::game_update::tes_cells::reference_count(u32) -> u32),
    )
    .family_with_doubles(&CELL_REFS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let this = e.mem.alloc(0x100);
        e.map(CONTROL, 0x1000);
        e.mem.set_u32(CONTROL, case.word(0));
        e.register(0x005a_e380, answer_at_control);
        vec![this]
    })
    .goes_by_address(&[0x005a_e380])
    .run()
    .assert_same();
}

#[test]
fn fn_00454420_reads_an_interior_buffer_slot() {
    Diff::new(
        entry!(0x0045_4420, engine_typed::game_update::tes_cells::interior_at(u32, i32) -> u32),
    )
    .family_with_doubles(&CELL_REFS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
    .setup(|e, case| {
        let this = tes_object(e);
        let buffer = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x38, buffer);
        for i in 0..4u32 {
            e.mem.set_u32(buffer + 4 * i, 0x1000 + i);
        }
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00454440_stores_its_global() {
    Diff::new(entry!(
        0x0045_4440,
        engine_typed::game_update::tes_cells::set_no_extra_scale(u8)
    ))
    .family_with_doubles(&CELL_REFS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        map_common(e);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00454ae0_reads_the_havok_debug_setting() {
    Diff::new(entry!(0x0045_4ae0, tes::fn_00454ae0() -> u8))
        .family_with_doubles(&CELL_REFS)
        .goes_by_address(&[0x0040_8d60])
        .inputs(&[])
        .setup(|e, _| {
            map_common(e);
            put_setting_u8(e, 0x0126_7b28, 1);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00454af0_reads_a_setting_byte() {
    Diff::new(entry!(0x0045_4af0, tes::fn_00454af0(u32) -> u8))
        .family_with_doubles(&CELL_REFS)
        .goes_by_address(&[0x0040_8d60])
        .inputs(&[])
        .setup(|e, _| {
            map_common(e);
            put_setting_u8(e, 0x0126_7b28, 0);
            vec![0x0126_7b28]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00454b10_tests_the_cell_flag() {
    Diff::new(entry!(0x0045_4b10, engine_typed::game_update::tes_cells::shows_sky(u32) -> bool))
        .family_with_doubles(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let cell = e.mem.alloc(0x40);
            e.mem.set_u8(cell + 0x24, case.word(0) as u8);
            vec![cell]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00454b48_is_the_int3_padding() {
    Diff::new(entry!(0x0045_4b48, tes::fn_00454b48()))
        .family_with_doubles(&CELL_REFS)
        .inputs(&[])
        .expect_stops(|_| true)
        .run()
        .assert_same();
}

#[test]
fn fn_00454b50_reads_a_world_space_name() {
    Diff::new(
        entry!(0x0045_4b50, engine_typed::game_update::tes_cells::world_location_name(u32) -> u32),
    )
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0055_9450])
    .inputs(&[])
    .setup(|e, _| {
        let this = e.mem.alloc(0x100);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00454b70_tests_a_word() {
    Diff::new(
        entry!(0x0045_4b70, engine_typed::game_update::tes_cells::has_terrain_root(u32) -> bool),
    )
    .family_with_doubles(&CELL_REFS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let this = e.mem.alloc(8);
        e.mem.set_u32(this + 4, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The interior and exterior cell buffers.
// ---------------------------------------------------------------------------

/// A `TES` whose interior and exterior buffers have `interior` and `exterior` slots, the two
/// settings reading those counts, and the data handler a pointer.
fn buffered_tes(e: &mut Engine, interior: u32, exterior: u32) -> u32 {
    map_common(e);
    put_setting(e, 0x011c_3e38, interior);
    put_setting(e, 0x011c_3c90, exterior);
    e.set_global(0x011c_3f2c, 0x7000_0000u32);
    let this = tes_object(e);
    let interior_buffer = e.mem.alloc(4 * interior.max(1));
    let exterior_buffer = e.mem.alloc(4 * exterior.max(1));
    e.mem.set_u32(this + 0x38, interior_buffer);
    e.mem.set_u32(this + 0x3c, exterior_buffer);
    this
}

fn map_cell(e: &mut Engine, cell: u32) {
    if cell != 0 {
        e.map(cell, 0x1000);
    }
}

/// [`map_cell`], an exterior cell that is not persistent, with the land `00546fb0` answers from
/// +0x4c.
fn map_cell_with_land(e: &mut Engine, cell: u32) {
    const CELL_LAND: u32 = 0x4c;
    map_cell(e, cell);
    if cell != 0 {
        let land = terrain_fixture::land(e, 12.5, 0x55, 0, -1);
        e.mem.set_u32(cell + CELL_LAND, land);
    }
}

fn fill_slots(e: &mut Engine, slots: u32, values: &[u32]) {
    for (i, value) in values.iter().enumerate() {
        e.mem.set_u32(slots + 4 * i as u32, *value);
    }
}

#[test]
fn fn_00454bd0_finds_a_cell_in_the_interior_buffer() {
    Diff::new(entry!(0x0045_4bd0, engine_typed::game_update::tes_buffers::contains_interior(u32, u32) -> bool))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0043_d4d0])
    .inputs(&[Input::Of(&[0, 0x1000, 0x2000, 0x9999])])
    .setup(|e, case| {
        let this = buffered_tes(e, 4, 4);
        let buffer = e.mem.u32(this + 0x38);
        fill_slots(e, buffer, &[0x1000, 0x2000, 0, 0x3000]);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00454c20_moves_or_inserts_in_the_interior_buffer() {
    Diff::new(entry!(
        0x0045_4c20,
        engine_typed::game_update::tes_buffers::add_interior(u32, u32)
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0045_4bd0])
    .goes_by_address(&[0x0043_d4d0])
    .inputs(&[Input::Of(&[0x1000, 0x2000, 0x4000])])
    .setup(|e, case| {
        let this = buffered_tes(e, 4, 4);
        let buffer = e.mem.u32(this + 0x38);
        fill_slots(e, buffer, &[0x1000, 0x2000, 0x3000, 0]);
        e.register(0x0046_2290, nothing);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00454d50_unloads_unpinned_interior_cells() {
    Diff::new(entry!(0x0045_4d50, engine_typed::game_update::tes_buffers::unload_interiors(u32, u8) -> i32))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x005f_36f0, 0x0046_2290])
    .goes_by_address(&[0x0055_7090])
    .goes_by_address(&[0x0043_d4d0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = buffered_tes(e, 4, 4);
        e.mem.set_u32(this + 0x34, 0x2000);
        let buffer = e.mem.u32(this + 0x38);
        fill_slots(e, buffer, &[0x1000, 0x2000, 0x3000, 0]);
        e.register(0x0055_7090, |_, a| ret(u32::from(a[0] == 0x3000)));
        e.register(0x0046_2290, nothing);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00454e20_finds_a_cell_in_the_exterior_buffer() {
    Diff::new(entry!(0x0045_4e20, engine_typed::game_update::tes_buffers::contains_exterior(u32, u32) -> bool))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0043_d4d0])
    .inputs(&[Input::Of(&[0, 0x1000, 0x2000, 0x9999])])
    .setup(|e, case| {
        let this = buffered_tes(e, 4, 4);
        let buffer = e.mem.u32(this + 0x3c);
        fill_slots(e, buffer, &[0x1000, 0x2000, 0, 0x3000]);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00454e70_inserts_into_the_exterior_buffer() {
    Diff::new(entry!(
        0x0045_4e70,
        engine_typed::game_update::tes_buffers::add_exterior(u32, u32)
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0043_d4d0, 0x0045_0ff0, 0x0045_4fc0])
    .inputs(&[Input::Of(&[0x1000, 0x3000, 0x4000])])
    .setup(|e, case| {
        let this = buffered_tes(e, 4, 9);
        put_setting(e, 0x011c_63cc, 3);
        e.mem.set_u32(this + 0x24, 0);
        e.mem.set_u32(this + 0x28, 0);
        e.mem.set_u32(this + 0x2c, 0);
        e.mem.set_u32(this + 0x30, 0);
        let buffer = e.mem.u32(this + 0x3c);
        fill_slots(e, buffer, &[0x1000, 0x2000, 0, 0, 0, 0, 0, 0, 0]);
        for cell in [0x1000u32, 0x2000, 0x3000, 0x4000] {
            map_cell(e, cell);
            let state = if cell == 0x2000 { 6 } else { 4 };
            e.mem.set_u8(cell + 0x26, state);
        }
        e.register(0x0046_2290, nothing);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_sort_exterior_buffer_moves_near_cells_first() {
    Diff::new(entry!(
        0x0045_4fc0,
        engine_typed::game_update::tes_buffers::sort_exteriors(u32)
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0043_d4d0, 0x0054_4c30, 0x0054_4c60, 0x00ec_7230])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = buffered_tes(e, 4, 9);
        put_setting(e, 0x011c_63cc, 1);
        e.mem.set_u32(this + 0x24, 0);
        e.mem.set_u32(this + 0x28, 0);
        e.mem
            .set_u32(this + 0x2c, if case.word(0) != 0 { 0 } else { 1 });
        e.mem.set_u32(this + 0x30, 0);
        let buffer = e.mem.u32(this + 0x3c);
        fill_slots(e, buffer, &[0, 0x1000, 0x2000, 0x3000, 0x4000, 0, 0, 0, 0]);
        for (cell, x) in [(0x1000u32, 0i32), (0x2000, 1), (0x3000, 2), (0x4000, 3)] {
            map_cell(e, cell);
            e.mem.set_u32(cell + 0x28, x as u32);
        }
        // The x getter reads the cell's own word, the y getter a constant.
        e.register(0x0054_4c30, |e, a| ret(e.mem.u32(a[0] + 0x28)));
        e.register(0x0054_4c60, |_, _| ret(0));
        e.register(0x00ec_7230, nothing);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00455130_moves_a_cell_to_the_end_of_its_run() {
    Diff::new(entry!(
        0x0045_5130,
        engine_typed::game_update::tes_buffers::move_after_loaded(u32, u32)
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0045_0ff0])
    .goes_by_address(&[0x0043_d4d0])
    .inputs(&[Input::Of(&[0, 0x1000, 0x2000, 0x4000])])
    .setup(|e, case| {
        let this = buffered_tes(e, 4, 5);
        let buffer = e.mem.u32(this + 0x3c);
        fill_slots(e, buffer, &[0x1000, 0x2000, 0x3000, 0, 0]);
        for cell in [0x1000u32, 0x2000, 0x3000] {
            map_cell(e, cell);
            e.mem.set_u8(cell + 0x26, 4);
        }
        e.register(0x0045_0ff0, |_, a| ret(u32::from(a[0] == 0x2000)));
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00455200_unloads_the_exterior_buffer() {
    Diff::new(entry!(0x0045_5200, engine_typed::game_update::tes_buffers::unload_exteriors(u32, u8, u32) -> i32))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x004f_d3e0, 0x0046_2290])
    .goes_by_address(&[0x0055_7090])
    .goes_by_address(&[0x0043_d4d0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = buffered_tes(e, 4, 4);
        let buffer = e.mem.u32(this + 0x3c);
        fill_slots(e, buffer, &[0x1000, 0x2000, 0, 0x3000]);
        for cell in [0x1000u32, 0x2000, 0x3000] {
            map_cell(e, cell);
            e.mem
                .set_u8(cell + 0x26, if cell == 0x1000 { 6 } else { 4 });
        }
        e.register(0x0055_7090, |_, a| ret(u32::from(a[0] == 0x3000)));
        e.register(0x0046_2290, nothing);
        vec![this, case.word(0), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00455330_removes_a_cell_from_the_interior_buffer() {
    Diff::new(entry!(
        0x0045_5330,
        engine_typed::game_update::tes_buffers::remove_interior(u32, u32)
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0043_d4d0, 0x0045_2e50, 0x0046_2290])
    .inputs(&[Input::Of(&[0, 0x1000, 0x2000])])
    .setup(|e, case| {
        let this = buffered_tes(e, 4, 4);
        let buffer = e.mem.u32(this + 0x38);
        fill_slots(e, buffer, &[0x1000, 0x2000, 0x3000, 0x4000]);
        e.register(0x0046_2290, nothing);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_add_to_buffer_chooses_the_buffer() {
    Diff::new(entry!(
        0x0045_4b90,
        engine_typed::game_update::tes_buffers::add_to_buffer(u32, u32)
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0042_5fd0, 0x0045_4c20, 0x0045_4e70])
    .goes_by_address(&[0x0043_d4d0])
    .inputs(&[Input::Of(&[0, 0x1000, 0x2000])])
    .setup(|e, case| {
        let this = buffered_tes(e, 4, 9);
        put_setting(e, 0x011c_63cc, 1);
        let interior_buffer = e.mem.u32(this + 0x38);
        let exterior_buffer = e.mem.u32(this + 0x3c);
        fill_slots(e, interior_buffer, &[0, 0, 0, 0]);
        fill_slots(e, exterior_buffer, &[0; 9]);
        let cell = case.word(0);
        if cell != 0 {
            map_cell(e, cell);
            e.mem.set_u8(cell + 0x24, u8::from(cell == 0x1000));
            e.mem.set_u8(cell + 0x26, 4);
        }
        e.register(0x0046_2290, nothing);
        vec![this, cell]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00455400_chooses_the_sky_mode() {
    Diff::new(entry!(
        0x0045_5400,
        engine_typed::game_update::tes_cells::set_sky_mode(u32, u32)
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0063_a3f0, 0x008d_8520])
    .goes_by_address(&[0x0042_5fd0, 0x0045_4b10, 0x0047_6c90])
    .inputs(&[Input::Of(&[0, 0x1000, 0x2000])])
    .setup(|e, case| {
        let this = tes_object(e);
        let sky = e.mem.alloc(0x100);
        e.mem.set_u32(this + 0x68, sky);
        e.mem.set_u32(sky + 0xf8, 1);
        let cell = case.word(0);
        if cell != 0 {
            map_cell(e, cell);
            e.mem.set_u8(cell + 0x24, 0x81);
        }
        e.register(0x008d_8520, |_, a| ret(a[0]));
        e.register(0x0047_6c90, |_, a| ret(a[0]));
        e.register(0x0063_a3f0, nothing);
        vec![this, cell]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00455600_answers_the_list_head() {
    Diff::new(entry!(0x0045_5600, engine_typed::game_update::scripts::quest_list(u32) -> u32))
        .family_with_doubles(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x140);
            vec![this.wrapping_add(case.word(0) & 0xf)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00455620_tests_a_quest_flag() {
    Diff::new(entry!(0x0045_5620, engine_typed::game_update::scripts::quest_running(u32) -> bool))
        .family_with_doubles(&CELL_REFS)
        .goes_by_address(&[0x005a_8080])
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x80);
            e.map(CONTROL, 0x1000);
            e.mem.set_u8(CONTROL + 0x100, case.word(0) as u8);
            e.register(0x005a_8080, flags_at_control);
            vec![this]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// The grid: the world every grid function runs in.
// ---------------------------------------------------------------------------

/// Registers a do-nothing double at each address.
fn silence(e: &mut Engine, addrs: &[u32]) {
    for &addr in addrs {
        e.register(addr, nothing);
    }
}

/// The TES singleton's world: settings, a `TES` with a grid and buffers, the exterior loader, the
/// script context, the player and a world space. Returns the `TES`.
fn grid_world(e: &mut Engine) -> u32 {
    map_common(e);
    put_setting(e, 0x011c_63cc, 5);
    put_setting(e, 0x011c_3e38, 4);
    put_setting(e, 0x011c_3c90, 9);
    put_setting(e, 0x011c_3ea4, 1);
    put_setting(e, 0x011c_9670, 1);
    put_setting(e, 0x011c_3d40, 0);
    put_setting_f32(e, 0x011c_5724, 1.0);
    put_setting_f32(e, 0x011c_3e7c, 1.0);
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f64(0x0101_7a10, 4096.0);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f32(0x0101_7a3c, 4096.0);
    e.mem.set_f32(0x0101_7a38, 3072.0);
    e.mem.set_f32(0x011f_940c, 1.5);
    e.mem.set_f32(0x011f_9410, 2.5);
    e.mem.set_f32(0x011f_4980, 0.0);
    e.mem.set_f32(0x011f_4984, 0.0);
    let context = e.mem.alloc(0x300);
    e.set_global(0x011d_df38, context);
    e.set_global(0x011d_ea10, 0);
    let this = tes_object(e);
    e.mem.set_u32(this + 0x24, 0);
    e.mem.set_u32(this + 0x28, 0);
    e.mem.set_u32(this + 0x2c, 0);
    e.mem.set_u32(this + 0x30, 0);
    e.mem.set_u32(this + 0x48, 0x7fff_ffff);
    e.mem.set_u32(this + 0x4c, 0x7fff_ffff);
    e.mem.set_u32(this + 0x88, 0x7200_0000);
    let grid = e.mem.u32(this + 0x08);
    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(grid, vtable);
    e.mem.set_u32(vtable + 0x10, 0x00ff_4100);
    e.register(0x00ff_4100, nothing);
    let loader = e.mem.alloc(0x40);
    e.set_global(0x011c_9618, loader);
    e.set_global(0x011c_3f2c, 0x7000_0000);
    e.set_global(0x011d_ea10, this);
    let player = e.mem.alloc(0x40);
    e.set_global(0x011d_ea3c, player);
    let player_vtable = e.mem.alloc(0x210);
    e.mem.set_u32(player, player_vtable);
    e.mem.set_u32(player_vtable + 0x1f4, 0x00ff_4200);
    e.register(0x00ff_4200, |_, _| ret(0x7300_0000));
    e.set_global(0x011f_11a0, 0x7600_0000);
    e.map(0x7500_0000, 0x1000);
    loaded_scene::install(e, 0x7500_0000);
    e.map(0x7700_0000, 0x1000);
    e.mem.set_u32(0x011c_a0d8, 0x7700_0000);
    e.mem.set_u32(0x7700_0000, 0x7800_0000);
    e.map(0x7200_0000, 0x1000);
    terrain_fixture::world_lookup(e, 0);
    this
}

/// The doubles a grid function's work is handed to.
fn install_grid_doubles(e: &mut Engine) {
    silence(e, GRID_DOUBLES);
    e.register_double(0x0062_f460, nothing);
}

const GRID_DOUBLES: &[u32] = &[
    0x0047_0470,
    0x0045_c840,
    0x0045_c780,
    0x0062_8da0,
    0x0062_71b0,
    0x0040_6d90,
    0x0070_5e80,
    0x0052_85a0,
    0x0052_8110,
    0x0052_81f0,
    0x0052_82d0,
    0x0046_0140,
    0x0040_fbf0,
    0x0040_fba0,
    0x00ec_17c0,
    0x0070_2680,
    0x0086_ff70,
    0x0052_6270,
    0x0058_eeb0,
    0x00b5_ddf0,
    0x00b5_fd60,
    0x00b5_d180,
    0x00b4_f5c0,
    0x00b4_f9a0,
    0x00b6_5570,
    0x00b6_31d0,
    0x00b6_2a20,
    0x0045_3940,
    0x0095_0bb0,
    0x00b5_cbd0,
    0x008d_7dc0,
    0x00c3_dfa0,
    0x0045_cda0,
    0x0070_0960,
    0x0097_5f90,
    0x0097_2d30,
    0x0097_2bb0,
    0x0046_0360,
    0x00a5_a040,
    0x00a5_9c60,
    0x004b_aec0,
    0x0070_38b0,
    0x006c_0720,
    0x006c_39c0,
    0x0066_4cd0,
    0x00a6_1cd0,
    0x0047_6c90,
    0x00c6_6300,
    0x00c6_6310,
    0x00c6_b540,
    0x00c6_8f00,
    0x0068_a830,
    0x006f_ca90,
    0x0058_6170,
    0x004f_d3e0,
    0x0045_bb80,
    0x005f_36f0,
    0x0042_ce10,
    0x004b_a490,
    0x0047_c850,
    0x0086_1ea0,
    0x0087_27b0,
    0x0085_8af0,
    0x0085_f850,
    0x0084_92b0,
    0x005a_e3d0,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0042_5fd0,
    0x0055_7090,
    0x006f_ce00,
];

/// A pointer to two floats (a position).
fn position(e: &mut Engine, x: f32, y: f32) -> u32 {
    let pos = e.mem.alloc(8);
    e.mem.set_f32(pos, x);
    e.mem.set_f32(pos + 4, y);
    pos
}

#[test]
fn fn_00452580_follows_the_position_across_the_grid() {
    Diff::new(entry!(
        0x0045_2580,
        tes::tes_update_current_grid_cell(Ptr<tes::TES>, Ptr, u8) -> bool
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(loaded_scene::CALLS)
    .goes_by_address(&[0x0055_9450, 0x00a5_fd70])
    .goes_by_address(&[0x008d_8520])
    .goes_by_address(&[
        0x0040_6d90,
        0x0040_8d60,
        0x0042_ce10,
        0x0043_d4d0,
        0x0045_bb80,
        0x0045_c840,
        0x0047_0470,
        0x005f_36f0,
        0x0062_71b0,
    ])
    .goes_by_address(&[0x00ec_7d40])
    .goes_by_address(&[0x004f_d3e0, 0x0062_f460])
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        let this = grid_world(e);
        install_grid_doubles(e);
        e.map(0x7000_0000, 0x1000);
        e.map(0x7400_0000, 0x1000);
        e.register(0x004f_d3e0, |_, _| ret(0));
        e.register(0x0046_0140, |_, _| ret(0x7400_0000));
        e.register(0x004ba490, |_, _| ret(0x7500_0000));
        e.register(0x005a_c740, |_, _| ret(0));
        let (pos, flag) = match case.word(0) {
            0 => (position(e, 2048.0, 2048.0), 0),
            1 => {
                e.mem.set_u32(this + 0x24, 0x7fff_ffff);
                e.mem.set_u32(this + 0x28, 0x7fff_ffff);
                (position(e, 2048.0, 2048.0), 0)
            }
            _ => (position(e, 7000.0, 7000.0), 1),
        };
        vec![this, pos, flag]
    })
    .goes_by_address(&[0x00a7_4410, 0x00a7_4480])
    .run()
    .assert_same();
}

#[test]
fn fn_00452ed0_tests_all_cells_loaded() {
    Diff::new(entry!(0x0045_2ed0, engine_typed::game_update::tes_buffers::all_cells_in_grid_loaded(u32) -> bool))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0085_3130])
    .goes_by_address(&[0x0043_d4d0, 0x0045_4e20, 0x004b_a490, 0x004f_d3e0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let this = grid_world(e);
        silence(
            e,
            &[
                0x004f_d3e0,
                0x004b_a490,
                0x0042_5fd0,
            ],
        );
        e.register(0x004f_d3e0, |_, _| ret(0x7200_0000));
        e.map(CONTROL, 0x1000);
        e.register(0x004b_a490, answer_slot);
        match case.word(0) {
            0 => e.mem.set_u32(SLOT, 0),
            1 => {
                let cell = e.mem.alloc(0x40);
                e.mem.set_u8(cell + 0x26, 6);
                e.mem.set_u32(SLOT, cell);
                let buffer = e.mem.u32(this + 0x3c);
                e.mem.set_u32(buffer, cell);
            }
            _ => {
                let cell = e.mem.alloc(0x40);
                e.mem.set_u8(cell + 0x26, 4);
                e.mem.set_u32(SLOT, cell);
            }
        }
        vec![this]
    })
    .goes_by_address(&[0x00a7_4410, 0x00a7_4480]).run()
    .assert_same();
}

#[test]
fn fn_00452ff0_loads_the_grid_array() {
    Diff::new(entry!(0x0045_2ff0, tes::tes_grid_array_load(Ptr<tes::TES>)))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&CELL_REFS)
        .goes_by_address(loaded_scene::CALLS)
        .goes_by_address(&[0x0045_1570, 0x0055_9450])
        .translation_calls_plainly(&[0x0045_34f0])
        .goes_by_address(&[
            0x0040_4eb0,
            0x0040_4ee0,
            0x0042_ce10,
            0x0043_d4d0,
            0x0045_34f0,
            0x0045_3500,
            0x0070_5e80,
            0x0087_27b0,
        ])
        .goes_by_address(&[0x00c6_6300])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let this = grid_world(e);
            put_setting(e, 0x011c_63cc, 0);
            install_grid_doubles(e);
            e.mem.set_u32(0x011c_3f2c, 0x7000_0000);
            let handler = e.mem.alloc(0x20);
            e.set_global(0x011c_3f2c, handler);
            e.map(0x7500_0000, 0x1000);
            e.register(0x004f_d3e0, |_, _| ret(0));
            e.register(0x0046_1c20, |_, _| ret(0));
            e.register(0x004ba490, |_, _| ret(0x7500_0000));
            e.map(CONTROL, 0x1000);
            e.set_global(CONTROL, case.word(0));
            e.register(0x0070_5e80, answer_control);
            vec![this]
        })
        .goes_by_address(&[0x00c6_b540])
        .goes_by_address(&[0x00a7_4410, 0x00a7_4480])
        .run()
        .assert_same();
}

// A zero-sized grid skips the buffer lookup. Exercise the caller with both
// families registered so the debug dispatch check sees the actual owner.
#[test]
fn the_grid_loader_checks_the_game_update_cell_buffer() {
    let mut e = Engine::new_untyped_for_test();
    e.typed_apply_for_test(&engine_core::typed::all_families(), "cell_refs,game_update");
    let this = grid_world(&mut e);
    put_setting(&mut e, 0x011c_63cc, 1);
    install_grid_doubles(&mut e);
    e.register(0x0045_1a50, nothing);
    let handler = e.mem.alloc(0x20);
    e.set_global(0x011c_3f2c, handler);
    e.mem.set_u32(handler, 0);
    e.register(0x0046_1c20, |e, a| {
        e.mem.set_u32(a[0], e.mem.u32(a[0]) + 1);
        ret(0)
    });
    e.register(0x004b_a490, |_, _| ret(0x7500_0000));
    tes::tes_grid_array_load(&mut e, Ptr::new(this));
    assert_eq!(e.mem.u32(handler), 1);
}

#[test]
fn fn_00453550_updates_the_world() {
    Diff::new(entry!(0x0045_3550, tes::fn_00453550(Ptr<tes::TES>, f32)))
        .family_with_doubles(&CELL_REFS)
        .goes_by_address(loaded_scene::CALLS)
        .goes_by_address(&[
            0x0040_3e20,
            0x0043_d410,
            0x0043_d4d0,
            0x0045_3720,
            0x0045_3850,
            0x0045_3860,
            0x004b_a9a0,
            0x005f_36f0,
            0x0063_ac70,
            0x0070_50d0,
            0x0084_d030,
            0x0096_11e0,
            0x0097_5080,
        ])
        .goes_by_address(&[0x0062_3640])
        .inputs(&[Input::F32, Input::Flag])
        .setup(|e, case| {
            let this = grid_world(e);
            silence(
                e,
                &[
                    0x0045_3720,
                    0x0045_3850,
                    0x00c7_4550,
                    0x0045_3860,
                    0x0055_1890,
                    0x004b_a9a0,
                    0x0045_37b0,
                    0x0087_aa90,
                    0x0062_3640,
                    0x0084_d030,
                    0x0063_ac70,
                    0x0097_5080,
                    0x0043_d410,
                ],
            );
            let interior = case.word(1) * e.mem.alloc(0x100);
            e.register_double(0x005f_36f0, move |_, _| ret(interior));
            let manager = e.mem.alloc(0x1c);
            let vt = e.mem.alloc(0xa8);
            e.mem.set_u32(manager, vt);
            e.mem.set_u32(vt + 0xa4, 0x00ff_4120);
            e.register(0x00ff_4120, nothing);
            e.register_double(0x0096_11e0, move |_, _| ret(manager));
            e.mem.set_f64(0x0101_7a40, 100.0);
            e.register(0x004a_0c90, |e, a| {
                e.mem.set_f32(a[0] + 0x10, 1.0);
                Ret::default()
            });
            let sky = e.mem.alloc(0x100);
            e.mem.set_f32(sky + 0xcc, 0.25);
            e.mem.set_f32(sky + 0xd0, 0.0);
            e.mem.set_u32(this + 0x68, sky);
            e.map(CONTROL, 0x1000);
            e.set_global(CONTROL, u32::from(case.f32(0) != 0.0));
            e.register(0x0070_50d0, answer_control);
            vec![this, case.f32(0).to_bits()]
        })
        .family(&engine_typed::particles::PARTICLES)
        .family(&engine_typed::scene::SCENE)
        .goes_by_address(&[0x00c7_4550, 0x0055_1890])
        .goes_by_address(&[0x00a7_4410, 0x00a7_4480])
        .goes_by_address(&[0x0041_6870])
        .run()
        .assert_same();
}

#[test]
fn tes_update_cell_main_thread_updates_the_sky_and_temp_nodes() {
    Diff::new(entry!(
        0x0045_37c0,
        tes::tes_update_cell_main_thread(Ptr<tes::TES>)
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[
        0x0040_3e20,
        0x0043_d410,
        0x0045_3850,
        0x0063_ac70,
        0x0070_50d0,
        0x0084_d030,
        0x0096_11e0,
        0x00a5_9c60,
    ])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = grid_world(e);
        silence(
            e,
            &[
                0x0070_50d0,
                0x0084_d030,
                0x0045_3850,
                0x0063_ac70,
                0x0096_11e0,
                0x00a5_9c60,
                0x0043_d410,
            ],
        );
        e.mem.set_u32(0x011f_6394, 0x7900_0000);
        e.mem.set_f32(0x011c_3c08, 0.25);
        let sky = e.mem.alloc(0x100);
        e.mem.set_u32(this + 0x68, sky);
        e.map(CONTROL, 0x1000);
        e.set_global(CONTROL, case.word(0));
        e.register(0x0070_50d0, answer_control);
        vec![this]
    })
    .goes_by_address(&[0x00a7_4410, 0x00a7_4480])
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The cell switches and the debug run.
// ---------------------------------------------------------------------------

fn interior_word(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0].wrapping_add(0x34)))
}

/// The exe's rounded float-to-int, as a stand-in: nearest, ties to even.
fn rounded_answer(_: &mut Engine, a: &[u32]) -> Ret {
    let value = f32::from_bits(a[0]) as f64;
    ret(value.round() as i32 as u32)
}

fn land_height_answer(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_f32(a[2], 12.5);
    ret(1)
}

#[test]
fn tes_get_current_cell_finds_the_centre_cell() {
    Diff::new(entry!(
        0x0045_7070,
        tes::tes_get_current_cell(Ptr<tes::TES>) -> u32
    ))
    .family_with_doubles(&CELL_REFS)
    .translation_calls_plainly(&[0x0045_34f0])
    .goes_by_address(&[0x005f_36f0])
    .goes_by_address(&[0x0043_d4d0, 0x004f_d3e0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let this = grid_world(e);
        grid_lookup(e, 0);
        e.register(0x005f_36f0, interior_word);
        match case.word(0) {
            0 => {}
            1 => e.mem.set_u32(this + 0x24, 0x7fff_ffff),
            _ => e.mem.set_u32(this + 0x34, 0x5500_0000),
        }
        vec![this]
    })
    .goes_by_address(&[0x00a7_4410, 0x00a7_4480])
    .run()
    .assert_same();
}

#[test]
fn fn_004570d0_asks_the_loaded_cells() {
    Diff::new(entry!(
        0x0045_70d0,
        tes::fn_004570d0(Ptr<tes::TES>, Ptr, u32, u32, f32) -> u8
    ))
    .family_with_doubles(&CELL_REFS)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(&[0x0043_d4d0, 0x004b_a490, 0x005f_36f0])
    .inputs(&[Input::Of(&[0, CONTROL])])
    .setup(|e, case| {
        let this = grid_world(e);
        e.map(CONTROL, 0x1000);
        e.mem.set_u32(CONTROL, 1);
        e.register(0x005f_36f0, interior_word);
        e.register(0x004b_a490, answer_slot);
        let cell = e.mem.alloc(0x40);
        e.mem.set_u32(SLOT, cell);
        const GET_3D: u32 = 0x1d0;
        const NODE: u32 = SLOT + 8;
        let table = e.mem.alloc(GET_3D + 4);
        e.mem.set_u32(cell, table);
        e.mem.set_u32(table + GET_3D, NODE);
        e.register(NODE, answer_control);
        e.register(0x004b_2800, nothing);
        vec![this, case.word(0), 1, 2, 0.5f32.to_bits()]
    })
    .goes_by_address(&[0x00a7_4410, 0x00a7_4480])
    .run()
    .assert_same();
}

#[test]
fn fn_004571c0_picks_and_asks_the_loaded_cells() {
    Diff::new(entry!(
        0x0045_71c0,
        tes::fn_004571c0(Ptr<tes::TES>, Ptr, u32, u32, f32, u8) -> bool
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0043_d4d0, 0x004b_a490, 0x005f_36f0, 0x004b_2780])
    .goes_by_address(&[0x0070_5fc0, 0x0045_6fc0, 0x00e9_8e20])
    .inputs(&[Input::Of(&[0, CONTROL]), Input::Flag])
    .setup(|e, case| {
        let this = grid_world(e);
        e.map(CONTROL, 0x1000);
        e.mem.set_u32(CONTROL, 1);
        e.register(0x005f_36f0, interior_word);
        e.register(0x004b_a490, answer_slot);
        let cell = e.mem.alloc(0x40);
        e.mem.set_u32(SLOT, cell);
        e.register(0x0045_6fc0, |_, a| ret(a[1] + 1));
        e.register(0x004b_2780, answer_control);
        silence(e, &[0x0070_5fc0, 0x00e9_8e20]);
        vec![this, case.word(0), 1, 2, 0.5f32.to_bits(), case.word(1)]
    })
    .goes_by_address(&[0x00a7_4410, 0x00a7_4480])
    .run()
    .assert_same();
}

#[test]
fn fn_004572e0_reads_the_land_height() {
    Diff::new(entry!(
        0x0045_72e0,
        tes::fn_004572e0(Ptr<tes::TES>, Ptr, Ptr) -> bool
    ))
    .family_with_doubles(&CELL_REFS)
    .translation_calls_plainly(&[0x0045_11e0])
    .goes_by_address(&[0x0040_6d90, 0x00a6_9e00, 0x00a6_aa40])
    .goes_by_address(&[0x0043_d4d0, 0x004f_d3e0])
    .inputs(&[Input::Of(&[0, 0x2000])])
    .setup(|e, case| {
        let this = grid_world(e);
        e.register(0x0040_6d90, rounded_answer);
        grid_lookup(e, case.word(0));
        map_cell_with_land(e, case.word(0));
        e.register(0x0053_f1e0, land_height_answer);
        let pos = position(e, 1.5, -2.5);
        let out = e.mem.alloc(4);
        e.mem.set_f32(0x0101_7824, -1.0e30);
        vec![this, pos, out]
    })
    .goes_by_address(&[0x00a7_4410, 0x00a7_4480])
    .run()
    .assert_same();
}

#[test]
fn fn_004573f0_reads_a_land_point() {
    Diff::new(entry!(
        0x0045_73f0,
        tes::fn_004573f0(Ptr<tes::TES>, Ptr, Ptr, u32) -> bool
    ))
    .family_with_doubles(&CELL_REFS)
    .translation_calls_plainly(&[0x0045_11e0])
    .goes_by_address(&[0x0040_6d90, 0x00a6_9e00, 0x00a6_aa40])
    .goes_by_address(&[0x0043_d4d0, 0x004f_d3e0])
    .inputs(&[Input::Of(&[0, 0x2000])])
    .setup(|e, case| {
        let this = grid_world(e);
        e.register(0x0040_6d90, rounded_answer);
        grid_lookup(e, case.word(0));
        map_cell_with_land(e, case.word(0));
        let pos = position(e, 1.5, -2.5);
        let out = e.mem.alloc(12);
        vec![this, pos, out, 7]
    })
    .goes_by_address(&[0x00a7_4410, 0x00a7_4480])
    .run()
    .assert_same();
}

#[test]
fn fn_00457520_asks_the_land_with_one_output() {
    Diff::new(entry!(
        0x0045_7520,
        tes::fn_00457520(Ptr<tes::TES>, Ptr, u32) -> u8
    ))
    .family_with_doubles(&CELL_REFS)
    .translation_calls_plainly(&[0x0045_11e0])
    .goes_by_address(&[0x0040_6d90, 0x00a6_9e00, 0x00a6_aa40])
    .goes_by_address(&[0x0043_d4d0, 0x004f_d3e0])
    .inputs(&[Input::Of(&[0, 0x2000])])
    .setup(|e, case| {
        let this = grid_world(e);
        e.register(0x0040_6d90, rounded_answer);
        grid_lookup(e, case.word(0));
        map_cell_with_land(e, case.word(0));

        let pos = position(e, 1.5, -2.5);
        let out = e.mem.alloc(16);
        vec![this, pos, out]
    })
    .goes_by_address(&[0x00a7_4410, 0x00a7_4480])
    .run()
    .assert_same();
}

#[test]
fn fn_00457620_asks_the_land() {
    Diff::new(entry!(
        0x0045_7620,
        tes::fn_00457620(Ptr<tes::TES>, Ptr) -> u32
    ))
    .family_with_doubles(&CELL_REFS)
    .translation_calls_plainly(&[0x0045_11e0])
    .goes_by_address(&[0x0040_6d90, 0x00a6_9e00, 0x00a6_aa40])
    .goes_by_address(&[0x0043_d4d0, 0x004f_d3e0])
    .inputs(&[Input::Of(&[0, 0x2000])])
    .setup(|e, case| {
        let this = grid_world(e);
        e.register(0x0040_6d90, rounded_answer);
        grid_lookup(e, case.word(0));
        map_cell_with_land(e, case.word(0));

        let pos = position(e, 1.5, -2.5);
        vec![this, pos]
    })
    .goes_by_address(&[0x00a7_4410, 0x00a7_4480])
    .run()
    .assert_same();
}

#[test]
fn fn_00457720_caches_the_land_query() {
    Diff::new(entry!(
        0x0045_7720,
        tes::fn_00457720(Ptr<tes::TES>, Ptr) -> u32
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0040_6d90, 0x00a6_9e00, 0x00a6_aa40])
    .inputs(&[Input::Of(&[0, 0x2000])])
    .setup(|e, case| {
        let this = grid_world(e);
        e.register(0x0040_6d90, rounded_answer);
        grid_lookup(e, case.word(0));
        map_cell_with_land(e, case.word(0));

        e.mem.set_u32(0x0118_608c, 0);
        e.mem.set_u32(0x011c_3ef8, 0);
        let pos = position(e, 1.5, -2.5);
        vec![this, pos]
    })
    .goes_by_address(&[0x00a7_4410, 0x00a7_4480])
    .run()
    .assert_same();
}

#[test]
fn fn_00457880_reads_the_cached_query_byte() {
    Diff::new(entry!(
        0x0045_7880,
        tes::fn_00457880(Ptr<tes::TES>, Ptr) -> u32
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0040_6d90, 0x00a6_9e00, 0x00a6_aa40])
    .inputs(&[Input::Of(&[0, 0x2000])])
    .setup(|e, case| {
        let this = grid_world(e);
        e.register(0x0040_6d90, rounded_answer);
        grid_lookup(e, case.word(0));
        map_cell_with_land(e, case.word(0));

        e.register(0x0054_1570, |_, _| ret(9));
        let pos = position(e, 1.5, -2.5);
        vec![this, pos]
    })
    .goes_by_address(&[0x00a7_4410, 0x00a7_4480])
    .run()
    .assert_same();
}

#[test]
fn fn_004578c0_subtracts_two_points() {
    Diff::new(entry!(
        0x0045_78c0,
        tes::fn_004578c0(
            Ptr<engine_typed::culling::layout::NiPoint3>,
            Ptr<engine_typed::culling::layout::NiPoint3>,
        ) -> Ptr<engine_typed::culling::layout::NiPoint3>
    ))
    .family_with_doubles(&CELL_REFS)
    .inputs(&[Input::Of(FLOAT_WORDS), Input::Of(FLOAT_WORDS)])
    .setup(|e, case| {
        let a = e.mem.alloc(12);
        let b = e.mem.alloc(12);
        for i in 0..3u32 {
            e.mem.set_u32(a + 4 * i, case.word(0).wrapping_add(i));
            e.mem.set_u32(b + 4 * i, case.word(1).wrapping_sub(i));
        }
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn ni_point3_unitize_get_length_scales_a_vector() {
    const ROUNDING_BY_THREAD: [u16; 5] = [0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
    Diff::new(entry!(
        0x0045_7910,
        tes::ni_point3_unitize_get_length(Ptr<engine_typed::culling::layout::NiPoint3>) -> f32
    ))
    .family_with_doubles(&CELL_REFS)
    .family(&engine_typed::pathing::PATHING)
    .translation_calls_plainly(&[0x0040_19d0])
    .goes_by_address(&[0x00ec_6054])
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(FLOAT_WORDS)])
    .setup(|e, case| {
        map_common(e);
        e.mem.set_f64(0x0101_7cf8, 1.0e-6);
        e.register(0x00ec_6054, |_, a: &[u32]| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
            ..Ret::default()
        });
        let point = e.mem.alloc(12);
        e.mem.set_u32(point, case.word(0));
        e.mem.set_u32(point + 4, case.word(0) / 2);
        e.mem.set_u32(point + 8, case.word(0) / 3);
        vec![point]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_004567e0_reads_a_count() {
    Diff::new(
        entry!(0x0045_67e0, engine_typed::game_update::tes_cells::data_face_count(u32) -> u16),
    )
    .family_with_doubles(&CELL_REFS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let this = e.mem.alloc(0x50);
        e.mem.set_u16(this + 0x40, case.word(0) as u16);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_004567b0_reads_the_geometry_count() {
    Diff::new(
        entry!(0x0045_67b0, engine_typed::game_update::tes_cells::geometry_face_count(u32) -> u16),
    )
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0055_9450])
    .goes_by_address(&[0x0045_67e0])
    .inputs(&[])
    .setup(|e, _| {
        let this = e.mem.alloc(0xc0);
        let data = e.mem.alloc(0x50);
        e.map(0x5100_0000, 0x1000);
        e.mem.set_u32(this + 0xb8, data);
        e.mem.set_u32(data, 0x5100_0000);
        e.mem.set_u16(0x5100_0040, 0x1234);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_get_face_count_walks_the_children() {
    Diff::new(entry!(
        0x0045_6670,
        tes::tes_get_face_count(Ptr<tes::TES>, Ptr, u8) -> i32
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0055_9450])
    .goes_by_address(&[0x0043_b480, 0x0043_b4a0, 0x0045_cec0, 0x0063_3c90])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = tes_object(e);
        let node = e.mem.alloc(0x20);
        let a = e.mem.alloc(0x20);
        let b = e.mem.alloc(0x20);
        e.register(0x0043_b480, child_count_answer);
        e.register(0x0043_b4a0, child_at_answer);
        e.register(0x0063_3c90, nothing);
        e.register(0x0045_cec0, nothing);
        e.register(0x0045_6610, answer_control);
        e.map(CONTROL, 0x1000);
        e.mem.set_u32(CONTROL, node);
        e.mem.set_u32(CONTROL + 4, a);
        e.mem.set_u32(CONTROL + 8, b);
        // Both children answer a node vtable slot 0xc; b is a geometry (slot 0x1c) with faces.
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(a, vtable);
        e.mem.set_u32(b, vtable);
        e.mem.set_u32(vtable + 0xc, 0x00ff_4300);
        e.mem.set_u32(vtable + 0x1c, 0x00ff_4310);
        e.register(0x00ff_4300, |_, a| ret(a[0]));
        e.register(0x00ff_4310, |_, a| ret(a[0]));
        let data = e.mem.alloc(0x50);
        e.map(0x5200_0000, 0x1000);
        e.mem.set_u32(b + 0xb8, data);
        e.mem.set_u32(data, 0x5200_0000);
        e.mem.set_u16(0x5200_0040, 7);
        vec![this, node, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_remove_texture_image_removes_a_lone_texture() {
    Diff::new(entry!(
        0x0045_6800,
        tes::tes_remove_texture_image(Ptr<tes::TES>, Ptr, u32) -> bool
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0055_9450, 0x0072_6070])
    .goes_by_address(&[0x0045_cec0, 0x0063_3c90, 0x00a6_1b90, 0x00a6_1f30])
    .inputs(&[Input::Of(&[0, 1, 5])])
    .setup(|e, case| {
        let this = tes_object(e);
        let name = e.mem.alloc(0x10);
        e.register(0x0063_3c90, nothing);
        e.register(0x0045_cec0, nothing);
        e.register(0x00a6_1b90, |e, a| {
            let found = e.mem.u32(CONTROL);
            e.mem.set_u32(a[1], found);
            Ret::default()
        });
        e.register(0x00a6_1f30, nothing);
        e.map(CONTROL, 0x1000);
        let texture = e.mem.alloc(8);
        e.mem.set_u32(CONTROL, texture);
        e.mem.set_u32(texture + 4, case.word(0));
        vec![this, name, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_create_texture_image_makes_or_finds_a_texture() {
    Diff::new(entry!(
        0x0045_68c0,
        tes::tes_create_texture_image(Ptr<tes::TES>, Ptr, Ptr, u8, u8)
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0055_9450, 0x00a5_fd70])
    .goes_by_address(&[
        0x0045_6a20,
        0x0045_cec0,
        0x0063_3c90,
        0x0066_b0d0,
        0x00a6_1b90,
    ])
    .goes_by_address(&[0x0040_19a0])
    .inputs(&[Input::Of(&[0, 1]), Input::Flag])
    .setup(|e, case| {
        const INTERN: u32 = 0x00a5_b690;
        e.register(INTERN, |_, a| ret(a[0]));

        map_common(e);
        let this = tes_object(e);
        e.map(CONTROL, 0x1000);
        const HEADER: u32 = 8;
        const NAME_BYTES: u32 = 0x10;
        locks::install(e);
        let reference_count = e.mem.alloc(HEADER + NAME_BYTES);
        e.mem.set_u32(reference_count, 1);
        let name = reference_count + HEADER;
        let out = e.mem.alloc(8);
        e.mem.set_u32(CONTROL, case.word(0));
        e.register(0x0066_b0d0, |e, a| {
            e.mem.set_u32(a[0], e.mem.u32(CONTROL));
            Ret::default()
        });
        e.register(0x00a6_1b90, |e, a| {
            e.mem.set_u32(a[1], e.mem.u32(CONTROL));
            Ret::default()
        });
        e.register(0x0045_6a20, |_, _| ret(1));
        e.register(0x00a5_fd70, |_, _| ret(0x5300_0000));
        e.register(0x00a6_1c50, nothing);
        e.register(0x005b_5e40, nothing);
        e.mem.set_u32(0x011a_9598, 0);
        vec![this, name, out, case.word(1), 0]
    })
    .run()
    .assert_same();
}

const ANSWERS: u32 = CONTROL + 0x100;

fn child_count_answer(e: &mut Engine, a: &[u32]) -> Ret {
    ret(if a[0] == e.mem.u32(CONTROL) { 2 } else { 0 })
}

fn child_at_answer(e: &mut Engine, a: &[u32]) -> Ret {
    ret(if a[1] == 0 {
        e.mem.u32(CONTROL + 4)
    } else {
        e.mem.u32(CONTROL + 8)
    })
}

fn answer_answers(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(ANSWERS))
}

/// The world the real `00451900` reads: the grid slot holds `cell`, the world space is set and
/// the data handler's lookup answers 0.
fn grid_lookup(e: &mut Engine, cell: u32) {
    e.map(CONTROL, 0x1000);
    e.register(0x004b_a490, answer_slot);
    e.mem.set_u32(SLOT, cell);
    e.register(0x004f_d3e0, |_, _| ret(0x7200_0000));
    e.register(0x0046_1c20, |_, _| ret(0));
}

#[test]
fn fn_00453dc0_switches_the_loaded_cell() {
    Diff::new(entry!(
        0x0045_3dc0,
        tes::fn_00453dc0(Ptr<tes::TES>, Ptr, Ptr)
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0070_0960])
    .goes_by_address(loaded_scene::CALLS)
    .goes_by_address(&[0x0055_9450, 0x00a5_fd70, 0x00ec_17c0])
    .translation_calls_plainly(&[0x0045_0b80])
    .goes_by_address(&[0x008d_8520])
    .expect_stops(|case| case.word(0) == 1)
    .goes_by_address(&[
        0x0040_6d90,
        0x0040_8d60,
        0x0042_ce10,
        0x0043_d4d0,
        0x0045_0b80,
        0x0045_1530,
        0x0045_4380,
        0x0045_4420,
        0x0045_4440,
        0x0045_4bd0,
        0x0045_bb80,
        0x0045_c840,
        0x0047_0470,
        0x005f_36f0,
        0x0062_71b0,
        0x0070_2680,
        0x0087_1dc0,
        0x00b4_f5c0,
        0x00b5_d180,
        0x00b5_ddf0,
        0x00b5_fd60,
        0x00b6_2a20,
        0x00b6_31d0,
    ])
    .goes_by_address(&[0x008d_7dc0])
    .goes_by_address(&[0x00ec_7d40])
    .goes_by_address(&[0x0042_1c30, 0x0042_5fd0, 0x0046_10d0])
    .goes_by_address(&[0x0045_34f0, 0x0046_0140, 0x0047_c850])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let this = grid_world(e);
        const LAND_ROOT: u32 = 0x10;
        const NODE: u32 = 0x18;
        let root = e.mem.alloc(NODE + 4);
        e.mem.set_u32(this + LAND_ROOT, root);
        install_grid_doubles(e);
        e.map(0x7000_0000, 0x1000);
        e.map(CONTROL, 0x1000);
        e.register(0x004f_d3e0, |_, _| ret(0x7200_0000));
        e.register(0x004ba490, |_, _| ret(0x7500_0000));
        e.register(0x0045_1530, |_, _| ret(0));
        e.register(0x005f_36f0, answer_answers);
        let cell = e.mem.alloc(0x100);
        loaded_scene::install(e, cell);
        e.mem.set_u8(cell + 0x24, 1);
        e.mem
            .set_u32(CONTROL + 0x100, if case.word(0) == 0 { cell } else { 0 });
        let pos = position(e, 2048.0, 2048.0);
        vec![this, cell, pos]
    })
    .goes_by_address(&[0x00c6_a640])
    .goes_by_address(&[0x0058_eeb0])
    .goes_by_address(&[0x00a7_4410, 0x00a7_4480])
    .goes_by_address(&[
        0x0043_d410,
        0x004b_a490,
        0x005a_e380,
        0x0096_11e0,
        0x00a5_9c60,
        0x00c6_6310,
        0x00c6_8f00,
    ])
    .run()
    .assert_same();
}

#[test]
fn fn_00454450_leaves_the_interior() {
    Diff::new(entry!(0x0045_4450, tes::fn_00454450(Ptr<tes::TES>, Ptr)))
        .family_with_doubles(&CELL_REFS)
        .goes_by_address(&[0x0070_0960])
        .goes_by_address(&[0x0085_3130, 0x00a5_fd70, 0x00a6_9e00, 0x00a6_aa40])
        .goes_by_address(loaded_scene::CALLS)
        .goes_by_address(&[0x00b5_ddb0])
        // `IsCellLoaded`, which the translation's cell under the position calls plainly once the
        // grid has cells.
        .translation_calls_plainly(&[0x0045_11e0])
        // What the grid's cell reaches: `AddFurnitureToList`'s (`0054ca00`) lock and walk, and the
        // model loader's count test's word at +0xa0 (`004fd400`).
        .goes_by_address(&[
            0x004f_d400,
            0x0054_1ac0,
            0x0054_1ae0,
            0x0096_04f0,
            0x0068_15c0,
            0x0072_6070,
        ])
        .goes_by_address(&[
            0x008d_8520,
            0x0055_9450,
            0x0044_ddc0,
            0x0084_e3a0,
            0x0041_6870,
        ])
        .goes_by_address(&[
            0x0040_3e20,
            0x0040_6d90,
            0x0040_8d60,
            0x0042_ce10,
            0x0043_d4d0,
            0x0045_1530,
            0x0045_2490,
            0x0045_2e70,
            0x0045_4380,
            0x0045_4440,
            0x0045_4b50,
            0x0045_4b70,
            0x0045_5400,
            0x0045_bb80,
            0x0045_c780,
            0x0045_c840,
            0x0045_cda0,
            0x0047_0470,
            0x0047_c850,
            0x004b_a490,
            0x004f_d3e0,
            0x0058_6170,
            0x005f_36f0,
            0x0062_71b0,
            0x0067_33e0,
            0x006c_0720,
            0x006c_39c0,
            0x006f_ca90,
            0x006f_cdb0,
            0x0070_38b0,
            0x0070_ec90,
            0x0097_2bb0,
            0x0097_2d30,
            0x0097_5f90,
            0x00a5_a040,
        ])
        .goes_by_address(&[0x004b_a7d0])
        .goes_by_address(&[0x0052_d3b0])
        .goes_by_address(&[0x00c6_6300, 0x00ec_7d40])
        .inputs(&[Input::Flag])
        .goes_by_address(&[0x0063_ddb0])
        .setup(|e, _| {
            const SPACE: u32 = 0x7200_0000;
            const EXTENT: u32 = 0x100;
            e.map(SPACE, EXTENT);

            let this = grid_world(e);
            install_grid_doubles(e);
            e.map(0x7000_0000, 0x1000);
            e.register(0x004f_d3e0, |_, _| ret(0x7200_0000));
            e.register(0x004ba490, |_, _| ret(0x7500_0000));
            // The grid slot's cell, whose references the furniture list's walk (`0054ca00`, from
            // 00459870 with no test for a null cell) reads: none.
            let cell = e.mem.alloc(0x100);
            e.mem.set_u32(0x7500_0000, cell);
            e.register(0x005f_36f0, |_, _| ret(0));
            e.register(0x0045_1530, |_, _| ret(0));
            e.register(0x0070_ec90, |_, _| ret(0x5a00_0000));
            silence(
                e,
                &[
                    0x0067_33e0,
                    0x0058_eeb0,
                    0x00b5_8070,
                    0x006f_cdb0,
                    0x0045_c840,
                    0x0045_c780,
                    0x0045_cda0,
                    0x0057_d0a0,
                    0x0097_5f90,
                    0x0097_2d30,
                    0x0097_2bb0,
                    0x0044_edb0,
                    0x0063_ddb0,
                    0x0082_5c00,
                    0x00a5_a040,
                    0x0070_38b0,
                    0x0052_d3b0,
                    0x006c_0720,
                    0x006c_39c0,
                    0x0070_0960,
                ],
            );
            e.map(0x7400_0000, 0x1000);
            e.register(0x0058_6170, |_, _| ret(0x7400_0000));
            let shadow_node = e.mem.alloc(0x100);
            e.mem.set_u32(0x011f_91c8, shadow_node);
            let pos = position(e, 2048.0, 2048.0);
            vec![this, pos]
        })
        .goes_by_address(&[0x00c6_b540])
        .goes_by_address(&[0x00c6_a640])
        .goes_by_address(&[0x0045_0ff0, 0x0058_eeb0])
        .goes_by_address(&[0x00a7_4410, 0x00a7_4480])
        .goes_by_address(&[0x00b5_8070])
        .goes_by_address(&[0x0057_d0a0])
        .run()
        .assert_same();
}

#[test]
fn tes_test_all_cells_starts_and_stops_the_run() {
    Diff::new(entry!(
        0x0045_56d0,
        tes::tes_test_all_cells(Ptr<tes::TES>, i32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0040_19a0, 0x00a5_fd70, 0x00a6_9e00, 0x00a6_aa40])
    .inputs(&[Input::Of(&[0xffff_ffff, 0])])
    .setup(|e, case| {
        const WARNINGS: u32 = 0x0120_2d6c;
        const INCREMENT: u32 = 0x00fd_f1c0;
        const DECREMENT: u32 = 0x00fd_f1c4;
        e.map(WARNINGS, 4);
        for (address, change) in [(INCREMENT, 1), (DECREMENT, u32::MAX)] {
            e.register_double(address, move |e, a| {
                let n = e.mem.u32(a[0]).wrapping_add(change);
                e.mem.set_u32(a[0], n);
                ret(n)
            });
        }

        let this = grid_world(e);
        e.mem.set_u8(this + 0x51, 0);
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00a7_4410, 0x00a7_4480])
    .control_words(&[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f])
    .run()
    .assert_same();
}

fn interior_from_control(e: &mut Engine, a: &[u32]) -> Ret {
    ret(u32::from(a[0] != 0 && e.mem.u32(CONTROL) != 0))
}

#[test]
fn fn_00453490_tests_the_cell_in_the_buffer() {
    Diff::new(entry!(
        0x0045_3490,
        engine_typed::game_update::tes_buffers::contains(u32, u32) -> u8
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0042_5fd0, 0x0045_4bd0, 0x0045_4e20])
    .goes_by_address(&[0x0043_d4d0])
    .inputs(&[Input::Of(&[0, 0x1000]), Input::Flag])
    .setup(|e, case| {
        let this = buffered_tes(e, 4, 4);
        map_cell(e, 0x1000);
        e.map(CONTROL, 0x1000);
        e.set_global(CONTROL, case.word(1));
        let interior = e.mem.u32(this + 0x38);
        let exterior = e.mem.u32(this + 0x3c);
        e.mem.set_u32(interior, 0x1000);
        e.mem.set_u32(exterior, 0x1000);
        e.register(0x0042_5fd0, interior_from_control);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00453500_sets_or_clears_the_script_context_bit() {
    Diff::new(entry!(
        0x0045_3500,
        engine_typed::game_update::tes_cells::set_grid_loading(u32, u8)
    ))
    .family_with_doubles(&CELL_REFS)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = e.mem.alloc(0x250);
        e.mem.set_u32(this + 0x244, 0x31);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00453a80_takes_a_cell_to_unload() {
    Diff::new(entry!(0x0045_3a80, engine_typed::game_update::tes_buffers::unload_one(u32) -> bool))
        .family_with_doubles(&CELL_REFS)
        .goes_by_address(&[0x0084_e3a0, 0x0046_2290])
        .goes_by_address(&[0x0043_d4d0, 0x004f_d3e0, 0x005f_36f0])
        .goes_by_address(&[0x0055_7090])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let this = buffered_tes(e, 4, 5);
            put_setting(e, 0x011c_63cc, 5);
            e.mem
                .set_u32(this + 0x34, if case.word(0) != 0 { 0x3000 } else { 0 });
            let interior = e.mem.u32(this + 0x38);
            let exterior = e.mem.u32(this + 0x3c);
            fill_slots(e, interior, &[0x1000, 0x2000, 0, 0]);
            fill_slots(e, exterior, &[0x4000, 0x5000, 0, 0, 0]);
            for cell in [0x1000u32, 0x2000, 0x3000, 0x4000, 0x5000] {
                map_cell(e, cell);
                e.mem.set_u8(cell + 0x26, 4);
            }
            e.register(0x0055_7090, |_, a| ret(u32::from(a[0] == 0x5000)));
            e.register(0x0046_2290, nothing);
            e.register(0x004f_d3e0, |_, _| ret(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00455490_runs_the_script_pass_once() {
    Diff::new(entry!(
        0x0045_5490,
        engine_typed::game_update::scripts::run_scripts_pass(u32)
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0068_15c0, 0x0072_6070])
    .goes_by_address(&[
        0x0040_fba0,
        0x0040_fbf0,
        0x0045_5600,
        0x0054_c740,
        0x0056_5870,
        0x005a_c740,
        0x005f_36f0,
    ])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = grid_world(e);
        e.mem.set_u8(0x011c_3ed1, 0);
        e.map(CONTROL, 0x1000);
        e.set_global(CONTROL, case.word(0));
        e.register(0x005a_c740, answer_control);
        e.register(0x0040_fbf0, nothing);
        e.register(0x0040_fba0, nothing);
        e.register(0x0054_c740, nothing);
        e.register(0x0056_5870, nothing);
        let handler = e.mem.alloc(0x200);
        e.set_global(0x011c_3f2c, handler);
        let player = e.mem.alloc(0x40);
        e.set_global(0x011d_ea3c, player);
        if case.word(0) != 0 {
            e.mem.set_u32(this + 0x34, 0x5500_0000);
        }
        vec![this]
    })
    .goes_by_address(&[0x00a7_4410, 0x00a7_4480])
    .run()
    .assert_same();
}
