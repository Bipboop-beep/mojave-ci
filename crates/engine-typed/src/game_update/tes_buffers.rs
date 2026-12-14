//! TES interior and exterior cell buffers.

use super::tes_helpers::{
    current_interior, setting_address, setting_word, DATA_HANDLER, LISTED_CELLS_SETTING,
    LOADED_CELLS_SETTING, TES_CELLS_38, TES_CELLS_3C, UNLOAD_CELL,
};
use super::{cell_frame, cells, frame, tes_cells, tes_settings, FAMILY, GRIDS_TO_LOAD};
use crate::{cell_refs, crt, distant_terrain, multibound};
use engine_core::typed::leaf;
use engine_core::{typed_call, Engine, Ptr};

const GRID_X: u32 = 0x24;
const GRID_Y: u32 = 0x28;
const QUEUED_X: u32 = 0x2c;
const QUEUED_Y: u32 = 0x30;
const SLOT: u32 = 4;

struct Buffer {
    field: u32,
    capacity: u32,
}

const INTERIOR: Buffer = Buffer {
    field: TES_CELLS_38,
    capacity: LISTED_CELLS_SETTING,
};
const EXTERIOR: Buffer = Buffer {
    field: TES_CELLS_3C,
    capacity: LOADED_CELLS_SETTING,
};

impl Buffer {
    fn len(&self, e: &mut Engine) -> u32 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_03f0,
            crate::cell_refs::methods::tes_query_setting_value_address_int(
                e,
                crate::word_as(self.capacity)
            )
        )
    }

    fn slot(&self, e: &Engine, tes: u32, index: u32) -> u32 {
        let base = e.mem.u32(tes.wrapping_add(self.field));
        base.wrapping_add(index.wrapping_mul(SLOT))
    }

    fn read(&self, e: &Engine, tes: u32, index: u32) -> u32 {
        e.mem.u32(self.slot(e, tes, index))
    }

    fn write(&self, e: &mut Engine, tes: u32, index: u32, cell: u32) {
        let slot = self.slot(e, tes, index);
        e.mem.set_u32(slot, cell);
    }

    fn find(&self, e: &mut Engine, tes: u32, cell: u32) -> Option<u32> {
        let mut i = 0;
        while i < self.len(e) {
            if self.read(e, tes, i) == cell {
                return Some(i);
            }
            i += 1;
        }
        None
    }
}

fn unload(e: &mut Engine, cell: u32) {
    let handler = e.global::<u32>(DATA_HANDLER);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        UNLOAD_CELL,
        crate::forms::plugin_loading::unload_cell(e, crate::word_as(handler), crate::word_as(cell))
    );
}

fn grid_area(e: &mut Engine) -> u32 {
    let first = setting_address(e, GRIDS_TO_LOAD);
    let second = setting_address(e, GRIDS_TO_LOAD);
    e.mem.u32(first).wrapping_mul(e.mem.u32(second))
}

fn origin(e: &mut Engine, tes: u32, axis: u32) -> i32 {
    let half = setting_word(e, GRIDS_TO_LOAD) >> 1;
    e.mem.i32(tes.wrapping_add(axis)).wrapping_sub(half as i32)
}

// Typed from 00452ed0
pub fn all_cells_in_grid_loaded(e: &mut Engine, tes: u32) -> bool {
    if tes_settings::world_space(e) == 0 {
        return false;
    }
    let left = origin(e, tes, GRID_X);
    let bottom = origin(e, tes, GRID_Y);
    let mut x = 0;
    while x < setting_word(e, GRIDS_TO_LOAD) {
        let mut y = 0;
        while y < setting_word(e, GRIDS_TO_LOAD) {
            let grid = super::tes_helpers::tes_grid(e, tes);
            let slot = super::grid_slot(e, grid, x, y);
            if slot != 0 {
                let mut cell = e.mem.u32(slot);
                if cell == 0 {
                    let world = tes_settings::world_space(e);
                    let gx = left.wrapping_add(x as i32);
                    let gy = bottom.wrapping_add(y as i32);
                    cell = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        tes_settings::WORLD_SPACE_CELL_AT_COORDINATES,
                        crate::cell_refs::world_terrain::get_cell_from_cell_coord(
                            e,
                            crate::word_as(world),
                            crate::word_as(gx),
                            crate::word_as(gy)
                        )
                    ))
                    .u32();
                }
                if cell == 0 || !typed_call!(FAMILY, 0x0045_4e20, contains_exterior(e, tes, cell)) {
                    return false;
                }
            }
            y += 1;
        }
        x += 1;
    }
    true
}

