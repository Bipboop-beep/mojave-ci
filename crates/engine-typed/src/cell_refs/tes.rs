//! The grid and cell-buffer code of the `fallout shared/tes` unit (`004523e0` to `00457910`, the
//! batch
//! cell-024): the per-frame world update, the grid move and its cell loads, the interior and
//! exterior cell buffers, the two cell switches, the debug run over every cell, the texture-image
//! cache and the land queries.
//!
//! **Native.** Each function is the translation's order of work, with the small getters it calls
//! read in place and every call that does work kept at its address. This family runs on both
//! threads (`Threads::Both`), so a float result is rounded the way the exe's x87 store rounds it
//! (the translation's own steps are copied: `x87` helpers where it uses them, `native::to_float`
//! for a `double` stored as a `float`).

use super::FAMILY;
use crate::culling::layout::NiPoint3;
use crate::{dispatch, native};
use engine_core::abi::RetVal;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet;
use engine_core::x87::x87_step;
use engine_core::{args, typed_call, Engine};

engine_core::layout! {
    /// `TES` (Xbox PDB), as far as these functions read it (0xc4 bytes on both builds).
    pub struct TES: 0xc4 {
        0x08 pGridCellA: Ptr,
        0x0c pObjRoot: Ptr,
        0x10 pObjLandRoot: Ptr,
        0x24 iCurrentGridX: i32,
        0x28 iCurrentGridY: i32,
        0x2c iCurrentQueuedX: i32,
        0x30 iCurrentQueuedY: i32,
        0x34 pInteriorCell: Ptr,
        0x38 pInteriorBuffer: Ptr,
        0x3c pExteriorBuffer: Ptr,
        0x48 iSaveGridX: i32,
        0x4c iSaveGridY: i32,
        0x51 bRunningCellTests: bool,
        0x54 pfnTACCallbackFunc: Ptr,
        0x58 pTACCallbackData: Ptr,
        0x5c pTACRegionFilter: Ptr,
        0x68 pSky: Ptr,
        0x7d bUpdateGridString: bool,
        0x80 fCell_delta_x: f32,
        0x84 fCell_delta_y: f32,
        0x88 pWorldSpace: Ptr,
        0xb5 bAllowUnusedPurge: u8,
    }
}

// The INI settings and their value getters.
const SETTING_GRIDS_TO_LOAD: u32 = 0x011c_63cc;
const SETTING_BACKGROUND_CELL_LOADS: u32 = 0x011c_9670;
const SETTING_PREEMPTIVELY_UNLOAD_CELLS: u32 = 0x011c_3d40;
const SETTING_ANIMATION_MULT: u32 = 0x011c_5724;
const SETTING_HAVOK_DEBUG: u32 = 0x0126_7b28;
const SETTING_NUM_HW_THREADS: u32 = 0x011c_3ea4;
const SETTING_INTERIOR_CELL_BUFFER: u32 = 0x011c_3e38;
const SETTING_FADE_TO_BLACK_FADE_SECONDS: u32 = 0x011c_3e7c;

/// Reads an INI setting's value as an unsigned integer.
fn setting_uint(e: &mut Engine, setting: u32) -> u32 {
    let value = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    );
    e.mem.u32(value)
}

/// Reads an INI setting's value as a float.
fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    e.mem.f32(value)
}

/// Reads an INI setting's value as a byte.
pub(super) fn setting_byte(e: &mut Engine, setting: u32) -> u8 {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(setting))
    );
    e.mem.u8(value)
}

/// `uGridsToLoad`, one call per use as the code reads it.
fn grids_to_load(e: &mut Engine) -> u32 {
    setting_uint(e, SETTING_GRIDS_TO_LOAD)
}

/// The `ExteriorCellLoader` singleton.
fn exterior_cell_loader(e: &mut Engine) -> u32 {
    e.global(EXTERIOR_CELL_LOADER)
}

/// The `TESDataHandler` singleton.
fn data_handler(e: &mut Engine) -> u32 {
    e.global(DATA_HANDLER)
}

/// The `TES` singleton.
fn tes_singleton(e: &mut Engine) -> u32 {
    e.global(TES_SINGLETON)
}

// The globals and singletons these functions read.
const EXTERIOR_CELL_LOADER: u32 = 0x011c_9618;
const MAIN_OBJECT: u32 = 0x011d_ea0c;
const MOVIE_PLAYER: u32 = 0x0126_fac4;
const FRAME_TIME_OBJECT: u32 = 0x011f_6394;
const GRID_REBUILT_FLAG: u32 = 0x0118_9625;
const GRID_FLAG_MOVED: u32 = 0x011c_3c0c;
const GRID_FLAG_MOVED_COPY: u32 = 0x011f_94aa;
const GRID_FLAG_TERRAIN: u32 = 0x011f_94ab;
const GRID_WIND_VALUE: u32 = 0x011f_94ac;
const GRID_CENTRE: u32 = 0x011f_962c;
const GRID_PREVIOUS_CENTRE: u32 = 0x011f_9634;
const GRID_CENTRE_REFERENCE: u32 = 0x011f_4980;
const TIME_ACCUMULATOR: u32 = 0x011c_3c08;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOUBLE_HALF: u32 = 0x0101_1588;
const DOUBLE_CELL_SIZE: u32 = 0x0101_7a10;
const FLOAT_CELL_EXTENT: u32 = 0x0101_7a3c;
const FLOAT_CELL_EXTENT_SMALL_GRID: u32 = 0x0101_7a38;
const JIP_SMALL_GRID_TEST: u32 = 0x0045_2737;
const LOADING_AREA_QUEUED_CELLS: u32 = 0x0101_7a18;
const LOADING_AREA_UNLOADED_CELLS: u32 = 0x0101_79e8;
const SCRIPT_CONTEXT: u32 = 0x011d_df38;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const TES_SINGLETON: u32 = 0x011d_ea10;
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
const FADER_MANAGER: u32 = 0x011d_8804;
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const IO_MANAGER: u32 = 0x0120_2d98;
const CALENDAR: u32 = 0x011d_e7b8;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const SCOPE_GUARD_SIZE: u32 = 4;
const TES_CPP_PATH: u32 = 0x0101_7874;
const SCENE_POINT: u32 = 0x011a_9478;

// Callees of the grid code, by address.
const DATA_HANDLER_GET_CELL: u32 = 0x0046_1c20;

const PLAYER_SLOT_POSITION: u32 = 0x1f4;
const PLAYER_SLOT_FADE_OBJECT: u32 = 0x1d0;

/// The exterior Havok world (`00451010`): the first word of the `NiPointer<bhkWorldM>` at the global address.
fn havok_world(e: &mut Engine) -> u32 {
    typed_call!(
        FAMILY,
        0x0045_1010,
        super::methods::tes_read_global_exterior_world(e)
    )
}

/// `abs` (the CRT's), as `00452580` and `00454450` ask it.
fn grid_moved_far(e: &mut Engine, delta_x: i32, delta_y: i32) -> bool {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00ec_7d40,
        crate::dispatch::methods::object_get_2(e, crate::word_as(delta_x))
    ) > 1
        || typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_7d40,
            crate::dispatch::methods::object_get_2(e, crate::word_as(delta_y))
        ) > 1
}

/// `(grid + 0.5) * 4096.0` rounded to a `float`: the world coordinate of the centre of grid column
/// or row `grid`.
fn grid_cell_centre(e: &mut Engine, grid: i32) -> f32 {
    let half: f64 = e.global(DOUBLE_HALF);
    let size: f64 = e.global(DOUBLE_CELL_SIZE);
    ((x87_step(grid as f64) + half) * size).single()
}

/// Stores the world position of the centre of the current grid cell in [`GRID_CENTRE`] (what
/// `00452dc0` does, its two quiet stores).
fn store_grid_centre(e: &mut Engine, this: Ptr<TES>) {
    let grid_y = e.get(this, TES::iCurrentGridY);
    let centre_y = grid_cell_centre(e, grid_y);
    let grid_x = e.get(this, TES::iCurrentGridX);
    let centre_x = grid_cell_centre(e, grid_x);
    let words = e.with_stack(8, |e, out| {
        e.mem.set_f32(out.addr(), x87_quiet(centre_x));
        e.mem.set_f32(out.addr() + 4, x87_quiet(centre_y));
        [e.mem.u32(out.addr()), e.mem.u32(out.addr() + 4)]
    });
    e.set_global(GRID_CENTRE, words[0]);
    e.set_global(GRID_CENTRE + 4, words[1]);
}

/// `previous centre = centre` (two words).
fn copy_grid_centre_to_previous(e: &mut Engine) {
    let first: u32 = e.global(GRID_CENTRE);
    e.set_global(GRID_PREVIOUS_CENTRE, first);
    let second: u32 = e.global(GRID_CENTRE + 4);
    e.set_global(GRID_PREVIOUS_CENTRE + 4, second);
}

/// How many pending cells the "cell borders in steps" row brings up per grid update.
const GRID_STEPS_PER_FRAME: usize = 2;

use engine_core::grid_steps::{self, grid_steps_on, grid_steps_pending, GridStepsCell};

/// Brings up every pending cell now.
pub(crate) fn grid_steps_finish(e: &mut Engine) {
    grid_steps_bring_up(e, usize::MAX);
}

/// Brings up at most `limit` pending cells, oldest first, with the Havok world's `+0x18` count
/// raised around them and dropped with flag 1.
fn grid_steps_bring_up(e: &mut Engine, limit: usize) {
    if grid_steps_pending(e) == 0 {
        return;
    }
    let world = havok_world(e);
    if world != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_6300,
            crate::havok::lifecycle::bhk_world_increment_batch_add(e, crate::word_as(world))
        );
    }
    let mut done = 0;
    while done < limit {
        let Some(pending) = grid_steps::take_next(e) else {
            break;
        };
        if let Some(cell) = grid_steps_cell(e, pending) {
            grid_bring_up_cell(e, Ptr::new(pending.tes), cell, pending.flag);
        }
        done += 1;
    }
    let world = havok_world(e);
    if world != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_b540,
            crate::havok::entity_simulation::update_call(
                e,
                crate::word_as(world),
                crate::word_as(1u32)
            )
        );
    }
}

/// The cell a pending entry names when the loop would still bring it up now.
fn grid_steps_cell(e: &mut Engine, pending: GridStepsCell) -> Option<u32> {
    let this = Ptr::<TES>::new(pending.tes);
    if typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(this))
    ) != 0
    {
        return None;
    }
    if typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(this))
    ) != pending.world_space
    {
        return None;
    }
    let size = grids_to_load(e) as i32;
    let half = (grids_to_load(e) >> 1) as i32;
    let origin_x = e.get(this, TES::iCurrentGridX).wrapping_sub(half);
    let origin_y = e.get(this, TES::iCurrentGridY).wrapping_sub(half);
    let inside = |at: i32, origin: i32| (0..size).contains(&at.wrapping_sub(origin));
    if !inside(pending.x, origin_x) || !inside(pending.y, origin_y) {
        return None;
    }
    let data_handler = data_handler(e);
    if data_handler == 0 {
        return None;
    }
    let cell = e
        .call(
            DATA_HANDLER_GET_CELL,
            &args![
                data_handler,
                pending.x,
                pending.y,
                pending.world_space,
                0u32
            ],
        )
        .u32();
    (cell != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_0fd0,
            crate::cell_refs::fields::tes_read_u8_at_26(e, crate::word_as(cell))
        ) == 5)
        .then_some(cell)
}

/// `TES::GridArrayLoad`'s second loop for one cell in load state 5.
fn grid_bring_up_cell(e: &mut Engine, this: Ptr<TES>, cell: u32, flag: u8) {
    typed_call!(
        FAMILY,
        0x0054_bcf0,
        super::references_after_load(e, cell, flag)
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_4b90,
        crate::game_update::tes_buffers::add_to_buffer(e, this.addr(), cell)
    );
    let node = typed_call!(FAMILY, 0x0054_5cf0, super::cell_state::tes_object_cell_load_3d(e, crate::word_as(cell)); registers cell).u32();
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(node))
    );
    if typed_call!(
        dispatch::FAMILY,
        0x0045_3470,
        dispatch::scene::esize_of_children(e, Ptr::new(node))
    ) == 0
    {
        e.with_stack(12, |e, update| {
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(update),
                    0.0f32,
                    crate::word_as(0u8),
                    crate::word_as(0u8)
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update))
            );
        });
    }
}

// Typed from 00452580
/// `TES::UpdateCurrentGridCell` (Xbox PDB): follows the player (or camera) position `pos` (two
/// floats) across the exterior grid.
pub fn tes_update_current_grid_cell(e: &mut Engine, this: Ptr<TES>, pos: Ptr, flag: u8) -> bool {
    grid_steps_bring_up(e, GRID_STEPS_PER_FRAME);
    let base = this.addr();
    let list = typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(this))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_c840,
        crate::game_update::cells::mark_quadrants_second(e, crate::word_as(this))
    );
    if e.global::<u8>(GRID_FLAG_MOVED) != 0
        && e.global::<u8>(GRID_FLAG_MOVED_COPY) == 0
        && typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(this))
        ) == 0
    {
        e.set_global(GRID_FLAG_MOVED, 0u8);
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_c780,
            crate::game_update::cells::mark_quadrants_first(e, crate::word_as(this))
        );
    }
    let script_context: u32 = e.global(SCRIPT_CONTEXT);
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(script_context))
    ) {
        let bound = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0xc0));
        engine_core::typed_call!(crate::havok::FAMILY, 0x0062_8da0, crate::havok::unplaced_a_006::loaded_area_bound_clear(e, crate::word_as(bound)); registers bound);
    }
    let grid_cells = e.get(this, TES::pGridCellA);
    let cell = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_7070,
        crate::cell_refs::tes::tes_get_current_cell(e, crate::word_as(this))
    );
    let bound = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0xc0));
    typed_call!(
        crate::havok::FAMILY,
        0x0062_71b0,
        crate::havok::area_bound::update(
            e,
            crate::word_as(bound),
            crate::word_as(cell),
            crate::word_as(grid_cells)
        )
    );
    if e.global::<u32>(DATA_HANDLER) == 0 {
        return false;
    }
    if e.get(this, TES::iCurrentGridX) == 0x7fff_ffff
        || e.get(this, TES::iCurrentGridY) == 0x7fff_ffff
    {
        if !pos.is_null() {
            let x_value = e.mem.f32(pos.addr());
            let cell_x = typed_call!(
                crate::crt::FAMILY,
                0x0040_6d90,
                crate::crt::game_wrappers::round_to_int(e, crate::word_as(x_value))
            ) >> 12;
            e.set(this, TES::iCurrentGridX, cell_x);
            let y_value = e.mem.f32(pos.addr() + 4);
            let cell_y = typed_call!(
                crate::crt::FAMILY,
                0x0040_6d90,
                crate::crt::game_wrappers::round_to_int(e, crate::word_as(y_value))
            ) >> 12;
            e.set(this, TES::iCurrentGridY, cell_y);
            let grid_x = e.get(this, TES::iCurrentGridX);
            e.set(this, TES::iCurrentQueuedX, grid_x);
            let grid_y = e.get(this, TES::iCurrentGridY);
            e.set(this, TES::iCurrentQueuedY, grid_y);
        }
        let world_space = e.get(this, TES::pWorldSpace);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7d70,
            crate::cell_refs::tes_p2::fn_00457d70(
                e,
                crate::word_as(this),
                1u8,
                crate::word_as(world_space),
                0u8
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_15a0,
            crate::cell_refs::tes_rest::fn_004515a0(
                e,
                crate::word_as(this),
                crate::word_as(pos),
                crate::word_as(0u32)
            )
        );
        return true;
    }
    let x_value = e.mem.f32(pos.addr());
    let position_x = typed_call!(
        crate::crt::FAMILY,
        0x0040_6d90,
        crate::crt::game_wrappers::round_to_int(e, crate::word_as(x_value))
    );
    let y_value = e.mem.f32(pos.addr() + 4);
    let position_y = typed_call!(
        crate::crt::FAMILY,
        0x0040_6d90,
        crate::crt::game_wrappers::round_to_int(e, crate::word_as(y_value))
    );
    let grid_x = e.get(this, TES::iCurrentGridX);
    let offset_x = position_x.wrapping_sub(grid_x.wrapping_shl(12).wrapping_add(0x800));
    let grid_y = e.get(this, TES::iCurrentGridY);
    let offset_y = position_y.wrapping_sub(grid_y.wrapping_shl(12).wrapping_add(0x800));
    let mut extent: f32 = e.global(FLOAT_CELL_EXTENT);
    let grids = setting_uint(e, SETTING_GRIDS_TO_LOAD);
    let jip = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(JIP_SMALL_GRID_TEST, &[grids])
    } else {
        None
    };
    if jip.map_or(grids == 3, |small| small != 0) {
        extent = e.global(FLOAT_CELL_EXTENT_SMALL_GRID);
    }
    let distance_x = typed_call!(
        crate::dispatch::FAMILY,
        0x00ec_7d40,
        crate::dispatch::methods::object_get_2(e, crate::word_as(offset_x))
    );
    e.set(
        this,
        TES::fCell_delta_x,
        native::to_float(extent as f64 - distance_x as f64),
    );
    let distance_y = typed_call!(
        crate::dispatch::FAMILY,
        0x00ec_7d40,
        crate::dispatch::methods::object_get_2(e, crate::word_as(offset_y))
    );
    e.set(
        this,
        TES::fCell_delta_y,
        native::to_float(extent as f64 - distance_y as f64),
    );
    let script_running = typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(script_context))
    );
    let zero: f64 = e.global(DOUBLE_ZERO);
    if e.get(this, TES::fCell_delta_x) as f64 > zero
        && e.get(this, TES::fCell_delta_y) as f64 > zero
        && !script_running
    {
        if setting_byte(e, SETTING_BACKGROUND_CELL_LOADS) != 0
            && typed_call!(
                crate::ai::FAMILY,
                0x005f_36f0,
                crate::ai::movement::word_at_34(e, crate::word_as(this))
            ) == 0
        {
            let queued_x = position_x >> 12;
            let queued_y = position_y >> 12;
            if e.get(this, TES::iCurrentQueuedX) != queued_x
                || e.get(this, TES::iCurrentQueuedY) != queued_y
            {
                if setting_byte(e, SETTING_PREEMPTIVELY_UNLOAD_CELLS) != 0
                    && engine_core::abi::RetVal::into_ret(typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_4d50,
                        crate::game_update::tes_buffers::unload_interiors(
                            e,
                            crate::word_as(this),
                            1u8
                        )
                    ))
                    .u32()
                        != 0
                {
                    typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_2490,
                        crate::game_update::tes_cells::clean_up_unused_textures(e, this.addr(), 0)
                    );
                }
                let half = setting_uint(e, SETTING_GRIDS_TO_LOAD) >> 1;
                let reach = half as i32;
                let mut column = e.get(this, TES::iCurrentQueuedX);
                let moved_x = queued_x.wrapping_sub(e.get(this, TES::iCurrentQueuedX));
                if moved_x != 0 {
                    column = ((half.wrapping_add(1)) as i32)
                        .wrapping_mul(moved_x)
                        .wrapping_add(column);
                    let mut offset = reach.wrapping_neg();
                    while offset <= reach {
                        let row = offset.wrapping_add(e.get(this, TES::iCurrentQueuedY));
                        let world_space = typed_call!(
                            crate::multibound::FAMILY,
                            0x004f_d3e0,
                            crate::multibound::getters::world_space(e, crate::word_as(this))
                        );
                        let loader = exterior_cell_loader(e);
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0052_83c0, crate::cell_refs::reference_lifecycle::exterior_cell_loader_queue_cell_load(e, crate::word_as(loader), crate::word_as(world_space), crate::word_as(column), crate::word_as(row)));
                        offset += 1;
                    }
                }
                let mut row = e.get(this, TES::iCurrentQueuedY);
                let moved_y = queued_y.wrapping_sub(e.get(this, TES::iCurrentQueuedY));
                if moved_y != 0 {
                    row = ((half.wrapping_add(1)) as i32)
                        .wrapping_mul(moved_y)
                        .wrapping_add(row);
                    let mut offset = reach.wrapping_neg();
                    while offset <= reach {
                        let column_here = offset.wrapping_add(e.get(this, TES::iCurrentQueuedX));
                        let world_space = typed_call!(
                            crate::multibound::FAMILY,
                            0x004f_d3e0,
                            crate::multibound::getters::world_space(e, crate::word_as(this))
                        );
                        let loader = exterior_cell_loader(e);
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0052_83c0, crate::cell_refs::reference_lifecycle::exterior_cell_loader_queue_cell_load(e, crate::word_as(loader), crate::word_as(world_space), crate::word_as(column_here), crate::word_as(row)));
                        offset += 1;
                    }
                }
                if moved_x != 0 && moved_y != 0 {
                    let world_space = typed_call!(
                        crate::multibound::FAMILY,
                        0x004f_d3e0,
                        crate::multibound::getters::world_space(e, crate::word_as(this))
                    );
                    let loader = exterior_cell_loader(e);
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0052_83c0,
                        crate::cell_refs::reference_lifecycle::exterior_cell_loader_queue_cell_load(
                            e,
                            crate::word_as(loader),
                            crate::word_as(world_space),
                            crate::word_as(column),
                            crate::word_as(row)
                        )
                    );
                }
            }
            e.set(this, TES::iCurrentQueuedX, queued_x);
            e.set(this, TES::iCurrentQueuedY, queued_y);
        }
        return false;
    }

    // The position left the cell: move the grid.
    grid_steps_finish(e);
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_2e40,
        crate::game_update::tes_cells::set_grid_load_flag(e, 0)
    );
    let mut loading_menu = typed_call!(
        crate::interface::FAMILY,
        0x0070_5e80,
        crate::interface::interface_cpp_p2::interface_get_loading_menu_visible(e)
    );
    let loader = exterior_cell_loader(e);
    if loading_menu == 0
        && typed_call!(
            crate::dispatch::FAMILY,
            0x0052_85a0,
            crate::dispatch::forward::exteriorcellloader_call_slot_44(e, crate::word_as(loader))
        ) != 0
        && !typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, crate::word_as(script_context))
        )
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_81e0,
            crate::cell_refs::tes_p2::fn_004581e0(
                e,
                crate::word_as(this),
                crate::word_as(LOADING_AREA_QUEUED_CELLS)
            )
        );
        loading_menu = 1;
    }
    let mut new_x = position_x >> 12;
    let mut new_y = position_y >> 12;
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(script_context))
    ) && typed_call!(
        crate::game_update::FAMILY,
        0x0045_2e90,
        crate::game_update::tes_cells::keeps_current_grid(e, script_context)
    ) {
        new_x = e.get(this, TES::iCurrentGridX);
        new_y = e.get(this, TES::iCurrentGridY);
    }
    let moved_x = new_x.wrapping_sub(e.get(this, TES::iCurrentGridX));
    let moved_y = new_y.wrapping_sub(e.get(this, TES::iCurrentGridY));
    e.set(this, TES::iCurrentGridX, new_x);
    e.set(this, TES::iCurrentGridY, new_y);
    let grid_x = e.get(this, TES::iCurrentGridX);
    e.set(this, TES::iCurrentQueuedX, grid_x);
    let grid_y = e.get(this, TES::iCurrentGridY);
    e.set(this, TES::iCurrentQueuedY, grid_y);
    copy_grid_centre_to_previous(e);
    store_grid_centre(e, this);
    if typed_call!(
        crate::game_update::FAMILY,
        0x0045_2df0,
        crate::game_update::tes_cells::same_grid_centre(
            e,
            GRID_PREVIOUS_CENTRE,
            GRID_CENTRE_REFERENCE
        )
    ) || grid_moved_far(e, moved_x, moved_y)
    {
        copy_grid_centre_to_previous(e);
    }
    let wind = typed_call!(
        crate::game_update::FAMILY,
        0x0045_2e70,
        crate::game_update::tes_cells::wind_value(e, 0)
    );
    e.set_global(GRID_WIND_VALUE, wind);
    e.set_global(GRID_FLAG_MOVED, 1u8);
    let moved: u8 = e.global(GRID_FLAG_MOVED);
    e.set_global(GRID_FLAG_MOVED_COPY, moved);
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_c840,
        crate::game_update::cells::mark_quadrants_second(e, crate::word_as(this))
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_c780,
        crate::game_update::cells::mark_quadrants_first(e, crate::word_as(this))
    );
    use engine_core::hitch::{Count as Hitch, Timed};
    {
        let _timed = Timed::main(Hitch::GridCancelNs);
        let loader = exterior_cell_loader(e);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_8110,
            crate::cell_refs::exterior_loader::fn_00528110(e, crate::word_as(loader))
        );
        let loader = exterior_cell_loader(e);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_81f0,
            crate::cell_refs::exterior_loader::exterior_cell_loader_try_cancel_tasks(
                e,
                crate::word_as(loader)
            )
        ))
        .u32()
            != 0
        {
            let loader = exterior_cell_loader(e);
            e.call(0x0052_82d0, &args![loader]);
        }
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(this))
    ) == 0
        || script_running
    {
        if setting_byte(e, SETTING_PREEMPTIVELY_UNLOAD_CELLS) != 0
            && engine_core::abi::RetVal::into_ret(typed_call!(
                crate::game_update::FAMILY,
                0x0045_4d50,
                crate::game_update::tes_buffers::unload_interiors(e, crate::word_as(this), 1u8)
            ))
            .u32()
                != 0
        {
            let _timed = Timed::main(Hitch::GridTexturesNs);
            typed_call!(
                crate::game_update::FAMILY,
                0x0045_2490,
                crate::game_update::tes_cells::clean_up_unused_textures(e, this.addr(), 0)
            );
        }
        if typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(this))
        ) == 0
        {
            let data_handler: u32 = e.global(DATA_HANDLER);
            let holder = typed_call!(
                crate::dispatch::FAMILY,
                0x0046_0140,
                crate::dispatch::refs::at_10(e, crate::word_as(data_handler))
            )
            .addr();
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, holder));
            let world_space = e.mem.u32(slot);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8200,
                crate::cell_refs::tes_p2::tes_set_world_space(
                    e,
                    crate::word_as(this),
                    crate::word_as(world_space)
                )
            );
        }
        let far = grid_moved_far(e, moved_x, moved_y);
        let world = havok_world(e);
        if world != 0 {
            if far || flag == 0 {
                let world = havok_world(e);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_b540,
                    crate::havok::entity_simulation::update_call(
                        e,
                        crate::word_as(world),
                        crate::word_as(0u32)
                    )
                );
                let world = havok_world(e);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_8f00,
                    crate::havok::entity_simulation::bhkworld_update_i_batch_remove(
                        e,
                        crate::word_as(world),
                        crate::word_as(0u32)
                    )
                );
            }
            let world = havok_world(e);
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_6310,
                crate::havok::lifecycle::bhk_world_increment_batch_remove(e, crate::word_as(world))
            );
        }
        let grid_cells = e.get(this, TES::pGridCellA);
        {
            let _timed = Timed::main(Hitch::GridShiftNs);
            e.vcall(grid_cells.addr(), 0x10, &args![new_x, new_y]);
        }
        let havok = Timed::main(Hitch::GridHavokNs);
        let world = havok_world(e);
        if world != 0 {
            let loader = exterior_cell_loader(e);
            if loading_menu == 0
                && (!far
                    || typed_call!(
                        crate::dispatch::FAMILY,
                        0x0052_85a0,
                        crate::dispatch::forward::exteriorcellloader_call_slot_44(
                            e,
                            crate::word_as(loader)
                        )
                    ) == 0)
            {
                let world = havok_world(e);
                typed_call!(
                    crate::magic::FAMILY,
                    0x0068_a830,
                    crate::magic::fields::bstempeffectparticle_read_u32_at_50(
                        e,
                        crate::word_as(world)
                    )
                );
            }
            if far {
                let world = havok_world(e);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_8f00,
                    crate::havok::entity_simulation::bhkworld_update_i_batch_remove(
                        e,
                        crate::word_as(world),
                        crate::word_as(0u32)
                    )
                );
            } else {
                let world = havok_world(e);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_8f00,
                    crate::havok::entity_simulation::bhkworld_update_i_batch_remove(
                        e,
                        crate::word_as(world),
                        crate::word_as(flag)
                    )
                );
            }
        }
        drop(havok);
        if loading_menu == 0
            && !typed_call!(
                crate::game_update::FAMILY,
                0x0045_2ed0,
                crate::game_update::tes_buffers::all_cells_in_grid_loaded(e, this.addr())
            )
            && !typed_call!(
                crate::extra_data::FAMILY,
                0x0042_ce10,
                crate::extra_data::classes::flag_2_of_244(e, crate::word_as(script_context))
            )
        {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_81e0,
                crate::cell_refs::tes_p2::fn_004581e0(
                    e,
                    crate::word_as(this),
                    crate::word_as(LOADING_AREA_UNLOADED_CELLS)
                )
            );
        }
        if grid_moved_far(e, moved_x, moved_y) {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_7be0,
                crate::cell_refs::tes_p2::tes_init_models_to_load(e, crate::word_as(this), 0u32)
            );
        }
        let world = havok_world(e);
        if world != 0 {
            let world = havok_world(e);
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_6300,
                crate::havok::lifecycle::bhk_world_increment_batch_add(e, crate::word_as(world))
            );
        }
        {
            let _timed = Timed::main(Hitch::GridLoadNs);
            typed_call!(FAMILY, 0x0045_2ff0, tes_grid_array_load(e, this));
        }
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_2e50,
            crate::game_update::tes_cells::dirty_grid_string(e, this.addr())
        );
        let _havok = Timed::main(Hitch::GridHavokNs);
        let world = havok_world(e);
        if world != 0 {
            if far {
                let world = havok_world(e);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_b540,
                    crate::havok::entity_simulation::update_call(
                        e,
                        crate::word_as(world),
                        crate::word_as(0u32)
                    )
                );
            } else {
                let world = havok_world(e);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_b540,
                    crate::havok::entity_simulation::update_call(
                        e,
                        crate::word_as(world),
                        crate::word_as(flag)
                    )
                );
            }
        }
    }
    {
        let _timed = Timed::main(Hitch::GridTexturesNs);
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_2490,
            crate::game_update::tes_cells::clean_up_unused_textures(e, this.addr(), 0)
        );
    }
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_f460,
        crate::env::water::refresh_levels(e)
    );
    let terrain_timed = Timed::main(Hitch::GridTerrainNs);
    if typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(this))
    ) == 0
    {
        let player: u32 = e.global(PLAYER_CHARACTER);
        let player_position = e.vcall(player, PLAYER_SLOT_POSITION, &args![]).u32();
        let world_space = e.get(this, TES::pWorldSpace);
        let terrain = typed_call!(
            crate::game_update::FAMILY,
            0x0058_6170,
            crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world_space))
        );
        typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_ca90,
            crate::distant_terrain::terrain_manager::update(
                e,
                crate::word_as(terrain),
                crate::word_as(player_position),
                0xfu32
            )
        );
    }
    drop(terrain_timed);
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_2e40,
        crate::game_update::tes_cells::set_grid_load_flag(e, 1)
    );
    true
}