// Typed from 00453490
pub fn contains(e: &mut Engine, tes: u32, cell: u32) -> u8 {
    if cell == 0 {
        return 0;
    }
    u8::from(
        if typed_call!(FAMILY, 0x0042_5fd0, frame::cell_is_interior(e, cell)) {
            typed_call!(FAMILY, 0x0045_4bd0, contains_interior(e, tes, cell))
        } else {
            typed_call!(FAMILY, 0x0045_4e20, contains_exterior(e, tes, cell))
        },
    )
}

// Typed from 00454b90
pub fn add_to_buffer(e: &mut Engine, tes: u32, cell: u32) {
    if cell == 0 {
        return;
    }
    if typed_call!(FAMILY, 0x0042_5fd0, frame::cell_is_interior(e, cell)) {
        typed_call!(FAMILY, 0x0045_4c20, add_interior(e, tes, cell));
    } else {
        typed_call!(FAMILY, 0x0045_4e70, add_exterior(e, tes, cell));
    }
}

// Typed from 00454bd0
pub fn contains_interior(e: &mut Engine, tes: u32, cell: u32) -> bool {
    INTERIOR.find(e, tes, cell).is_some()
}

// Typed from 00454c20
pub fn add_interior(e: &mut Engine, tes: u32, cell: u32) {
    let found = typed_call!(FAMILY, 0x0045_4bd0, contains_interior(e, tes, cell));
    let end = if found {
        let Some(at) = INTERIOR.find(e, tes, cell) else {
            return;
        };
        at
    } else {
        let last = INTERIOR.len(e).wrapping_sub(1) as i32;
        if last < 0 {
            INTERIOR.write(e, tes, 0, cell);
            return;
        }
        let last = last as u32;
        if INTERIOR.read(e, tes, last) != 0 {
            let victim = INTERIOR.read(e, tes, last);
            unload(e, victim);
        }
        last
    };
    for i in (1..=end).rev() {
        let old = INTERIOR.read(e, tes, i - 1);
        INTERIOR.write(e, tes, i, old);
    }
    if !found {
        INTERIOR.write(e, tes, 0, 0);
    }
    INTERIOR.write(e, tes, 0, cell);
}

// Typed from 00454d50
pub fn unload_interiors(e: &mut Engine, tes: u32, keep_current: u8) -> i32 {
    let mut count = 0;
    let mut i = 0;
    while i < INTERIOR.len(e) {
        let index = i;
        i += 1;
        if INTERIOR.read(e, tes, index) == 0 {
            continue;
        }
        if keep_current != 0 && current_interior(e, tes) != 0 {
            let slot = INTERIOR.slot(e, tes, index);
            let current = current_interior(e, tes);
            if e.mem.u32(slot) == current {
                continue;
            }
        }
        let cell = INTERIOR.read(e, tes, index);
        if !typed_call!(
            crate::dispatch::FAMILY,
            0x0055_7090,
            crate::dispatch::forward::tesobjectcell_forward_to_member(e, crate::word_as(cell))
        ) {
            let victim = INTERIOR.read(e, tes, index);
            unload(e, victim);
            INTERIOR.write(e, tes, index, 0);
            count += 1;
        }
    }
    count
}

// Typed from 00454e20
pub fn contains_exterior(e: &mut Engine, tes: u32, cell: u32) -> bool {
    EXTERIOR.find(e, tes, cell).is_some()
}

// Typed from 00454e70
pub fn add_exterior(e: &mut Engine, tes: u32, cell: u32) {
    typed_call!(FAMILY, 0x0045_4fc0, sort_exteriors(e, tes));
    let pinned = typed_call!(FAMILY, 0x0045_0ff0, cells::cell_is_loaded(e, cell))
        || typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_23c0,
            crate::cell_refs::methods::tes_test_limit_2(e, crate::word_as(cell))
        );
    let last = grid_area(e).wrapping_sub(1);
    let full = EXTERIOR.read(e, tes, last) != 0;
    let mut i = if full && !pinned && EXTERIOR.len(e) > grid_area(e) {
        grid_area(e)
    } else {
        0
    };
    let mut carry = cell;
    while i < EXTERIOR.len(e) {
        let previous = EXTERIOR.read(e, tes, i);
        EXTERIOR.write(e, tes, i, carry);
        if previous == cell {
            return;
        }
        carry = previous;
        i += 1;
    }
    if carry != 0 {
        unload(e, carry);
        typed_call!(FAMILY, 0x0045_2e50, tes_cells::dirty_grid_string(e, tes));
    }
}