// Typed from 00452ff0
/// `TES::GridArrayLoad` (Xbox PDB): loads every cell of the `uGridsToLoad` square around the
/// current grid cell, then attaches them.
pub fn tes_grid_array_load(e: &mut Engine, this: Ptr<TES>) {
    grid_steps_finish(e);
    e.with_stack(SCOPE_GUARD_SIZE, |e, guard| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                0x1au32,
                1u8,
                crate::word_as(TES_CPP_PATH),
                0x8d6u32
            )
        );
        let half = setting_uint(e, SETTING_GRIDS_TO_LOAD) >> 1;
        let origin_x = e.get(this, TES::iCurrentGridX).wrapping_sub(half as i32);
        let half = setting_uint(e, SETTING_GRIDS_TO_LOAD) >> 1;
        let origin_y = e.get(this, TES::iCurrentGridY).wrapping_sub(half as i32);
        let mut loading_menu_visible = 0u8;
        if (typed_call!(
            crate::interface::FAMILY,
            0x0070_5e80,
            crate::interface::interface_cpp_p2::interface_get_loading_menu_visible(e)
        ) != 0)
        {
            loading_menu_visible = 1;
        }
        let loading_menu_raw = typed_call!(
            crate::interface::FAMILY,
            0x0070_5e80,
            crate::interface::interface_cpp_p2::interface_get_loading_menu_visible(e)
        );
        let save_load: u32 = e.global(SAVE_LOAD_GAME);
        let script_context: u32 = e.global(SCRIPT_CONTEXT);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_34f0,
            crate::dispatch::refs::nothing_2(e, crate::word_as(save_load), 1u32)
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_3500,
            crate::game_update::tes_cells::set_grid_loading(e, script_context, 1)
        );
        let world = havok_world(e);
        if world != 0 {
            let world = havok_world(e);
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_6300,
                crate::havok::lifecycle::bhk_world_increment_batch_add(e, crate::word_as(world))
            );
        }
        use engine_core::hitch::{Count as Hitch, Timed};
        let cells_timed = Timed::main(Hitch::GridLoadCellsNs);
        let mut x = 0u32;
        while x < grids_to_load(e) {
            let mut y = 0u32;
            while y < grids_to_load(e) {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_1a50, crate::cell_refs::tes_rest::tes_load_grid_cell(e, crate::word_as(this), crate::word_as(x), crate::word_as(y), crate::word_as(origin_x.wrapping_add(x as i32)), crate::word_as(origin_y.wrapping_add(y as i32))));
                let world_space = typed_call!(
                    crate::multibound::FAMILY,
                    0x004f_d3e0,
                    crate::multibound::getters::world_space(e, crate::word_as(this))
                );
                let handler: u32 = e.global(DATA_HANDLER);
                let cell = e
                    .call(
                        DATA_HANDLER_GET_CELL,
                        &args![
                            handler,
                            origin_x.wrapping_add(x as i32),
                            origin_y.wrapping_add(y as i32),
                            world_space,
                            0u32
                        ],
                    )
                    .u32();
                let tes = tes_singleton(e);
                if typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_3490,
                    crate::game_update::tes_buffers::contains(e, tes, cell)
                ) != 0
                {
                    typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_4b90,
                        crate::game_update::tes_buffers::add_to_buffer(e, this.addr(), cell)
                    );
                }
                let save_load: u32 = e.global(SAVE_LOAD_GAME);
                let counts = loading_menu_raw != 0
                    || (typed_call!(
                        crate::draw::FAMILY,
                        0x0047_c850,
                        crate::draw::shapes::answers_false(e, crate::word_as(save_load))
                    ) && typed_call!(
                        crate::draw::FAMILY,
                        0x0047_c850,
                        crate::draw::shapes::answers_false(e, crate::word_as(save_load))
                    ));
                if counts {
                    let first = typed_call!(
                        crate::multibound::FAMILY,
                        0x0043_d4d0,
                        crate::multibound::getters::setting_value(
                            e,
                            crate::word_as(SETTING_GRIDS_TO_LOAD)
                        )
                    );
                    let second = typed_call!(
                        crate::multibound::FAMILY,
                        0x0043_d4d0,
                        crate::multibound::getters::setting_value(
                            e,
                            crate::word_as(SETTING_GRIDS_TO_LOAD)
                        )
                    );
                    let _cells = e.mem.u32(first).wrapping_mul(e.mem.u32(second));
                    let save_load: u32 = e.global(SAVE_LOAD_GAME);
                    if typed_call!(
                        crate::draw::FAMILY,
                        0x0047_c850,
                        crate::draw::shapes::answers_false(e, crate::word_as(save_load))
                    ) && typed_call!(
                        crate::draw::FAMILY,
                        0x0047_c850,
                        crate::draw::shapes::answers_false(e, crate::word_as(save_load))
                    ) {
                        engine_core::typed_call!(crate::forms::FAMILY, 0x0086_1ea0, crate::forms::record_streams::tes_invoke_get_tick_count_import(e, crate::word_as(save_load)));
                    }
                }
                y += 1;
            }
            x += 1;
        }
        drop(cells_timed);
        let havok_timed = Timed::main(Hitch::GridLoadHavokNs);
        let world = havok_world(e);
        if world != 0 {
            let world = havok_world(e);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_b540, crate::havok::entity_simulation::update_call(e, crate::word_as(world), crate::word_as(0u32)));
        }
        drop(havok_timed);
        let pass_timed = Timed::main(Hitch::GridLoadPassNs);
        let save_load: u32 = e.global(SAVE_LOAD_GAME);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_34f0,
            crate::dispatch::refs::nothing_2(e, crate::word_as(save_load), 0u32)
        );
        if (typed_call!(
            crate::main_unit::FAMILY,
            0x0087_27b0,
            crate::main_unit::main_p2::fn_008727b0(e, crate::word_as(save_load))
        ) != 0)
        {
            let first = u8::from(typed_call!(
                crate::draw::FAMILY,
                0x0047_c850,
                crate::draw::shapes::answers_false(e, crate::word_as(save_load))
            ));
            let second = u8::from(typed_call!(
                crate::draw::FAMILY,
                0x0047_c850,
                crate::draw::shapes::answers_false(e, crate::word_as(save_load))
            ));
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_34f0,
                crate::dispatch::refs::nothing_2(e, crate::word_as(save_load), 1u32)
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_34f0,
                crate::dispatch::refs::nothing_2(e, crate::word_as(save_load), 1u32)
            );
            typed_call!(crate::forms::FAMILY,0x0085_8af0,crate::forms::load_queue::finish_load(e,Ptr::new(save_load),Ptr::<()>::NULL,Ptr::<()>::NULL,false));
            typed_call!(crate::forms::FAMILY, 0x0085_f850, crate::forms::components::tessaveloadgame_invoke_process_lists_fn(e, crate::word_as(save_load), false); words save_load, 0u32);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_34f0,
                crate::dispatch::refs::nothing_2(e, crate::word_as(save_load), second as u32)
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_34f0,
                crate::dispatch::refs::nothing_2(e, crate::word_as(save_load), first as u32)
            );
        }
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_3500,
            crate::game_update::tes_cells::set_grid_loading(e, script_context, 0)
        );
        if !typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, crate::word_as(script_context))
        ) {
            e.call(0x0084_92b0, &args![script_context, 0u32]);
        }
        drop(pass_timed);
        let world = havok_world(e);
        if world != 0 {
            let world = havok_world(e);
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_6300,
                crate::havok::lifecycle::bhk_world_increment_batch_add(e, crate::word_as(world))
            );
        }
        let in_steps = loading_menu_visible == 0 && grid_steps_on(e);
        let steps_size = if in_steps { grids_to_load(e) } else { 0 };
        let mut x = 0u32;
        while x < grids_to_load(e) {
            let mut y = 0u32;
            while y < grids_to_load(e) {
                if typed_call!(
                    crate::multibound::FAMILY,
                    0x004f_d3e0,
                    crate::multibound::getters::world_space(e, crate::word_as(this))
                ) != 0
                {
                    let world_space = typed_call!(
                        crate::multibound::FAMILY,
                        0x004f_d3e0,
                        crate::multibound::getters::world_space(e, crate::word_as(this))
                    );
                    let handler: u32 = e.global(DATA_HANDLER);
                    let cell = e
                        .call(
                            DATA_HANDLER_GET_CELL,
                            &args![
                                handler,
                                origin_x.wrapping_add(x as i32),
                                origin_y.wrapping_add(y as i32),
                                world_space,
                                0u32
                            ],
                        )
                        .u32();
                    if cell != 0 {
                        if typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0045_0fd0,
                            crate::cell_refs::fields::tes_read_u8_at_26(e, crate::word_as(cell))
                        ) == 5
                        {
                            let flag = (loading_menu_visible == 0) as u8;
                            let outer = steps_size >= 5
                                && (x == 0 || y == 0 || x + 1 == steps_size || y + 1 == steps_size);
                            if outer {
                                let pending = GridStepsCell {
                                    tes: this.addr(),
                                    world_space,
                                    x: origin_x.wrapping_add(x as i32),
                                    y: origin_y.wrapping_add(y as i32),
                                    flag,
                                };
                                grid_steps::enqueue(e, pending);
                            } else {
                                grid_bring_up_cell(e, this, cell, flag);
                            }
                        }
                        e.with_stack(4, |e, slot| {
                            e.mem.set_u32(slot.addr(), cell);
                            let list = typed_call!(
                                crate::draw::FAMILY,
                                0x0045_bb80,
                                crate::draw::packet::world_translate(e, crate::word_as(this))
                            );
                            crate::forms::unplaced_a_005::prepend(e, list, slot);
                        });
                    }
                }
                y += 1;
            }
            x += 1;
        }
        let havok_timed = Timed::main(Hitch::GridLoadHavokNs);
        let world = havok_world(e);
        if world != 0 {
            let world = havok_world(e);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_b540, crate::havok::entity_simulation::update_call(e, crate::word_as(world), crate::word_as(0u32)));
        }
        drop(havok_timed);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_1570,
            crate::dispatch::forward::tes_forward(e, 0u32)
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_1520,
            crate::cell_refs::fields::tes_write_grid_flag_1(e, 1u8)
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
    });
}

// Typed from 00453550
/// Per-frame update of the world manager (`delta` seconds): the sky's wind to the weather
/// objects, the time accumulator, the cell steps, the task queue and collision listener, the sky
/// update and the main-thread cell update.
pub fn fn_00453550(e: &mut Engine, this: Ptr<TES>, delta: f32) {
    let interior = typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(this))
    );
    if interior == 0 {
        let sky = e.get(this, TES::pSky);
        let wind_speed = typed_call!(FAMILY, 0x0045_36e0, fn_004536e0(e, sky));
        let sky = e.get(this, TES::pSky);
        let wind_angle = typed_call!(FAMILY, 0x0045_3700, fn_00453700(e, sky));
        typed_call!(
            crate::particles::FAMILY,
            0x00c4_68c0,
            crate::particles::motion::set_wind(e, wind_speed, wind_angle)
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_4550,
            crate::havok::world_shapes::initialize_wind_strength_limit(
                e,
                crate::word_as(wind_speed),
                crate::word_as(wind_angle)
            )
        );
    } else {
        typed_call!(
            crate::particles::FAMILY,
            0x00c4_68c0,
            crate::particles::motion::set_wind(e, 0.0f32, 0.0f32)
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_4550,
            crate::havok::world_shapes::initialize_wind_strength_limit(
                e,
                crate::word_as(0.0f32),
                crate::word_as(0.0f32)
            )
        );
    }
    let time = native::to_float(e.global::<f32>(TIME_ACCUMULATOR) as f64 + delta as f64);
    e.set_global(TIME_ACCUMULATOR, time);
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_3860,
        crate::game_update::tes_helpers::lock_step(e, crate::word_as(this), 1u8)
    );
    if interior != 0 {
        let time: f32 = e.global(TIME_ACCUMULATOR);
        typed_call!(
            crate::game_update::FAMILY,
            0x0055_1890,
            crate::game_update::cell_frame::cell_update_3d(
                e,
                crate::word_as(interior),
                crate::word_as(time),
                0u8
            )
        );
    } else {
        let grid_cells = e.get(this, TES::pGridCellA);
        let time: f32 = e.global(TIME_ACCUMULATOR);
        typed_call!(
            crate::game_update::FAMILY,
            0x004b_a9a0,
            crate::game_update::cells::grid_managed_nodes(
                e,
                crate::word_as(grid_cells),
                crate::word_as(time)
            )
        );
    }
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_3860,
        crate::game_update::tes_helpers::lock_step(e, crate::word_as(this), 0u8)
    );
    if setting_uint(e, SETTING_NUM_HW_THREADS) as i32 > 1 {
        let object = typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        );
        typed_call!(
            crate::task_queue::FAMILY,
            0x0087_aa90,
            crate::task_queue::interface::fn_0087aa90(e, crate::word_as(object))
        );
    }
    let listener = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3720,
        crate::game_update::tes_cells::collision_listener(e)
    );
    typed_call!(
        crate::havok::FAMILY,
        0x0062_3640,
        crate::havok::collision_listener::process_damage_queue(e, crate::word_as(listener))
    );
    if setting_uint(e, SETTING_NUM_HW_THREADS) as i32 == 1 {
        let mut seconds = delta as f64;
        if (typed_call!(
            crate::interface::FAMILY,
            0x0070_50d0,
            crate::interface::interface_cpp::interface_in_dialog(e)
        ) != 0)
        {
            let frame_time = typed_call!(
                crate::scripts::FAMILY,
                0x0084_d030,
                crate::scripts::run::float_at_c(e, crate::word_as(FRAME_TIME_OBJECT))
            );
            seconds =
                (x87_step(setting_float(e, SETTING_ANIMATION_MULT) as f64) * frame_time).value();
        }
        let sky = e.get(this, TES::pSky);
        typed_call!(
            crate::sky::FAMILY,
            0x0063_ac70,
            crate::sky::frame::update(e, sky.addr(), native::to_float(seconds))
        );
    }
    if setting_uint(e, SETTING_NUM_HW_THREADS) as i32 == 1 {
        typed_call!(FAMILY, 0x0045_37c0, tes_update_cell_main_thread(e, this));
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0097_5080,
        crate::ai::process_lists::fn_00975080(e, crate::word_as(PROCESS_LISTS))
    );
}

// Typed from 004536e0
/// `Sky::fWindSpeed` (Xbox PDB `+0xCC`), returned in `ST0`.
pub fn fn_004536e0(e: &mut Engine, sky: Ptr) -> f32 {
    e.mem.f32(sky.addr() + 0xcc)
}

// Typed from 00453700
/// `Sky::fWindAngle` (Xbox PDB `+0xD0`), returned in `ST0`.
pub fn fn_00453700(e: &mut Engine, sky: Ptr) -> f32 {
    e.mem.f32(sky.addr() + 0xd0)
}

// Typed from 004537c0
/// `TES::UpdateCellMainThread` (Xbox PDB): updates the sky with the frame time and runs the
// update of the temp node manager with an update object holding the time accumulator.
pub fn tes_update_cell_main_thread(e: &mut Engine, this: Ptr<TES>) {
    let seconds = if (typed_call!(
        crate::interface::FAMILY,
        0x0070_50d0,
        crate::interface::interface_cpp::interface_in_dialog(e)
    ) != 0)
    {
        let frame_time = typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(FRAME_TIME_OBJECT))
        );
        (x87_step(setting_float(e, SETTING_ANIMATION_MULT) as f64) * frame_time).value()
    } else {
        f64::from(typed_call!(
            crate::game_update::FAMILY,
            0x0045_3850,
            crate::game_update::tes_helpers::scaled_frame_seconds(e)
        ))
    };
    let sky = e.get(this, TES::pSky);
    typed_call!(
        crate::sky::FAMILY,
        0x0063_ac70,
        crate::sky::frame::update(e, sky.addr(), native::to_float(seconds))
    );
    e.with_stack(12, |e, update| {
        let time: f32 = e.global(TIME_ACCUMULATOR);
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(update),
                crate::word_as(time),
                crate::word_as(0u8),
                crate::word_as(0u8)
            )
        );
        let temp_node_manager = typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(this))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(
                e,
                crate::word_as(temp_node_manager),
                crate::word_as(update)
            )
        );
    });
}

// Typed from 00453dc0
/// Switches the loaded area to `cell` (null: back to the exterior at `pos`, two floats).
pub fn fn_00453dc0(e: &mut Engine, this: Ptr<TES>, cell: Ptr, pos: Ptr) {
    engine_core::draw_thread::finish_at(e, 0x0045_3dc0);
    grid_steps_finish(e);
    let script_context: u32 = e.global(SCRIPT_CONTEXT);
    if !typed_call!(
        crate::game_update::FAMILY,
        0x0045_1530,
        crate::game_update::frame::tes_running_cell_tests(e, crate::word_as(this))
    ) {
        let main: u32 = e.global(MAIN_OBJECT);
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_1dc0,
            crate::main_unit::main_p2::main_render_menu_background(e, crate::word_as(main))
        );
    }
    let world = havok_world(e);
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_4380,
        crate::game_update::tes_helpers::set_world_toggle(e, world, 0)
    );
    let world = havok_world(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_a640,
        crate::havok::world_queries::bhk_world_set_visual_debugger(
            e,
            crate::word_as(world),
            crate::word_as(0u32)
        )
    );
    let mut current = typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(this))
    );
    if current == cell.addr() {
        typed_call!(
            FAMILY,
            0x0045_2580,
            tes_update_current_grid_cell(e, this, pos, 0)
        );
        return;
    }
    let accumulator = typed_call!(
        crate::render::FAMILY,
        0x00b4_f5c0,
        crate::render::passes::shader_accumulator(e)
    );
    if accumulator != 0 {
        let accumulator = typed_call!(
            crate::render::FAMILY,
            0x00b4_f5c0,
            crate::render::passes::shader_accumulator(e)
        );
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_5570,
            crate::shader::accumulator_passes::remove_all(e, crate::word_as(accumulator))
        );
    }
    if setting_byte(e, SETTING_PREEMPTIVELY_UNLOAD_CELLS) != 0 {
        if current == 0 {
            if engine_core::abi::RetVal::into_ret(typed_call!(
                crate::game_update::FAMILY,
                0x0045_5200,
                crate::game_update::tes_buffers::unload_exteriors(e, crate::word_as(this), 1u8, 0)
            ))
            .u32()
                != 0
            {
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_2490,
                    crate::game_update::tes_cells::clean_up_unused_textures(e, this.addr(), 0)
                );
            }
        } else {
            typed_call!(
                crate::game_update::FAMILY,
                0x0045_3940,
                crate::game_update::tes_helpers::grid_reset(e, crate::word_as(this))
            );
            if engine_core::abi::RetVal::into_ret(typed_call!(
                crate::game_update::FAMILY,
                0x0045_5200,
                crate::game_update::tes_buffers::unload_exteriors(e, crate::word_as(this), 1u8, 0)
            ))
            .u32()
                != 0
            {
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_2490,
                    crate::game_update::tes_cells::clean_up_unused_textures(e, this.addr(), 0)
                );
            }
        }
    }
    if !typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(script_context))
    ) && !(typed_call!(
        crate::interface::FAMILY,
        0x0070_2680,
        crate::interface::interface_cpp::interface_is_menu_id_visible(
            e,
            crate::word_as(0x3efu32),
            0u32
        )
    ) != 0)
    {
        let movie_player: u32 = e.global(MOVIE_PLAYER);
        if !engine_core::typed_call!(
            crate::draw::FAMILY,
            0x00ec_17c0,
            crate::draw::movie::sequence_active(e, crate::word_as(movie_player))
        ) {
            let main: u32 = e.global(MAIN_OBJECT);
            e.call(0x0086_ff70, &args![main]);
        }
    }
    let list = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_6c20,
        crate::cell_refs::components::tesobjectcell_query_cell_extra_data_list(
            e,
            crate::word_as(cell)
        )
    );
    if list != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0052_6270,
            crate::forms::bgs_encounter_zone::set_level_once(e, crate::word_as(list))
        );
    }
    let value = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_7610,
        crate::cell_refs::components::tesobjectcell_query_cell_extra_data_list_2(
            e,
            crate::word_as(cell)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_eeb0,
        crate::forms::actor_forms::bgsimpactdataset_update_set_impact(e, crate::word_as(value))
    );
    let shadow_scene_node = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    typed_call!(
        crate::scene_node::FAMILY,
        0x00b5_ddf0,
        crate::scene_node::lists::set_portal_graph(e, crate::word_as(shadow_scene_node), 0u32)
    );
    let shadow_scene_node = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    typed_call!(
        crate::lights::FAMILY,
        0x00b5_fd60,
        crate::lights::queue::drain(e, crate::word_as(shadow_scene_node))
    );
    let shadow_scene_node = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    typed_call!(
        crate::scene_node::FAMILY,
        0x00b5_d180,
        crate::scene_node::lists::queue_all_removals(e, crate::word_as(shadow_scene_node))
    );
    let mut left_interior = false;
    if current != 0 {
        left_interior = true;
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00552bd0, crate::cell_refs::cell_state::tes_object_cell_detach(e, crate::word_as(current), crate::word_as(1u32)); registers current, 1u32);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b4_f9a0,
            crate::shader::manager::notify_shaders(e)
        );
        let player: u32 = e.global(PLAYER_CHARACTER);
        let value = typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(player), 0u8)
        );
        let shadow_scene_node = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, 0u32)
        );
        typed_call!(
            crate::setup::FAMILY,
            0x00b5_cbd0,
            crate::setup::lists::shadow_light_of(
                e,
                crate::word_as(shadow_scene_node),
                crate::word_as(value)
            )
        );
    }
    if !typed_call!(
        crate::game_update::FAMILY,
        0x0045_4bd0,
        crate::game_update::tes_buffers::contains_interior(
            e,
            crate::word_as(this),
            crate::word_as(cell)
        )
    ) {
        let last = setting_uint(e, SETTING_INTERIOR_CELL_BUFFER).wrapping_sub(1);
        let buffered = typed_call!(
            crate::game_update::FAMILY,
            0x0045_4420,
            crate::game_update::tes_cells::interior_at(e, this.addr(), last as i32)
        );
        if buffered != 0 {
            typed_call!(
                crate::game_update::FAMILY,
                0x0045_5330,
                crate::game_update::tes_buffers::remove_interior(
                    e,
                    crate::word_as(this),
                    crate::word_as(buffered)
                )
            );
        }
    }
    current = cell.addr();
    typed_call!(
        crate::ai::FAMILY,
        0x008d_7dc0,
        crate::ai::records::low_process_set_item_being_used(
            e,
            crate::word_as(this),
            crate::word_as(cell)
        )
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_4440,
        crate::game_update::tes_cells::set_no_extra_scale(e, 1)
    );
    if current != 0 {
        if e.get(this, TES::iSaveGridX) == 0x7fff_ffff && !left_interior {
            let grid_x = e.get(this, TES::iCurrentGridX);
            e.set(this, TES::iSaveGridX, grid_x);
            let grid_y = e.get(this, TES::iCurrentGridY);
            e.set(this, TES::iSaveGridY, grid_y);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_0dd0,
                crate::cell_refs::tes_rest::tes_cull_grid_cells(
                    e,
                    crate::word_as(this),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
        }
        let x_value = e.mem.f32(pos.addr());
        let cell_x = typed_call!(
            crate::crt::FAMILY,
            0x0040_6d90,
            crate::crt::game_wrappers::round_to_int(e, crate::word_as(x_value))
        ) >> 12;
        e.set(this, TES::iCurrentGridX, cell_x);
        let y_value = e.mem.f32(pos.addr() + 4);
        let cell_y = typed_call!(
            crate::crt::FAMILY,
            0x0040_6d90,
            crate::crt::game_wrappers::round_to_int(e, crate::word_as(y_value))
        ) >> 12;
        e.set(this, TES::iCurrentGridY, cell_y);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_0340,
            crate::cell_refs::cell_file::load_all_temp_data(e, crate::word_as(current))
        );
        let script_running = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, crate::word_as(script_context))
        );
        let save_load: u32 = e.global(SAVE_LOAD_GAME);
        typed_call!(
            crate::draw::FAMILY,
            0x0047_c850,
            crate::draw::shapes::answers_false(e, crate::word_as(save_load))
        );
        if typed_call!(
            crate::game_update::FAMILY,
            0x0045_4400,
            crate::game_update::tes_cells::reference_count(e, current)
        ) != 0
            && !typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_0fb0,
                crate::cell_refs::methods::tes_test_limit(e, crate::word_as(current))
            )
        {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_7d70,
                crate::cell_refs::tes_p2::fn_00457d70(
                    e,
                    crate::word_as(this),
                    1u8,
                    crate::word_as(current),
                    0u8
                )
            );
        }
        let object_root = e.get(this, TES::pObjRoot);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00552970, crate::cell_refs::cell_state::tes_object_cell_attach_to_world(e, crate::word_as(current), crate::word_as(object_root)); registers current, object_root);
        let havok_world = typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(current))
        );
        let base = this.addr();
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0xc0)) != 0 {
            let bound = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0xc0));
            engine_core::typed_call!(crate::havok::FAMILY, 0x0062_8da0, crate::havok::unplaced_a_006::loaded_area_bound_clear(e, crate::word_as(bound)); registers bound);
        }
        if havok_world != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_6300,
                crate::havok::lifecycle::bhk_world_increment_batch_add(
                    e,
                    crate::word_as(havok_world)
                )
            );
        }
        typed_call!(
            FAMILY,
            0x0054_bcf0,
            super::references_after_load(e, current, 1)
        );
        let model_loader: u32 = e.global(MODEL_LOADER);
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_7950,
            crate::cell_refs::methods::modelloader_test_object_positive_count(
                e,
                crate::word_as(model_loader),
                crate::word_as(current)
            )
        ) {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_7d70,
                crate::cell_refs::tes_p2::fn_00457d70(
                    e,
                    crate::word_as(this),
                    1u8,
                    crate::word_as(current),
                    0u8
                )
            );
        }
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_5400,
            crate::game_update::tes_cells::set_sky_mode(
                e,
                crate::word_as(this),
                crate::word_as(current)
            )
        );
        if !script_running {
            let io_manager: u32 = e.global(IO_MANAGER);
            e.call(0x00c3_dfa0, &args![io_manager, 1u32]);
        }
        if havok_world != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c6_b540,
                crate::havok::entity_simulation::update_call(
                    e,
                    crate::word_as(havok_world),
                    crate::word_as(0u32)
                )
            );
        }
        let tes = tes_singleton(e);
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_cda0,
            crate::game_update::tes_settings::visit_loaded_cells(e, crate::word_as(tes))
        );
        if !typed_call!(
            crate::game_update::FAMILY,
            0x0045_1530,
            crate::game_update::frame::tes_running_cell_tests(e, crate::word_as(this))
        ) && !script_running
        {
            let player: u32 = e.global(PLAYER_CHARACTER);
            if e.vcall(player, PLAYER_SLOT_FADE_OBJECT, &args![]).u32() != 0 {
                let fader_manager: u32 = e.global(FADER_MANAGER);
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0070_0960,
                    crate::interface::faders::create(
                        e,
                        engine_core::Ptr::new(fader_manager),
                        1,
                        0.0f32,
                        false
                    )
                );
            }
        }
        if !script_running {
            typed_call!(
                crate::ai::FAMILY,
                0x0097_5f90,
                crate::ai::process_lists::fn_00975f90(e, crate::word_as(PROCESS_LISTS))
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_9870,
                crate::cell_refs::tes_p2::tes_create_furniture_list(e, crate::word_as(this))
            );
            typed_call!(
                crate::ai::FAMILY,
                0x0097_2d30,
                crate::ai::process_lists::place_actors_in_beds_or_chairs(
                    e,
                    crate::word_as(PROCESS_LISTS)
                )
            );
            typed_call!(
                crate::ai::FAMILY,
                0x0097_2bb0,
                crate::ai::process_lists::fatigue_pass(e, crate::word_as(PROCESS_LISTS))
            );
        }
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_2490,
            crate::game_update::tes_cells::clean_up_unused_textures(e, this.addr(), 0)
        );
        let handler: u32 = e.global(DATA_HANDLER);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_0360,
            crate::forms::record_values::tesdatahandler_close_tes(e, crate::word_as(handler))
        );
        let node = typed_call!(FAMILY, 0x0054_5cf0, super::cell_state::tes_object_cell_load_3d(e, crate::word_as(current)); registers current).u32();
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(node))
        );
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0045_3470,
            crate::dispatch::scene::esize_of_children(e, crate::word_as(Ptr::<()>::new(node)))
        ) == 0
        {
            e.with_stack(12, |e, update| {
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0043_d410,
                    crate::game_update::frame::update_data_new(
                        e,
                        crate::word_as(update),
                        0.0f32,
                        crate::word_as(0u8),
                        crate::word_as(0u8)
                    )
                );
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_9c60,
                    crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update))
                );
            });
        }
        typed_call!(crate::cell_refs::FAMILY, 0x0054_ba80, crate::cell_refs::reference_updates::tes_object_cell_attach_lights(e, crate::word_as(current), 1u8); words current, 1u32);
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_4c20,
            crate::game_update::tes_buffers::add_interior(
                e,
                crate::word_as(this),
                crate::word_as(cell)
            )
        );
    }
    if !left_interior {
        let accumulator = typed_call!(
            crate::render::FAMILY,
            0x00b4_f5c0,
            crate::render::passes::shader_accumulator(e)
        );
        if accumulator != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00b6_31d0,
                crate::dispatch::unplaced_b_g4_a::fn_00b631d0(e, Ptr::new(accumulator))
            );
        }
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_2a20,
            crate::shader::grass::clear_caches(e)
        );
        let grid_cells = e.get(this, TES::pGridCellA);
        typed_call!(
            crate::game_update::FAMILY,
            0x004b_aec0,
            crate::game_update::grid_cell_array::grid_cell_array_clear_canopy_shadow_mask_texture(
                e,
                crate::word_as(grid_cells)
            )
        );
    }
    if typed_call!(
        crate::game_update::FAMILY,
        0x0045_1530,
        crate::game_update::frame::tes_running_cell_tests(e, crate::word_as(this))
    ) {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7d70,
            crate::cell_refs::tes_p2::fn_00457d70(
                e,
                crate::word_as(this),
                0u8,
                engine_core::Ptr::new(0),
                0u8
            )
        );
    }
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_2490,
        crate::game_update::tes_cells::clean_up_unused_textures(e, this.addr(), 0)
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0070_38b0,
        crate::interface::interface_cpp::interface_set_enemy_actor(e, 0u32)
    );
    let name = typed_call!(
        crate::game_update::FAMILY,
        0x0045_43a0,
        crate::game_update::tes_cells::cell_location_name(e, current)
    );
    let named = e.mem.u8(name) as i8 != 0;
    apply_location_image(e, 0xc74, named, |e| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_43a0,
            crate::game_update::tes_cells::cell_location_name(e, current)
        )
    });
    if !typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(script_context))
    ) {
        let first = typed_call!(
            crate::pathing::FAMILY,
            0x006c_0720,
            crate::pathing::obstacle_manager::instance(e)
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x006c_39c0,
            crate::pathing::obstacle_update::run_update_cycle(e, crate::word_as(first))
        );
    }
}

/// The tail both `00453dc0` and `00454450` end with: the water system is given the image of the
/// location name.
fn apply_location_image(
    e: &mut Engine,
    line: u32,
    named: bool,
    name_of_texture: impl Fn(&mut Engine) -> u32,
) {
    let tes_singleton: u32 = e.global(TES_SINGLETON);
    if !named {
        let water_system = typed_call!(
            crate::multibound::FAMILY,
            0x0070_ec90,
            crate::multibound::getters::word_at_64(e, crate::word_as(tes_singleton))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0052_d3b0,
            crate::dispatch::forward::tesimagespacemodifier_forward_to_member_pointer_assign(
                e,
                crate::word_as(water_system),
                0u32
            )
        );
        return;
    }
    e.with_stack(SCOPE_GUARD_SIZE, |e, guard| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                0x1du32,
                1u8,
                crate::word_as(TES_CPP_PATH),
                crate::word_as(line)
            )
        );
        e.with_stack(4, |e, texture| {
            typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(texture),
                    engine_core::Ptr::new(0)
                )
            );
            let name = name_of_texture(e);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_68c0,
                crate::cell_refs::tes::tes_create_texture_image(
                    e,
                    crate::word_as(tes_singleton),
                    crate::word_as(name),
                    crate::word_as(texture),
                    1u8,
                    0u8
                )
            );
            let image = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture));
            let water_system = typed_call!(
                crate::multibound::FAMILY,
                0x0070_ec90,
                crate::multibound::getters::word_at_64(e, crate::word_as(tes_singleton))
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0052_d3b0,
                crate::dispatch::forward::tesimagespacemodifier_forward_to_member_pointer_assign(
                    e,
                    crate::word_as(water_system),
                    crate::word_as(image)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(texture))
            );
        });
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
    });
}