// Typed from 00454fc0
pub fn sort_exteriors(e: &mut Engine, tes: u32) {
    // At 00454fd8 the second comparison reads queued Y on both sides.
    if e.mem.i32(tes.wrapping_add(GRID_X)) == e.mem.i32(tes.wrapping_add(QUEUED_X)) {
        let y = e.mem.i32(tes.wrapping_add(QUEUED_Y));
        if y == e.mem.i32(tes.wrapping_add(QUEUED_Y)) {
            return;
        }
    }
    let mut i = grid_area(e);
    let half = (setting_word(e, GRIDS_TO_LOAD) >> 1) as i32;
    let range = -half..=half;
    let mut start = 0;
    while i < setting_word(e, EXTERIOR.capacity).wrapping_sub(1) {
        let cell = EXTERIOR.read(e, tes, i);
        if cell == 0 {
            break;
        }
        let x = typed_call!(FAMILY, 0x0054_4c30, frame::cell_grid_x(e, cell));
        let y = typed_call!(FAMILY, 0x0054_4c60, frame::cell_grid_y(e, cell));
        let dx = e.mem.i32(tes.wrapping_add(QUEUED_X)).wrapping_sub(x);
        let dy = e.mem.i32(tes.wrapping_add(QUEUED_Y)).wrapping_sub(y);
        if range.contains(&dx) && range.contains(&dy) && start != 0 {
            let to = EXTERIOR.slot(e, tes, start + 1);
            let from = EXTERIOR.slot(e, tes, start);
            let bytes = (i - start).wrapping_mul(SLOT);
            typed_call!(
                crt::FAMILY,
                0x00ec_7230,
                crt::mem::memmove(e, to, from, bytes)
            );
            EXTERIOR.write(e, tes, start, cell);
            i = start + 1;
            start = 0;
        } else {
            start = i;
        }
        i += 1;
    }
}

// Typed from 00455130
pub fn move_after_loaded(e: &mut Engine, tes: u32, cell: u32) {
    if cell == 0 {
        return;
    }
    let last = (EXTERIOR.len(e) as i32).wrapping_sub(1);
    let mut i = 0;
    while i < last {
        if EXTERIOR.read(e, tes, i as u32) == cell {
            while i < last {
                let next = EXTERIOR.read(e, tes, i as u32 + 1);
                if next == 0 || !typed_call!(FAMILY, 0x0045_0ff0, cells::cell_is_loaded(e, next)) {
                    break;
                }
                EXTERIOR.write(e, tes, i as u32, next);
                i += 1;
            }
            EXTERIOR.write(e, tes, i as u32, cell);
            return;
        }
        if EXTERIOR.read(e, tes, i as u32) == 0 {
            return;
        }
        i += 1;
    }
}

fn world_space(e: &mut Engine, tes: u32) -> u32 {
    typed_call!(
        multibound::FAMILY,
        0x004f_d3e0,
        multibound::getters::world_space(e, Ptr::new(tes))
    )
}

fn terrain_manager(e: &mut Engine, tes: u32) -> u32 {
    let world = world_space(e, tes);
    typed_call!(
        FAMILY,
        0x0058_6170,
        cell_frame::world_terrain_manager(e, world)
    )
}

// Typed from 00455200
pub fn unload_exteriors(e: &mut Engine, tes: u32, keep_loaded: u8, world: u32) -> i32 {
    let mut count = 0;
    let mut i = 0;
    while i < EXTERIOR.len(e) {
        let index = i;
        i += 1;
        if EXTERIOR.read(e, tes, index) == 0 {
            continue;
        }
        if keep_loaded != 0 && loaded_exterior(e, tes, index) {
            continue;
        }
        let cell = EXTERIOR.read(e, tes, index);
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0055_7090,
            crate::dispatch::forward::tesobjectcell_forward_to_member(e, crate::word_as(cell))
        ) {
            continue;
        }
        if world != 0 {
            let cell = EXTERIOR.read(e, tes, index);
            if typed_call!(
                cell_refs::FAMILY,
                0x0054_ddd0,
                cell_refs::cell_members::world_space(e, cell)
            ) != world
            {
                continue;
            }
        }
        let victim = EXTERIOR.read(e, tes, index);
        unload(e, victim);
        EXTERIOR.write(e, tes, index, 0);
        count += 1;
    }
    if EXTERIOR.read(e, tes, 0) == 0 && world_space(e, tes) != 0 && terrain_manager(e, tes) != 0 {
        unload_terrain(e, tes);
    }
    count
}