// Typed from 00454450
/// Leaves the interior cell and returns to the exterior around `pos` (two floats).
pub fn fn_00454450(e: &mut Engine, this: Ptr<TES>, pos: Ptr) {
    let script_context: u32 = e.global(SCRIPT_CONTEXT);
    let world_space = typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(this))
    );
    if world_space != 0 {
        let terrain = typed_call!(
            crate::game_update::FAMILY,
            0x0058_6170,
            crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world_space))
        );
        typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_ca90,
            crate::distant_terrain::terrain_manager::update(
                e,
                crate::word_as(terrain),
                crate::word_as(pos),
                0xfu32
            )
        );
        let terrain = typed_call!(
            crate::game_update::FAMILY,
            0x0058_6170,
            crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world_space))
        );
        typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_cdb0,
            crate::distant_terrain::terrain_manager::update_morph_parameters(
                e,
                crate::word_as(terrain),
                crate::word_as(pos)
            )
        );
    }
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_4440,
        crate::game_update::tes_cells::set_no_extra_scale(e, 0)
    );
    let world_space = e.get(this, TES::pWorldSpace);
    if !world_space.is_null() {
        let value = typed_call!(
            crate::multibound::FAMILY,
            0x0067_33e0,
            crate::multibound::getters::word_at_48(e, crate::word_as(world_space))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_eeb0,
            crate::forms::actor_forms::bgsimpactdataset_update_set_impact(e, crate::word_as(value))
        );
    }
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b5_8070,
        crate::shader::distant::set_hidden(e, 0)
    );
    let world = havok_world(e);
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_4380,
        crate::game_update::tes_helpers::set_world_toggle(e, world, 1)
    );
    let interior = typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(this))
    );
    if interior != 0 {
        let shadow_scene_node = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, 0u32)
        );
        let node_cell = typed_call!(
            crate::multibound::FAMILY,
            0x0045_4b30,
            crate::multibound::getters::portal_graph(e, crate::word_as(shadow_scene_node))
        );
        let interior_cell = typed_call!(
            crate::dispatch::FAMILY,
            0x009d_9f20,
            crate::dispatch::methods::address_of_offset(e, crate::word_as(interior))
        );
        if node_cell == interior_cell {
            let shadow_scene_node = typed_call!(
                crate::multibound::FAMILY,
                0x0045_0b80,
                crate::multibound::getters::shadow_scene_node(e, 0u32)
            );
            typed_call!(
                crate::scene_node::FAMILY,
                0x00b5_ddf0,
                crate::scene_node::lists::set_portal_graph(
                    e,
                    crate::word_as(shadow_scene_node),
                    0u32
                )
            );
        }
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00552bd0, crate::cell_refs::cell_state::tes_object_cell_detach(e, crate::word_as(interior), crate::word_as(1u32)); registers interior, 1u32);
        if !typed_call!(
            crate::game_update::FAMILY,
            0x0045_4bd0,
            crate::game_update::tes_buffers::contains_interior(
                e,
                crate::word_as(this),
                crate::word_as(interior)
            )
        ) {
            let handler: u32 = e.global(DATA_HANDLER);
            engine_core::typed_call!(crate::forms::FAMILY, 0x0046_2290, crate::forms::plugin_loading::unload_cell(e, crate::word_as(handler), crate::word_as(interior)); registers handler, interior);
        } else {
            typed_call!(crate::cell_refs::FAMILY, 0x0054_af40, crate::cell_refs::components::tesobjectcell_invoke_cell_reference_list(e, crate::word_as(interior), 1u8); words interior, 1u32);
        }
        if e.jip_patches() & engine_core::extend::jip_patches::FIXES == 0
            || e.site(0x0045_4576, &[this.addr()]).is_none()
        {
            typed_call!(
                crate::ai::FAMILY,
                0x008d_7dc0,
                crate::ai::records::low_process_set_item_being_used(
                    e,
                    crate::word_as(this),
                    engine_core::Ptr::new(0)
                )
            );
        }
        if !typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, crate::word_as(script_context))
        ) {
            if e.get(this, TES::iSaveGridX) == 0x7fff_ffff {
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_7620,
                    crate::cell_refs::tes::fn_00457620(
                        e,
                        crate::word_as(this),
                        crate::word_as(pos)
                    )
                ) == 0
                {
                    e.set(this, TES::iCurrentGridX, 0x7fff_ffff);
                    e.set(this, TES::iCurrentGridY, 0x7fff_ffff);
                    let grid_x = e.get(this, TES::iCurrentGridX);
                    e.set(this, TES::iCurrentQueuedX, grid_x);
                    let grid_y = e.get(this, TES::iCurrentGridY);
                    e.set(this, TES::iCurrentQueuedY, grid_y);
                }
            } else {
                let exterior_buffer = e.get(this, TES::pExteriorBuffer).addr();
                if e.mem.u32(exterior_buffer) != 0 {
                    let save_x = e.get(this, TES::iSaveGridX);
                    e.set(this, TES::iCurrentGridX, save_x);
                    let save_y = e.get(this, TES::iSaveGridY);
                    e.set(this, TES::iCurrentGridY, save_y);
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_0dd0,
                        crate::cell_refs::tes_rest::tes_cull_grid_cells(
                            e,
                            crate::word_as(this),
                            crate::word_as(0u32),
                            crate::word_as(pos.addr())
                        )
                    );
                } else {
                    e.set(this, TES::iCurrentGridX, 0x7fff_ffff);
                    e.set(this, TES::iCurrentGridY, 0x7fff_ffff);
                    let grid_x = e.get(this, TES::iCurrentGridX);
                    e.set(this, TES::iCurrentQueuedX, grid_x);
                    let grid_y = e.get(this, TES::iCurrentGridY);
                    e.set(this, TES::iCurrentQueuedY, grid_y);
                }
                e.set(this, TES::iSaveGridX, 0x7fff_ffff);
                e.set(this, TES::iSaveGridY, 0x7fff_ffff);
            }
        }
        let shadow_scene_node = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, 0u32)
        );
        typed_call!(
            crate::scene_node::FAMILY,
            0x00b5_d180,
            crate::scene_node::lists::queue_all_removals(e, crate::word_as(shadow_scene_node))
        );
        let player: u32 = e.global(PLAYER_CHARACTER);
        let value = typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(player), 0u8)
        );
        let shadow_scene_node = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, 0u32)
        );
        typed_call!(
            crate::setup::FAMILY,
            0x00b5_cbd0,
            crate::setup::lists::shadow_light_of(
                e,
                crate::word_as(shadow_scene_node),
                crate::word_as(value)
            )
        );
    }
    let land_root = e.get(this, TES::pObjLandRoot);
    if !land_root.is_null() {
        let node = typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(land_root))
        );
        if node != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x0045_0f90,
                crate::scene::trees::set_app_culled(e, crate::word_as(node), 0u8)
            );
        }
        typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_d1f0,
            crate::distant_terrain::runs::update_water_lod(e, 1u8)
        );
    }
    havok_world(e);
    let debugger = typed_call!(FAMILY, 0x0045_4ae0, fn_00454ae0(e));
    let world = havok_world(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_a640,
        crate::havok::world_queries::bhk_world_set_visual_debugger(
            e,
            crate::word_as(world),
            crate::word_as(debugger as u32)
        )
    );
    let script_running = typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(script_context))
    );
    let save_load: u32 = e.global(SAVE_LOAD_GAME);
    let save_load_answer = u8::from(typed_call!(
        crate::draw::FAMILY,
        0x0047_c850,
        crate::draw::shapes::answers_false(e, crate::word_as(save_load))
    ));
    typed_call!(
        FAMILY,
        0x0045_2580,
        tes_update_current_grid_cell(e, this, pos, (save_load_answer == 0) as u8)
    );
    let grid_x = e.get(this, TES::iCurrentGridX);
    let grid_y = e.get(this, TES::iCurrentGridY);
    let centre_cell = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_1900,
        crate::cell_refs::components::tes_query_grid_cell_array_get(
            e,
            crate::word_as(this),
            crate::word_as(grid_x),
            crate::word_as(grid_y)
        )
    );
    let model_loader: u32 = e.global(MODEL_LOADER);
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_7950,
        crate::cell_refs::methods::modelloader_test_object_positive_count(
            e,
            crate::word_as(model_loader),
            crate::word_as(centre_cell)
        )
    ) {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7d70,
            crate::cell_refs::tes_p2::fn_00457d70(
                e,
                crate::word_as(this),
                1u8,
                crate::word_as(centre_cell),
                0u8
            )
        );
    }
    let world = havok_world(e);
    if world != 0 {
        let world = havok_world(e);
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_6300,
            crate::havok::lifecycle::bhk_world_increment_batch_add(e, crate::word_as(world))
        );
    }
    if !script_running {
        let io_manager: u32 = e.global(IO_MANAGER);
        e.call(0x00c3_dfa0, &args![io_manager, 4u32]);
    }
    let value = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
    typed_call!(
        crate::game_update::FAMILY,
        0x004b_a7d0,
        crate::game_update::grid_cell_array::fn_004ba7d0(e, crate::word_as(value))
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_c840,
        crate::game_update::cells::mark_quadrants_second(e, crate::word_as(this))
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_c780,
        crate::game_update::cells::mark_quadrants_first(e, crate::word_as(this))
    );
    let world = havok_world(e);
    if world != 0 {
        let world = havok_world(e);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_b540,
            crate::havok::entity_simulation::update_call(
                e,
                crate::word_as(world),
                crate::word_as(0u32)
            )
        );
    }
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_cda0,
        crate::game_update::tes_settings::visit_loaded_cells(e, crate::word_as(this))
    );
    e.with_stack(12, |e, point| {
        let x = e.mem.f32(pos.addr());
        let y = e.mem.f32(pos.addr() + 4);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, point, x, y, 0.0f32)
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_72e0,
            crate::cell_refs::tes::fn_004572e0(
                e,
                crate::word_as(this),
                crate::word_as(pos),
                crate::word_as(point.addr() + 8)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_1590,
            crate::cell_refs::fields::tes_write_grid_flag_2(e, 0u8)
        );
        let point_words = [
            e.mem.u32(point.addr()),
            e.mem.u32(point.addr() + 4),
            e.mem.u32(point.addr() + 8),
        ];
        let global_words = [
            e.global::<u32>(SCENE_POINT),
            e.global::<u32>(SCENE_POINT + 4),
            e.global::<u32>(SCENE_POINT + 8),
        ];
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0057_d0a0,
            crate::forms::grass_points::fn_0057d0a0(
                e,
                crate::word_as(point_words[0]),
                crate::word_as(point_words[1]),
                crate::word_as(point_words[2]),
                crate::word_as(global_words[0]),
                crate::word_as(global_words[1]),
                crate::word_as(global_words[2]),
                crate::word_as(1.0f32)
            )
        );
    });
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_1590,
        crate::cell_refs::fields::tes_write_grid_flag_2(e, 1u8)
    );
    if !typed_call!(
        crate::game_update::FAMILY,
        0x0045_1530,
        crate::game_update::frame::tes_running_cell_tests(e, crate::word_as(this))
    ) && !script_running
    {
        let seconds = setting_float(e, SETTING_FADE_TO_BLACK_FADE_SECONDS);
        let fader_manager: u32 = e.global(FADER_MANAGER);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_0960,
            crate::interface::faders::create(
                e,
                engine_core::Ptr::new(fader_manager),
                1,
                seconds,
                true
            )
        );
    }
    if !script_running {
        typed_call!(
            crate::ai::FAMILY,
            0x0097_5f90,
            crate::ai::process_lists::fn_00975f90(e, crate::word_as(PROCESS_LISTS))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_9870,
            crate::cell_refs::tes_p2::tes_create_furniture_list(e, crate::word_as(this))
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0097_2d30,
            crate::ai::process_lists::place_actors_in_beds_or_chairs(
                e,
                crate::word_as(PROCESS_LISTS)
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0097_2bb0,
            crate::ai::process_lists::fatigue_pass(e, crate::word_as(PROCESS_LISTS))
        );
    }
    if interior != 0
        && !typed_call!(
            crate::game_update::FAMILY,
            0x0045_4b10,
            crate::game_update::tes_cells::shows_sky(e, crate::word_as(interior))
        )
    {
        let sky = e.get(this, TES::pSky).addr();
        let first = typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(sky))
        );
        typed_call!(
            crate::sky::FAMILY,
            0x0063_ddb0,
            crate::sky::state::add_sounds(e, sky, crate::word_as(first))
        );
        let sky = e.get(this, TES::pSky).addr();
        let second = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(sky))
        );
        let sky = e.get(this, TES::pSky).addr();
        typed_call!(
            crate::sky::FAMILY,
            0x0063_ddb0,
            crate::sky::state::add_sounds(e, sky, crate::word_as(second))
        );
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_1cf0,
        crate::cell_refs::reference_updates::tes_update_grid_lights(e, crate::word_as(this)); inline
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_5400,
        crate::game_update::tes_cells::set_sky_mode(e, crate::word_as(this), 0)
    );
    let object_root = e.get(this, TES::pObjRoot);
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(object_root))
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0070_38b0,
        crate::interface::interface_cpp::interface_set_enemy_actor(e, 0u32)
    );
    if typed_call!(
        crate::game_update::FAMILY,
        0x0045_1530,
        crate::game_update::frame::tes_running_cell_tests(e, crate::word_as(this))
    ) {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7d70,
            crate::cell_refs::tes_p2::fn_00457d70(
                e,
                crate::word_as(this),
                0u8,
                engine_core::Ptr::new(0),
                0u8
            )
        );
    }
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_2490,
        crate::game_update::tes_cells::clean_up_unused_textures(e, this.addr(), 0)
    );
    let mut named = false;
    let world_space = e.get(this, TES::pWorldSpace);
    if !world_space.is_null() {
        let text = typed_call!(
            crate::game_update::FAMILY,
            0x0045_4b50,
            crate::game_update::tes_cells::world_location_name(e, crate::word_as(world_space))
        );
        named = e.mem.u8(text) as i8 != 0;
    }
    apply_location_image(e, 0xd6a, named, |e| {
        let world_space = e.get(this, TES::pWorldSpace);
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_4b50,
            crate::game_update::tes_cells::world_location_name(e, crate::word_as(world_space))
        )
    });
    e.set_global(GRID_REBUILT_FLAG, 1u8);
    store_grid_centre(e, this);
    copy_grid_centre_to_previous(e);
    let wind = typed_call!(
        crate::game_update::FAMILY,
        0x0045_2e70,
        crate::game_update::tes_cells::wind_value(e, 0)
    );
    e.set_global(GRID_WIND_VALUE, wind);
    e.set_global(GRID_FLAG_MOVED, 0u8);
    let moved: u8 = e.global(GRID_FLAG_MOVED);
    e.set_global(GRID_FLAG_MOVED_COPY, moved);
    let world_space = typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(this))
    );
    let terrain = typed_call!(
        crate::game_update::FAMILY,
        0x0058_6170,
        crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world_space))
    );
    let terrain_flag = typed_call!(
        crate::game_update::FAMILY,
        0x0045_4b70,
        crate::game_update::tes_cells::has_terrain_root(e, crate::word_as(terrain))
    );
    e.set_global(GRID_FLAG_TERRAIN, terrain_flag as u8);
    if !typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(script_context))
    ) {
        let first = typed_call!(
            crate::pathing::FAMILY,
            0x006c_0720,
            crate::pathing::obstacle_manager::instance(e)
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x006c_39c0,
            crate::pathing::obstacle_update::run_update_cycle(e, crate::word_as(first))
        );
    }
}

// Typed from 00454ae0
/// `bHavokDebug:HAVOK`'s value.
pub fn fn_00454ae0(e: &mut Engine) -> u8 {
    typed_call!(FAMILY, 0x0045_4af0, fn_00454af0(e, SETTING_HAVOK_DEBUG))
}

// Typed from 00454af0
/// A `bool` setting's value: the byte `00408d60` finds in the setting `this`.
pub fn fn_00454af0(e: &mut Engine, this: u32) -> u8 {
    setting_byte(e, this)
}

// Typed from 00454b48
/// A single `INT3` byte, the alignment padding after `00454b30`.
pub fn fn_00454b48(_e: &mut Engine) {
    panic!("INT3 at 00454b48: breakpoint exception (alignment padding, never called)");
}

// Globals of `TES::TestAllCells`.
const TEST_BASE_OBJECTS_CHECKED: u32 = 0x011c_3ef4;
const TEST_MODE: u32 = 0x011c_3ef0;
const TEST_WORLD_SPACE_NODE: u32 = 0x011c_3eec;
const TEST_INTERIOR_COUNT: u32 = 0x011c_3ee8;
const TEST_ENTER_WORLD_SPACE: u32 = 0x011c_3ee4;
const TEST_INTERIOR_INDEX: u32 = 0x011c_3ee0;
const TEST_CELL_X: u32 = 0x011c_3edc;
const TEST_CELL_Y: u32 = 0x011c_3ed8;
const TEST_EXTERIOR_COUNT: u32 = 0x011c_3ed4;
const TEST_INPUT_SIGN: u32 = 0x0118_6080;
const TEST_LOGGING: u32 = 0x0118_607c;
const TEST_OUTPUT_FILE: u32 = 0x0118_6084;
const TEST_TEXT_BASE_OBJECT_MODELS: u32 = 0x0101_7c50;
const TEST_TEXT_BASE_OBJECT_ICONS: u32 = 0x0101_7c08;
const TEST_TEXT_WORLD_SPACE: u32 = 0x0101_7bb8;
const TEST_TEXT_INTERIORS: u32 = 0x0101_7b7c;
const TEST_TEXT_EXTERIOR_LINE: u32 = 0x0101_7a70;
const TEST_TEXT_EXTERIOR_ROW: u32 = 0x0101_7a48;
const TEST_TEXT_INTERIOR_LINE: u32 = 0x0101_7af8;
const TEST_TEXT_INTERIOR_ROW: u32 = 0x0101_7acc;
const TEST_PREFIX: u32 = 0x0101_7bfc;
const TEST_TEXT_YES: u32 = 0x0101_7b68;
const TEST_TEXT_NO: u32 = 0x0101_7b64;
const TEST_FLOAT_TEN: u32 = 0x0101_7b78;
const TEST_DOUBLE_THOUSAND: u32 = 0x0101_7b70;
const TEST_DOUBLE_HALF_CELL: u32 = 0x0101_6968;
const TEST_DOUBLE_ZERO: u32 = 0x0101_2060;
const NI_POINT3_ZERO: u32 = 0x011f_426c;
const CACHED_LAND_COLUMN_X: u32 = 0x0118_608c;
const CACHED_LAND_COLUMN_Y: u32 = 0x0118_6088;
const CACHED_LAND_ANSWER: u32 = 0x011c_3ef8;
const TEST_CALLBACK: u32 = 0x0055_7dd0;
const IMPORT_SEND_INPUT: u32 = 0x00fd_f2d4;
const DEBUG_PRINT: u32 = 0x005b_5e40;
const MESSAGE_HANDLER_OUTPUT: u32 = 0x00c3_c220;
const DATA_HANDLER_PREPARE_INTERIORS: u32 = 0x0046_19b0;
const DATA_HANDLER_GET_INTERIOR: u32 = 0x0046_1980;
const WORLD_SPACE_LOAD_CELL: u32 = 0x0058_5b30;
const FORM_SLOT_NAME: u32 = 0x130;
const WORLD_SPACE_MIN_X: u32 = 0x0045_65f0;
const WORLD_SPACE_MIN_Y: u32 = 0x0081_2870;
const WORLD_SPACE_MAX_X: u32 = 0x009b_88a0;
const WORLD_SPACE_MAX_Y: u32 = 0x009b_88c0;
const TIME_OBJECT_ADVANCE: u32 = 0x0086_7a40;
const PLAYER_HANDLE_POSITION_REQUEST: u32 = 0x0093_bea0;
const SCENE_INFO_TOTALS: u32 = 0x004a_8bb0;
const SCENE_INFO_BUILD_M_NUMBER: u32 = 0x004a_9120;

/// `_ftol2` of a world-space bound shifted down to cell units.
pub(super) fn world_space_bound_in_cells(e: &mut Engine, getter: u32, world_space: u32) -> i32 {
    let value = e.call(getter, &args![world_space]).f64();
    engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    ))
    .i32()
        >> 12
}

/// The name text of a form (`vtable + 0x130`) compared with `"test"` on four characters.
fn test_name_differs(e: &mut Engine, form: u32) -> bool {
    let name = e.vcall(form, FORM_SLOT_NAME, &args![]).u32();
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_64f0,
        crate::game_update::tes_helpers::strnicmp(
            e,
            crate::word_as(name),
            crate::word_as(TEST_PREFIX),
            4u32
        )
    ) != 0
}

/// The item of a list node (`006815c0` returns the node's address; the item is its first word).
pub(super) fn list_node_item(e: &mut Engine, node: u32) -> u32 {
    let address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(address)
}

/// The pointer to `"Y"` or `"N"` the test prints for the portals column.
fn portals_text(portals: bool) -> u32 {
    if portals {
        TEST_TEXT_YES
    } else {
        TEST_TEXT_NO
    }
}

// Typed from 004556d0
/// `TES::TestAllCells` (Xbox PDB): the debug run that loads every cell in turn and prints a line
/// per cell.
pub fn tes_test_all_cells(e: &mut Engine, this: Ptr<TES>, mode: i32) {
    let mut mode = mode;
    if mode == 4 || mode == 5 || mode == 9 {
        e.set_global(TEST_BASE_OBJECTS_CHECKED, 1u8);
    }
    if (6..=7).contains(&mode) {
        mode -= 5;
        e.set_global(TEST_BASE_OBJECTS_CHECKED, 1u8);
        engine_core::typed_call!(
            crate::io_tasks::FAMILY,
            0x005a_8040,
            crate::io_tasks::fn_005a8040(e, crate::word_as(this), crate::word_as(TEST_CALLBACK))
        );
    }
    let handler: u32 = e.global(DATA_HANDLER);
    if mode == -1 {
        e.set(this, TES::bRunningCellTests, false);
        typed_call!(crate::cell_refs::FAMILY, 0x0043_b2b0, crate::cell_refs::methods::message_handler_inc_disable_warning_count(e, 0u8); words 0u32);
        e.set(this, TES::pTACRegionFilter, Ptr::new(0));
    } else if mode != 0 {
        e.set_global(TEST_MODE, mode as u32);
        e.set(this, TES::bRunningCellTests, true);
        typed_call!(crate::cell_refs::FAMILY, 0x0043_b2b0, crate::cell_refs::methods::message_handler_inc_disable_warning_count(e, 1u8); words 1u32);
        let output_file: u32 = e.global(TEST_OUTPUT_FILE);
        typed_call!(
            crate::archives::FAMILY,
            0x00af_f0b0,
            crate::archives::search_paths::system_file_delete(e, crate::word_as(output_file))
        );
        if e.global::<u8>(TEST_BASE_OBJECTS_CHECKED) == 0 {
            e.call(DEBUG_PRINT, &args![TEST_TEXT_BASE_OBJECT_MODELS]);
            engine_core::typed_call!(crate::forms::FAMILY, 0x0046_ddb0, crate::forms::plugin_loading::check_models(e, crate::word_as(handler), crate::word_as(0u32)); registers handler, 0u32);
            e.call(DEBUG_PRINT, &args![TEST_TEXT_BASE_OBJECT_ICONS]);
            engine_core::typed_call!(crate::forms::FAMILY, 0x0046_ec10, crate::forms::plugin_loading::check_icons(e, crate::word_as(handler)); registers handler);
            e.set_global(TEST_BASE_OBJECTS_CHECKED, 1u8);
        }
        if matches!(mode, 1 | 4 | 5 | 9)
            && e.global::<u32>(TEST_WORLD_SPACE_NODE) == 0
            && e.global::<u32>(TEST_INTERIOR_COUNT) == 0
        {
            let first = typed_call!(
                crate::dispatch::FAMILY,
                0x0046_0140,
                crate::dispatch::refs::at_10(e, crate::word_as(handler))
            )
            .addr();
            e.set_global(TEST_WORLD_SPACE_NODE, first);
            e.set_global(TEST_ENTER_WORLD_SPACE, 1u8);
            start_interior_walk(e, handler);
        } else if mode == 3 {
            let node: u32 = e.global(TEST_WORLD_SPACE_NODE);
            let current = e.get(this, TES::pWorldSpace).addr();
            if node == 0 || list_node_item(e, node) != current {
                let first = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0046_0140,
                    crate::dispatch::refs::at_10(e, crate::word_as(handler))
                )
                .addr();
                e.set_global(TEST_WORLD_SPACE_NODE, first);
                while e.global::<u32>(TEST_WORLD_SPACE_NODE) != 0 {
                    let node: u32 = e.global(TEST_WORLD_SPACE_NODE);
                    let world_space = list_node_item(e, node);
                    if world_space != 0 && world_space == e.get(this, TES::pWorldSpace).addr() {
                        break;
                    }
                    let node: u32 = e.global(TEST_WORLD_SPACE_NODE);
                    let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                    e.set_global(TEST_WORLD_SPACE_NODE, next);
                }
            }
            if e.global::<u32>(TEST_WORLD_SPACE_NODE) != 0 {
                e.set_global(TEST_ENTER_WORLD_SPACE, 1u8);
                start_interior_walk(e, handler);
            }
        } else if mode == 2 {
            if e.global::<u32>(TEST_WORLD_SPACE_NODE) != 0 {
                e.set_global(TEST_WORLD_SPACE_NODE, 0u32);
                e.set_global(TEST_ENTER_WORLD_SPACE, 0u8);
            }
            if e.global::<u32>(TEST_INTERIOR_COUNT) == 0 {
                start_interior_walk(e, handler);
            }
        }
    }
    let mut again = true;
    while again {
        again = false;
        if !e.get(this, TES::bRunningCellTests) {
            continue;
        }
        if mode == 9 {
            again = true;
        }
        let mut cell = 0u32;
        let started = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_7d50,
            crate::crt::unplaced_b_g5::clock(e)
        );
        let sign: i32 = e.global(TEST_INPUT_SIGN);
        e.with_stack(0x1c, |e, input| {
            let delta_x: i32 = if sign > 0 { 2 } else { -1 };
            e.mem.set_i32(input.addr() + 4, delta_x);
            e.mem.set_u32(input.addr() + 0x10, 1);
            e.call(IMPORT_SEND_INPUT, &args![1u32, input.addr(), 0x1cu32]);
        });
        let sign: i32 = e.global(TEST_INPUT_SIGN);
        e.set_global(TEST_INPUT_SIGN, sign.wrapping_neg());
        if e.global::<u8>(TEST_ENTER_WORLD_SPACE) != 0 {
            if e.global::<u32>(TEST_WORLD_SPACE_NODE) != 0 {
                let node: u32 = e.global(TEST_WORLD_SPACE_NODE);
                let mut world_space = list_node_item(e, node);
                while world_space != 0 {
                    if !test_name_differs(e, world_space) {
                        let node: u32 = e.global(TEST_WORLD_SPACE_NODE);
                        let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                        e.set_global(TEST_WORLD_SPACE_NODE, next);
                        world_space = if next != 0 {
                            list_node_item(e, next)
                        } else {
                            0
                        };
                    } else {
                        break;
                    }
                }
                if world_space != 0 {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_8200,
                        crate::cell_refs::tes_p2::tes_set_world_space(
                            e,
                            crate::word_as(this),
                            crate::word_as(world_space)
                        )
                    );
                    let current = e.get(this, TES::pWorldSpace).addr();
                    let low_x = world_space_bound_in_cells(e, WORLD_SPACE_MIN_X, current);
                    e.set_global(TEST_CELL_X, low_x);
                    let current = e.get(this, TES::pWorldSpace).addr();
                    let low_y = world_space_bound_in_cells(e, WORLD_SPACE_MIN_Y, current);
                    e.set_global(TEST_CELL_Y, low_y);
                    let current = e.get(this, TES::pWorldSpace).addr();
                    let high_x = world_space_bound_in_cells(e, WORLD_SPACE_MAX_X, current);
                    let current = e.get(this, TES::pWorldSpace).addr();
                    let high_y = world_space_bound_in_cells(e, WORLD_SPACE_MAX_Y, current);
                    let current = e.get(this, TES::pWorldSpace).addr();
                    let name = e.vcall(current, FORM_SLOT_NAME, &args![]).u32();
                    e.call(
                        DEBUG_PRINT,
                        &args![TEST_TEXT_WORLD_SPACE, name, low_x, low_y, high_x, high_y],
                    );
                }
            }
            e.set_global(TEST_ENTER_WORLD_SPACE, 0u8);
        }
        let mut found = false;
        let mut finished = false;
        while !found && e.global::<u8>(TEST_ENTER_WORLD_SPACE) == 0 && !finished {
            if e.global::<u32>(TEST_WORLD_SPACE_NODE) != 0 {
                let world_space = e.get(this, TES::pWorldSpace).addr();
                let (x, y): (i32, i32) = (e.global(TEST_CELL_X), e.global(TEST_CELL_Y));
                cell = e
                    .call(WORLD_SPACE_LOAD_CELL, &args![world_space, x, y])
                    .u32();
                if cell != 0 {
                    typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_4e70,
                        crate::game_update::tes_buffers::add_exterior(e, this.addr(), cell)
                    );
                }
                let next_y = e.global::<i32>(TEST_CELL_Y).wrapping_add(1);
                e.set_global(TEST_CELL_Y, next_y);
                let current = e.get(this, TES::pWorldSpace).addr();
                if next_y > world_space_bound_in_cells(e, WORLD_SPACE_MAX_Y, current) {
                    let current = e.get(this, TES::pWorldSpace).addr();
                    let low_y = world_space_bound_in_cells(e, WORLD_SPACE_MIN_Y, current);
                    e.set_global(TEST_CELL_Y, low_y);
                    let next_x = e.global::<i32>(TEST_CELL_X).wrapping_add(1);
                    e.set_global(TEST_CELL_X, next_x);
                    let current = e.get(this, TES::pWorldSpace).addr();
                    if next_x > world_space_bound_in_cells(e, WORLD_SPACE_MAX_X, current) {
                        let node: u32 = e.global(TEST_WORLD_SPACE_NODE);
                        let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                        e.set_global(TEST_WORLD_SPACE_NODE, next);
                        if next != 0 {
                            e.set_global(TEST_ENTER_WORLD_SPACE, 1u8);
                        }
                    }
                }
            } else {
                if e.global::<u32>(TEST_INTERIOR_INDEX) == 0 {
                    e.call(DEBUG_PRINT, &args![TEST_TEXT_INTERIORS]);
                }
                let index: u32 = e.global(TEST_INTERIOR_INDEX);
                cell = e
                    .call(DATA_HANDLER_GET_INTERIOR, &args![handler, index])
                    .u32();
                e.set_global(TEST_INTERIOR_INDEX, index.wrapping_add(1));
                while cell != 0 {
                    if test_name_differs(e, cell) {
                        break;
                    }
                    let index: u32 = e.global(TEST_INTERIOR_INDEX);
                    cell = e
                        .call(DATA_HANDLER_GET_INTERIOR, &args![handler, index])
                        .u32();
                    e.set_global(TEST_INTERIOR_INDEX, index.wrapping_add(1));
                }
                if cell == 0 {
                    finished = true;
                }
            }
            if cell != 0
                && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, cell))
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_cee0,
                    crate::cell_refs::components::tes_object_cell_get_first_refr(
                        e,
                        crate::word_as(cell)
                    )
                )
                .addr()
                    != 0
            {
                found = true;
            }
        }
        if cell != 0 && found {
            let regions = typed_call!(crate::cell_refs::FAMILY, 0x0054_7110, crate::cell_refs::components::tes_object_cell_get_region_list(e, crate::word_as(cell), true); words cell, 1u32).addr();
            if !e.get(this, TES::pTACRegionFilter).is_null()
                && (regions == 0
                    || !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x005f_65d0,
                        crate::forms::record_values::get_offset(
                            e,
                            crate::word_as(regions + 4),
                            crate::word_as(this.addr() + TES::pTACRegionFilter.off)
                        )
                    ))
                    .bool())
            {
                found = false;
            }
        } else if e.global::<u8>(TEST_ENTER_WORLD_SPACE) != 0 {
            let player: u32 = e.global(PLAYER_CHARACTER);
            let player_world_space = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5d70,
                crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                    e,
                    crate::word_as(player)
                )
            );
            if player_world_space != e.get(this, TES::pWorldSpace).addr() {
                again = true;
            }
        }
        if found {
            test_visit_cell(e, this, cell, started);
        }
        if e.global::<u32>(TEST_INTERIOR_INDEX) >= e.global::<u32>(TEST_INTERIOR_COUNT) {
            e.set_global(TEST_INTERIOR_COUNT, 0u32);
            e.set(this, TES::bRunningCellTests, false);
            typed_call!(crate::cell_refs::FAMILY, 0x0043_b2b0, crate::cell_refs::methods::message_handler_inc_disable_warning_count(e, 0u8); words 0u32);
            e.set(this, TES::pTACRegionFilter, Ptr::new(0));
        }
    }
}