// Typed from 00455330
pub fn remove_interior(e: &mut Engine, tes: u32, cell: u32) {
    let mut i = 0;
    while i < setting_word(e, INTERIOR.capacity) {
        if INTERIOR.read(e, tes, i) == cell {
            unload(e, cell);
            INTERIOR.write(e, tes, i, 0);
            break;
        }
        i += 1;
    }
    while i < setting_word(e, INTERIOR.capacity).wrapping_sub(1) {
        let next = INTERIOR.read(e, tes, i + 1);
        INTERIOR.write(e, tes, i, next);
        i += 1;
    }
    let last = setting_word(e, INTERIOR.capacity).wrapping_sub(1);
    INTERIOR.write(e, tes, last, 0);
    typed_call!(FAMILY, 0x0045_2e50, tes_cells::dirty_grid_string(e, tes));
}

fn take_interior(e: &mut Engine, tes: u32, keep_current: bool) -> u32 {
    let last = setting_word(e, INTERIOR.capacity).wrapping_sub(1) as i32;
    for i in (0..=last).rev() {
        let index = i as u32;
        if INTERIOR.read(e, tes, index) == 0 {
            continue;
        }
        if keep_current {
            let slot = INTERIOR.slot(e, tes, index);
            let current = current_interior(e, tes);
            if e.mem.u32(slot) == current {
                continue;
            }
        }
        let cell = INTERIOR.read(e, tes, index);
        INTERIOR.write(e, tes, index, 0);
        return cell;
    }
    0
}

fn loaded_side(e: &mut Engine, tes: u32) -> u32 {
    let grid = super::tes_helpers::tes_grid(e, tes);
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, grid))
}

fn loaded_square(e: &mut Engine, tes: u32) -> u32 {
    loaded_side(e, tes).wrapping_mul(loaded_side(e, tes))
}

fn loaded_exterior(e: &mut Engine, tes: u32, index: u32) -> bool {
    let cell = EXTERIOR.read(e, tes, index);
    typed_call!(
        cell_refs::FAMILY,
        0x0045_11e0,
        cell_refs::attach::is_cell_loaded(e, tes, cell, 1)
    )
}

fn take_exterior(e: &mut Engine, tes: u32, index: u32) -> Option<u32> {
    if loaded_exterior(e, tes, index) {
        return None;
    }
    let cell = EXTERIOR.read(e, tes, index);
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0055_7090,
        crate::dispatch::forward::tesobjectcell_forward_to_member(e, crate::word_as(cell))
    ) {
        return None;
    }
    let victim = EXTERIOR.read(e, tes, index);
    EXTERIOR.write(e, tes, index, 0);
    Some(victim)
}

fn take_beyond_grid(e: &mut Engine, tes: u32, lower: u32, inside: bool) -> u32 {
    let mut i = setting_word(e, EXTERIOR.capacity).wrapping_sub(1);
    while i >= lower {
        if EXTERIOR.read(e, tes, i) != 0 {
            let cell = take_exterior(e, tes, i);
            // 00453baf exits even on a pinned cell. 00453c61 continues searching.
            if !inside || cell.is_some() {
                return cell.unwrap_or_default();
            }
        }
        i = i.wrapping_sub(1);
    }
    0
}

fn eviction_candidate(e: &mut Engine, tes: u32) -> u32 {
    if current_interior(e, tes) == 0 {
        let cell = take_interior(e, tes, false);
        if cell != 0 {
            return cell;
        }
        typed_call!(FAMILY, 0x0045_4fc0, sort_exteriors(e, tes));
        let lower = loaded_square(e, tes);
        return take_beyond_grid(e, tes, lower, false);
    }

    let lower = loaded_square(e, tes);
    let cell = take_beyond_grid(e, tes, lower, true);
    if cell != 0 {
        return cell;
    }
    let cell = take_interior(e, tes, true);
    if cell != 0 {
        return cell;
    }
    for i in 0..lower {
        if EXTERIOR.read(e, tes, i) == 0 {
            continue;
        }
        if let Some(cell) = take_exterior(e, tes, i) {
            typed_call!(
                FAMILY,
                0x0045_3940,
                super::tes_helpers::grid_reset(e, Ptr::new(tes))
            );
            return cell;
        }
    }
    0
}

// Typed from 00453a80
pub fn unload_one(e: &mut Engine, tes: u32) -> bool {
    let victim = eviction_candidate(e, tes);
    if victim == 0 {
        return false;
    }
    unload(e, victim);
    if EXTERIOR.read(e, tes, 0) == 0 && world_space(e, tes) != 0 {
        unload_terrain(e, tes);
    }
    true
}

fn unload_terrain(e: &mut Engine, tes: u32) {
    let manager = terrain_manager(e, tes);
    typed_call!(
        distant_terrain::FAMILY,
        0x006f_ce00,
        distant_terrain::terrain_manager::unload_root(e, Ptr::new(manager))
    );
}