/// What `TestAllCells` does to begin walking the interior cells.
fn start_interior_walk(e: &mut Engine, handler: u32) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_19b0,
        crate::forms::data_handler::fn_004619b0(e, crate::word_as(handler))
    );
    let count = typed_call!(
        crate::forms::FAMILY,
        0x0046_1960,
        crate::forms::lifecycle::tesdatahandler_query_cell_array_count(e, crate::word_as(handler))
    );
    e.set_global(TEST_INTERIOR_COUNT, count);
    e.set_global(TEST_INTERIOR_INDEX, 0u32);
}

/// The part of `TestAllCells` that runs for one chosen `cell`.
fn test_visit_cell(e: &mut Engine, this: Ptr<TES>, cell: u32, started: u32) {
    let ten: f32 = e.global(TEST_FLOAT_TEN);
    e.call(TIME_OBJECT_ADVANCE, &args![CALENDAR, ten]);
    let position = e.mem.alloc(12);
    for word in 0..3u32 {
        let value: u32 = e.global(NI_POINT3_ZERO + 4 * word);
        e.mem.set_u32(position + 4 * word, value);
    }
    let interior = typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
    );
    if !interior {
        let half_cell: f64 = e.global(TEST_DOUBLE_HALF_CELL);
        let y_corner = typed_call!(
            crate::game_update::FAMILY,
            0x0054_4c60,
            crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
        )
        .wrapping_shl(12);
        let y = (x87_step(y_corner as f64) + half_cell).single();
        let x_corner = typed_call!(
            crate::game_update::FAMILY,
            0x0054_4c30,
            crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
        )
        .wrapping_shl(12);
        let x = (x87_step(x_corner as f64) + half_cell).single();
        let scratch = e.mem.alloc(12);
        let made = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, scratch, x, y, 0.0f32)
        );
        for word in 0..3u32 {
            let value = e.mem.u32(made + 4 * word);
            e.mem.set_u32(position + 4 * word, value);
        }
        e.mem.free(scratch);
    }
    if interior {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_0340,
            crate::cell_refs::cell_file::load_all_temp_data(e, crate::word_as(cell))
        );
        let rotation = e.mem.alloc(12);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_cfd0,
            crate::cell_refs::scene_effects::tes_object_cell_get_coc_placement_info(
                e,
                crate::word_as(cell),
                crate::word_as(position),
                crate::word_as(rotation)
            )
        );
        typed_call!(
            FAMILY,
            0x0045_3dc0,
            fn_00453dc0(e, this, Ptr::new(cell), Ptr::new(position))
        );
        e.mem.free(rotation);
    } else {
        let height = e.mem.alloc(4);
        if typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(this))
        ) != 0
        {
            typed_call!(
                FAMILY,
                0x0045_4450,
                fn_00454450(e, this, Ptr::new(position))
            );
        } else {
            typed_call!(
                FAMILY,
                0x0045_2580,
                tes_update_current_grid_cell(e, this, Ptr::new(position), 0)
            );
        }
        let land = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6fb0,
            crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                e,
                crate::word_as(cell)
            )
        )
        .addr();
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_f180,
            crate::cell_refs::world_terrain::get_land_height(
                e,
                crate::word_as(land),
                crate::word_as(position),
                crate::word_as(height)
            )
        ));
        let value = e.mem.f32(height);
        let zero: f64 = e.global(TEST_DOUBLE_ZERO);
        if value as f64 >= zero {
            e.mem.set_f32(position + 8, value);
        }
        e.mem.free(height);
    }
    let size = 0x34u32;
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr();
    let request = if block != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0045_6540,
            crate::forms::unplaced_members::construct_record(e, crate::word_as(block))
        )
    } else {
        0
    };
    for word in 0..3u32 {
        let value = e.mem.u32(position + 4 * word);
        e.mem.set_u32(request + 8 + 4 * word, value);
    }
    let player: u32 = e.global(PLAYER_CHARACTER);
    let rotation = typed_call!(
        crate::extra_data::FAMILY,
        0x0043_0830,
        crate::extra_data::objects::angles_of(e, crate::word_as(player))
    );
    for word in 0..3u32 {
        let value = e.mem.u32(rotation + 4 * word);
        e.mem.set_u32(request + 0x14 + 4 * word, value);
    }
    e.mem.set_u8(request + 0x20, 1);
    if typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
    ) {
        e.mem.set_u32(request + 4, cell);
    } else {
        let world_space = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ddd0,
            crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
        );
        e.mem.set_u32(request, world_space);
    }
    let player: u32 = e.global(PLAYER_CHARACTER);
    typed_call!(
        crate::ai::FAMILY,
        0x0093_be30,
        crate::ai::operations::player_character_request_position_player(
            e,
            crate::word_as(player),
            crate::word_as(request)
        )
    );
    let player: u32 = e.global(PLAYER_CHARACTER);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_bea0,
        crate::ai::player_character::player_character_handle_position_player_request(
            e,
            crate::word_as(player)
        )
    );
    let io_manager: u32 = e.global(IO_MANAGER);
    engine_core::typed_call!(
        crate::io_tasks::FAMILY,
        0x0045_6520,
        crate::io_tasks::io_manager_load_queued_priority(e, crate::word_as(io_manager))
    );
    let finished = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_7d50,
        crate::crt::unplaced_b_g5::clock(e)
    );
    let thousand: f64 = e.global(TEST_DOUBLE_THOUSAND);
    let elapsed = (x87_step(finished.wrapping_sub(started) as i32 as f64) / thousand).single();
    let scope = e.mem.alloc(12);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0087_8160,
        crate::main_unit::misc_018::fn_00878160(e, crate::word_as(scope), 1u8, 1u8, 1u8)
    );
    let tes = tes_singleton(e);
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_39a0,
        crate::game_update::tes_helpers::reset(e, crate::word_as(tes), 1u8, 0u8)
    );
    let released = e.mem.u8(scope + 5);
    typed_call!(
        crate::save::FAMILY,
        0x0087_8250,
        crate::save::memory::memory_level_manager_free_released_objects(
            e,
            crate::word_as(released)
        )
    );
    typed_call!(
        crate::main_unit::FAMILY,
        0x0087_8200,
        crate::main_unit::misc_018::fn_00878200(e, crate::word_as(scope))
    );
    e.mem.free(scope);
    if e.global::<u8>(TEST_LOGGING) != 0 {
        test_print_cell(e, cell, elapsed);
    }
    let callback = e.get(this, TES::pfnTACCallbackFunc).addr();
    if callback != 0 {
        let data = e.get(this, TES::pTACCallbackData).addr();
        e.call(callback, &args![cell, data]);
    }
    let mode: u32 = e.global(TEST_MODE);
    if mode == 4 || mode == 5 {
        let save_load: u32 = e.global(SAVE_LOAD_GAME);
        let mode: u32 = e.global(TEST_MODE);
        typed_call!(
            crate::forms::FAMILY,
            0x0086_1f20,
            crate::forms::save_diagnostics::test_all_cells(e, Ptr::new(save_load), mode)
        );
    }
    e.mem.free(position);
}

/// The logging block of `TestAllCells`.
fn test_print_cell(e: &mut Engine, cell: u32, elapsed: f32) {
    let total_time = e.mem.alloc(4);
    let second_value = e.mem.alloc(4);
    let m_number = e.mem.alloc(12);
    e.mem.set_f32(total_time, 0.0);
    e.mem.set_u32(second_value, 0);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(m_number))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_8bb0,
        crate::forms::run_004a8b00::fn_004a8bb0(
            e,
            crate::word_as(total_time),
            crate::word_as(second_value),
            crate::word_as(1u32),
            crate::word_as(1u32)
        )
    );
    let second_word = e.mem.u32(second_value);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_9120,
        crate::forms::scene_info::build_m_number_string(
            e,
            crate::word_as(second_word),
            crate::word_as(m_number),
            crate::word_as(0u32)
        )
    );
    let mut portals = false;
    let holder = typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f20,
        crate::dispatch::methods::address_of_offset(e, crate::word_as(cell))
    );
    if holder != 0 {
        let field = typed_call!(
            crate::scene::FAMILY,
            0x0089_1170,
            crate::scene::frame::member_at_20(e, crate::word_as(holder))
        );
        if !typed_call!(
            crate::scene::FAMILY,
            0x0076_b610,
            crate::scene::helpers::word_8_is_zero(e, crate::word_as(field))
        ) {
            portals = true;
        }
    }
    let mut texture_total = 0u32;
    let mut texture = typed_call!(
        crate::game_update::FAMILY,
        0x0045_6510,
        crate::game_update::tes_helpers::dump_word(e)
    );
    while texture != 0 {
        if crate::forms::unplaced_a_005::read_word_24(e, texture) != 0 {
            let size = e.call(DEBUG_PRINT, &args![texture]).u32();
            texture_total = texture_total.wrapping_add(size);
        }
        texture = typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(texture))
        );
    }
    let texture_megabytes = texture_total >> 20;
    let actors = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_bc50,
        crate::ai::process_tasks::query_level_begin(e, crate::word_as(PROCESS_LISTS))
    );
    let total_time_value = e.mem.f32(total_time) as f64;
    let elapsed = elapsed as f64;
    if typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
    ) {
        let lights = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_bb90,
            crate::cell_refs::reference_updates::tesobjectcell_query_form_type_1e(
                e,
                crate::word_as(cell)
            )
        );
        let m_number_text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, m_number));
        let name = e.vcall(cell, FORM_SLOT_NAME, &args![]).u32();
        e.call(
            DEBUG_PRINT,
            &args![
                TEST_TEXT_INTERIOR_LINE,
                name,
                m_number_text,
                total_time_value,
                elapsed,
                lights,
                portals_text(portals),
                texture_megabytes,
                actors
            ],
        );
        let lights = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_bb90,
            crate::cell_refs::reference_updates::tesobjectcell_query_form_type_1e(
                e,
                crate::word_as(cell)
            )
        );
        let m_number_text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, m_number));
        let name = e.vcall(cell, FORM_SLOT_NAME, &args![]).u32();
        let output_file: u32 = e.global(TEST_OUTPUT_FILE);
        e.call(
            MESSAGE_HANDLER_OUTPUT,
            &args![
                output_file,
                TEST_TEXT_INTERIOR_ROW,
                name,
                m_number_text,
                total_time_value,
                elapsed,
                lights,
                portals_text(portals),
                texture_megabytes,
                actors
            ],
        );
    } else {
        let count = e.global::<u32>(TEST_EXTERIOR_COUNT).wrapping_add(1);
        e.set_global(TEST_EXTERIOR_COUNT, count);
        for to_file in [false, true] {
            let m_number_text =
                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, m_number));
            let y = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::game_update::FAMILY,
                0x0054_4c60,
                crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
            ))
            .u32();
            let x = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::game_update::FAMILY,
                0x0054_4c30,
                crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
            ))
            .u32();
            let name = e.vcall(cell, FORM_SLOT_NAME, &args![]).u32();
            if !to_file {
                e.call(
                    DEBUG_PRINT,
                    &args![
                        TEST_TEXT_EXTERIOR_LINE,
                        name,
                        x,
                        y,
                        m_number_text,
                        total_time_value,
                        elapsed,
                        portals_text(portals),
                        texture_megabytes,
                        actors
                    ],
                );
            } else {
                let output_file: u32 = e.global(TEST_OUTPUT_FILE);
                e.call(
                    MESSAGE_HANDLER_OUTPUT,
                    &args![
                        output_file,
                        TEST_TEXT_EXTERIOR_ROW,
                        name,
                        x,
                        y,
                        m_number_text,
                        total_time_value,
                        elapsed,
                        portals_text(portals),
                        texture_megabytes,
                        actors
                    ],
                );
            }
        }
    }
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(m_number))
    );
    e.mem.free(m_number);
    e.mem.free(second_value);
    e.mem.free(total_time);
}

// Typed from 00456670
/// `TES::GetFaceCount` (Xbox PDB): the number of faces under `node`.
pub fn tes_get_face_count(e: &mut Engine, _this: Ptr<TES>, node: Ptr, all: u8) -> i32 {
    if node.is_null() {
        return 0;
    }
    let mut total = 0i32;
    let mut index = 0u32;
    while index
        < u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b480,
            crate::dispatch::scene::child_count(e, crate::word_as(node))
        ))
    {
        let child = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(index))
        )
        .addr();
        e.with_stack(4, |e, holder| {
            typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(holder),
                    crate::word_as(child)
                )
            );
            if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) != 0 {
                let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                if e.vcall(object, 0xc, &args![]).u32() != 0 {
                    let inner = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder))
                        .into_ret();
                    let faces = typed_call!(
                        FAMILY,
                        0x0045_6670,
                        tes_get_face_count(e, _this, Ptr::new(inner.u32()), all)
                    );
                    total = total.wrapping_add(faces);
                } else {
                    let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                    if e.vcall(object, 0x1c, &args![]).u32() != 0 {
                        let geometry =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                        if all != 0
                            || !typed_call!(
                                crate::forms::FAMILY,
                                0x0045_6610,
                                crate::forms::unplaced_members::flag_bit_0(
                                    e,
                                    crate::word_as(geometry)
                                )
                            )
                        {
                            let faces = typed_call!(
                                crate::game_update::FAMILY,
                                0x0045_67b0,
                                crate::game_update::tes_cells::geometry_face_count(e, geometry)
                            );
                            total = total.wrapping_add(faces as i32);
                        }
                    }
                }
            }
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(holder))
            );
        });
        index += 1;
    }
    total
}

// Typed from 00456800
/// `TES::RemoveTextureImage` (Xbox PDB): looks the texture `name` up in the palette and removes
/// it when only the palette and at most `extra_references` other holders keep it.
pub fn tes_remove_texture_image(
    e: &mut Engine,
    _this: Ptr<TES>,
    name: Ptr,
    extra_references: u32,
) -> bool {
    e.with_stack(4, |e, holder| {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(holder),
                engine_core::Ptr::new(0)
            )
        );
        typed_call!(
            crate::render::FAMILY,
            0x00a6_1b90,
            crate::render::texture_palette::get_texture_by_path(
                e,
                crate::word_as(name),
                crate::word_as(holder)
            )
        );
        let mut removed = false;
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) != 0 {
            let texture = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, texture));
            if count <= extra_references.wrapping_add(2) {
                let texture = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                typed_call!(
                    crate::render::FAMILY,
                    0x00a6_1f30,
                    crate::render::texture_palette::remove_texture(e, crate::word_as(texture))
                );
                removed = true;
            }
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(holder))
        );
        removed
    })
}

// Typed from 004568c0
/// `TES::CreateTextureImage` (Xbox PDB): makes the `NiPointer` at `out` hold the texture file
/// `name`, from the palette or a new source texture.
pub fn tes_create_texture_image(
    e: &mut Engine,
    _this: Ptr<TES>,
    name: Ptr,
    out: Ptr,
    quiet: u8,
    alternate: u8,
) {
    let mut mode = 0u32;
    let mut flags = 0xffffu32;
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(out), engine_core::Ptr::new(0))
    );
    typed_call!(
        crate::render::FAMILY,
        0x00a6_1b90,
        crate::render::texture_palette::get_texture_by_path(
            e,
            crate::word_as(name),
            crate::word_as(out)
        )
    );
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, out)) != 0 {
        return;
    }
    e.with_stack(4, |e, holder| {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(holder),
                engine_core::Ptr::new(0)
            )
        );
        if alternate != 0 {
            mode = 6;
            flags = 2;
        }
        let found = typed_call!(
            crate::game_update::FAMILY,
            0x0045_6a20,
            crate::game_update::tes_helpers::file_finder_exist(
                e,
                crate::word_as(name),
                0u32,
                crate::word_as(mode),
                crate::word_as(flags)
            )
        );
        if found == 0 && quiet != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(holder))
            );
            return;
        }
        e.with_stack(4, |e, fixed_string| {
            let string = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_8170,
                crate::cell_refs::methods::fixed_string_construct(
                    e,
                    crate::word_as(fixed_string),
                    crate::word_as(name)
                )
            )
            .addr();
            let texture = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_fd70, crate::nimain::source_texture::create(e, crate::word_as(string), crate::word_as(0x011a_9598u32), crate::word_as(1u32), crate::word_as(0u32)); registers string, 0x011a_9598u32, 1u32, 0u32)
                .u32();
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(out),
                    crate::word_as(texture)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_81b0,
                crate::cell_refs::operations::fixed_string_destruct(
                    e,
                    crate::word_as(fixed_string)
                )
            );
        });
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, out)) != 0 {
            let texture = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, out));
            typed_call!(
                crate::render::FAMILY,
                0x00a6_1c50,
                crate::render::texture_palette::set_texture(e, crate::word_as(texture), 0u32)
            );
        } else if quiet == 0 {
            e.call(DEBUG_PRINT, &args![0x0101_7ca8u32, name]);
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(holder))
        );
    });
}

// Typed from 00457070
/// `TES::GetCurrentCell` (Xbox PDB): the loaded interior cell; without one, the centre cell of
/// the grid, or null while either grid coordinate is `0x7fffffff`.
pub fn tes_get_current_cell(e: &mut Engine, this: Ptr<TES>) -> u32 {
    if typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(this))
    ) != 0
    {
        return typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(this))
        );
    }
    if e.get(this, TES::iCurrentGridX) == 0x7fff_ffff
        || e.get(this, TES::iCurrentGridY) == 0x7fff_ffff
    {
        return 0;
    }
    let x = e.get(this, TES::iCurrentGridX);
    let y = e.get(this, TES::iCurrentGridY);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_1900,
        crate::cell_refs::components::tes_query_grid_cell_array_get(
            e,
            crate::word_as(this),
            crate::word_as(x),
            crate::word_as(y)
        )
    )
}

// Typed from 004570d0
/// Asks the cells of the loaded area (`00553bf0(cell, a, b, c, d)`): the interior cell alone, or
/// every non-empty cell of the grid. True when any answered true.
pub fn fn_004570d0(
    e: &mut Engine,
    this: Ptr<TES>,
    target: Ptr,
    second: u32,
    third: u32,
    fourth: f32,
) -> u8 {
    let mut result = 0;
    if target.is_null() {
        return 0;
    }
    let tes = tes_singleton(e);
    if typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(tes))
    ) != 0
    {
        let interior = typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(tes))
        );
        return typed_call!(crate::cell_refs::FAMILY, 0x0055_3bf0, crate::cell_refs::reference_updates::tesobjectcell_test_cell_reference_nodes(e, crate::word_as(interior), crate::word_as(target), crate::word_as(second), crate::word_as(third), crate::word_as(fourth)); registers interior, target, second, third, fourth)
            .u8();
    }
    let mut x = 0u32;
    while x < setting_uint(e, SETTING_GRIDS_TO_LOAD) {
        let mut y = 0u32;
        while y < setting_uint(e, SETTING_GRIDS_TO_LOAD) {
            let grid_cells = e.get(this, TES::pGridCellA);
            let slot = typed_call!(
                crate::multibound::FAMILY,
                0x004b_a490,
                crate::multibound::getters::grid_cell(
                    e,
                    crate::word_as(grid_cells),
                    crate::word_as(x),
                    crate::word_as(y)
                )
            );
            let cell = e.mem.u32(slot);
            if cell != 0
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_3bf0,
                    crate::cell_refs::reference_updates::tesobjectcell_test_cell_reference_nodes(
                        e,
                        crate::word_as(cell),
                        crate::word_as(target),
                        crate::word_as(second),
                        crate::word_as(third),
                        crate::word_as(fourth)
                    )
                )
            {
                result = 1;
            }
            y += 1;
        }
        x += 1;
    }
    result
}

// Typed from 004571c0
/// Like `004570d0` with one more byte argument and `00553d00` on the cells, after a preparation
/// of `target`.
pub fn fn_004571c0(
    e: &mut Engine,
    this: Ptr<TES>,
    target: Ptr,
    second: u32,
    third: u32,
    fourth: f32,
    flag: u8,
) -> bool {
    let mut result = false;
    if target.is_null() || flag == 0 {
        return false;
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0070_5fc0,
        crate::interface::interface_ranges::fn_00705fc0(e, crate::word_as(target), 0u32)
    );
    typed_call!(
        crate::collision::FAMILY,
        0x00e9_8e20,
        crate::collision::pick_results::pick_objects(
            e,
            crate::word_as(target),
            NI_POINT3_ZERO,
            NI_POINT3_ZERO,
            false,
        );
        words target, NI_POINT3_ZERO, NI_POINT3_ZERO, 0u32
    );
    let tes = tes_singleton(e);
    if typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(tes))
    ) != 0
    {
        let interior = typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(tes))
        );
        return engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_3d00,
            crate::cell_refs::cell_state::ray_test_children(
                e,
                crate::word_as(interior),
                crate::word_as(target),
                crate::word_as(second),
                crate::word_as(third),
                crate::word_as(fourth),
                crate::word_as(flag)
            )
        ; words interior, target, second, third, fourth, flag))
        .bool();
    }
    let mut x = 0u32;
    while x < setting_uint(e, SETTING_GRIDS_TO_LOAD) {
        let mut y = 0u32;
        while y < setting_uint(e, SETTING_GRIDS_TO_LOAD) {
            let grid_cells = e.get(this, TES::pGridCellA);
            let slot = typed_call!(
                crate::multibound::FAMILY,
                0x004b_a490,
                crate::multibound::getters::grid_cell(
                    e,
                    crate::word_as(grid_cells),
                    crate::word_as(x),
                    crate::word_as(y)
                )
            );
            let cell = e.mem.u32(slot);
            if cell != 0
                && engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00553d00, crate::cell_refs::cell_state::ray_test_children(e, crate::word_as(cell), crate::word_as(target), crate::word_as(second), crate::word_as(third), crate::word_as(fourth), crate::word_as(flag)); registers cell, target, second, third, fourth, flag)
                .bool()
            {
                result = true;
            }
            y += 1;
        }
        x += 1;
    }
    result
}

/// The rounding fix of the position code: `rounded` (from `00406d90`) is moved one down when it
/// is a multiple of 4096 and the exact `value` is below it.
fn adjust_rounded_position(rounded: i32, value: f32) -> i32 {
    let mut remainder = (rounded as u32) & 0x8000_0fff;
    if (remainder as i32) < 0 {
        remainder = (remainder.wrapping_sub(1) | 0xffff_f000).wrapping_add(1);
    }
    if remainder == 0 && (value as f64) < rounded as f64 {
        rounded.wrapping_sub(1)
    } else {
        rounded
    }
}

/// The adjusted x and y of the position `pos` (two floats), both rounded before either is
/// adjusted.
fn rounded_position(e: &mut Engine, pos: Ptr) -> (i32, i32) {
    let x_value = e.mem.f32(pos.addr());
    let rounded_x = typed_call!(
        crate::crt::FAMILY,
        0x0040_6d90,
        crate::crt::game_wrappers::round_to_int(e, crate::word_as(x_value))
    );
    let y_value = e.mem.f32(pos.addr() + 4);
    let rounded_y = typed_call!(
        crate::crt::FAMILY,
        0x0040_6d90,
        crate::crt::game_wrappers::round_to_int(e, crate::word_as(y_value))
    );
    let x_value = e.mem.f32(pos.addr());
    let y_value = e.mem.f32(pos.addr() + 4);
    (
        adjust_rounded_position(rounded_x, x_value),
        adjust_rounded_position(rounded_y, y_value),
    )
}

/// The loaded cell under the position `pos` (two floats), or 0.
fn loaded_cell_at(e: &mut Engine, this: Ptr<TES>, pos: Ptr) -> u32 {
    let (x, y) = rounded_position(e, pos);
    let cell = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_1900,
        crate::cell_refs::components::tes_query_grid_cell_array_get(
            e,
            crate::word_as(this),
            crate::word_as(x >> 12),
            crate::word_as(y >> 12)
        )
    );
    let tes = tes_singleton(e);
    if cell != 0
        && typed_call!(
            FAMILY,
            0x0045_11e0,
            super::attach::is_cell_loaded(e, tes, cell, 0)
        )
    {
        cell
    } else {
        0
    }
}

// Typed from 004572e0
/// The land height at `pos` (two floats): `*out` is the "no height" float, and a loaded cell's
/// land answers the height.
pub fn fn_004572e0(e: &mut Engine, this: Ptr<TES>, pos: Ptr, out: Ptr) -> bool {
    let (x, y) = rounded_position(e, pos);
    let no_height: f32 = e.global(0x0101_7824);
    e.mem.set_f32(out.addr(), no_height);
    let cell = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_1900,
        crate::cell_refs::components::tes_query_grid_cell_array_get(
            e,
            crate::word_as(this),
            crate::word_as(x >> 12),
            crate::word_as(y >> 12)
        )
    );
    let tes = tes_singleton(e);
    if cell != 0
        && typed_call!(
            FAMILY,
            0x0045_11e0,
            super::attach::is_cell_loaded(e, tes, cell, 0)
        )
    {
        let land = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6fb0,
            crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                e,
                crate::word_as(cell)
            )
        )
        .addr();
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_f180,
            crate::cell_refs::world_terrain::get_land_height(
                e,
                crate::word_as(land),
                crate::word_as(pos),
                crate::word_as(out)
            )
        ))
        .bool()
    } else {
        false
    }
}

// Typed from 004573f0
/// Like `004572e0` for another `TESObjectLAND` query (`0053d2e0(land, pos, out, third)`).
pub fn fn_004573f0(e: &mut Engine, this: Ptr<TES>, pos: Ptr, out: Ptr, third: u32) -> bool {
    let (x, y) = rounded_position(e, pos);
    for word in 0..3u32 {
        let value: u32 = e.global(NI_POINT3_ZERO + 4 * word);
        e.mem.set_u32(out.addr() + 4 * word, value);
    }
    e.mem.set_f32(out.addr() + 8, 1.0);
    let cell = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_1900,
        crate::cell_refs::components::tes_query_grid_cell_array_get(
            e,
            crate::word_as(this),
            crate::word_as(x >> 12),
            crate::word_as(y >> 12)
        )
    );
    let tes = tes_singleton(e);
    if cell != 0
        && typed_call!(
            FAMILY,
            0x0045_11e0,
            super::attach::is_cell_loaded(e, tes, cell, 0)
        )
    {
        let land = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6fb0,
            crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                e,
                crate::word_as(cell)
            )
        )
        .addr();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_d2e0,
            crate::cell_refs::reference_updates::tesland_test_coord_data_size(
                e,
                crate::word_as(land),
                crate::word_as(pos),
                crate::word_as(out),
                crate::word_as(third)
            )
        )
    } else {
        false
    }
}

// Typed from 00457520
/// Like `004572e0` for a `TESObjectLAND` query with one output (`0053f570(land, pos, out)`).
pub fn fn_00457520(e: &mut Engine, this: Ptr<TES>, pos: Ptr, third: u32) -> u8 {
    let cell = loaded_cell_at(e, this, pos);
    if cell != 0 {
        let land = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6fb0,
            crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                e,
                crate::word_as(cell)
            )
        )
        .addr();
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_f570,
            crate::cell_refs::world_terrain::vertex_colour_at_position(
                e,
                crate::word_as(land),
                crate::word_as(pos),
                crate::word_as(third)
            )
        ))
        .u8()
    } else {
        0
    }
}

// Typed from 00457620
pub fn fn_00457620(e: &mut Engine, this: Ptr<TES>, pos: Ptr) -> u32 {
    let cell = loaded_cell_at(e, this, pos);
    if cell != 0 {
        let land = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6fb0,
            crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                e,
                crate::word_as(cell)
            )
        )
        .addr();
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_f0e0,
            crate::cell_refs::world_terrain::mesh_at_position(
                e,
                crate::word_as(land),
                crate::word_as(pos)
            )
        ))
        .u32()
    } else {
        0
    }
}

// Typed from 00457720
/// The land query `0053a5e0` at `pos` (two floats), cached by the x of its 128-unit column.
pub fn fn_00457720(e: &mut Engine, this: Ptr<TES>, pos: Ptr) -> u32 {
    let mut result = 0u32;
    let (x, y) = rounded_position(e, pos);
    let column_x = rounded_down_to_128(x);
    let column_y = rounded_down_to_128(y);
    if column_x == e.global::<i32>(CACHED_LAND_COLUMN_X) {
        result = e.global(CACHED_LAND_ANSWER);
    } else {
        let cell = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_1900,
            crate::cell_refs::components::tes_query_grid_cell_array_get(
                e,
                crate::word_as(this),
                crate::word_as(x >> 12),
                crate::word_as(y >> 12)
            )
        );
        if cell != 0 {
            let land = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6fb0,
                crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                    e,
                    crate::word_as(cell)
                )
            )
            .addr();
            result = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_a5e0,
                crate::cell_refs::world_terrain::texture_at_position(
                    e,
                    crate::word_as(land),
                    crate::word_as(pos)
                )
            ))
            .u32();
            if result != 0 {
                e.set_global(CACHED_LAND_ANSWER, result);
                e.set_global(CACHED_LAND_COLUMN_X, column_x);
                e.set_global(CACHED_LAND_COLUMN_Y, column_y);
            }
        }
    }
    result
}

/// `value` minus its remainder by 128 (the remainder has the sign of the value).
fn rounded_down_to_128(value: i32) -> i32 {
    let mut remainder = (value as u32) & 0x8000_007f;
    if (remainder as i32) < 0 {
        remainder = (remainder.wrapping_sub(1) | 0xffff_ff80).wrapping_add(1);
    }
    value.wrapping_sub(remainder as i32)
}

// Typed from 00457880
pub fn fn_00457880(e: &mut Engine, this: Ptr<TES>, pos: Ptr) -> u32 {
    let mut result = 2u32;
    let found = typed_call!(FAMILY, 0x0045_7720, fn_00457720(e, this, pos));
    if found != 0 {
        result = typed_call!(
            crate::forms::FAMILY,
            0x0054_1570,
            crate::forms::fallout_shared::byte_1c(e, crate::word_as(found))
        );
    }
    result
}

// Typed from 004578c0
/// `this -= other` on three floats (a `NiPoint3`); returns `this`.
pub fn fn_004578c0(e: &mut Engine, this: Ptr<NiPoint3>, other: Ptr<NiPoint3>) -> Ptr<NiPoint3> {
    let x = e.get(this, NiPoint3::x) as f64 - e.get(other, NiPoint3::x) as f64;
    e.set(this, NiPoint3::x, native::to_float(x));
    let y = e.get(this, NiPoint3::y) as f64 - e.get(other, NiPoint3::y) as f64;
    e.set(this, NiPoint3::y, native::to_float(y));
    let z = e.get(this, NiPoint3::z) as f64 - e.get(other, NiPoint3::z) as f64;
    e.set(this, NiPoint3::z, native::to_float(z));
    this
}

// Typed from 00457910
/// `NiPoint3::UnitizeGetLength` (Xbox PDB): scales `this` to length 1 and returns its old length.
pub fn ni_point3_unitize_get_length(e: &mut Engine, this: Ptr<NiPoint3>) -> f32 {
    use engine_core::x87::{x87_div, x87_load32, x87_m32, x87_mul, x87_store32};
    const THRESHOLD: u32 = 0x0101_7cf8;
    let length = typed_call!(
        crate::pathing::FAMILY,
        0x0045_7990,
        crate::pathing::point::length(e, crate::word_as(this))
    );
    let threshold: f64 = e.global(THRESHOLD);
    if f64::from(length) > threshold {
        let inverse = x87_store32(x87_div(1.0, x87_load32(length.to_bits())));
        for axis in [NiPoint3::x, NiPoint3::y, NiPoint3::z] {
            let value = x87_load32(e.get(this, axis).to_bits());
            let scaled = x87_store32(x87_mul(value, x87_m32(inverse)));
            e.set(this, axis, f32::from_bits(scaled));
        }
        length
    } else {
        e.set(this, NiPoint3::x, 0.0);
        e.set(this, NiPoint3::y, 0.0);
        e.set(this, NiPoint3::z, 0.0);
        0.0
    }
}
