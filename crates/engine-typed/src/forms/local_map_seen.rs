use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The player character pointer.
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// The position of the last seen-data update (an `NiPoint3` at
/// `011ca208`, three floats) and the guard word of its one-time
/// initialisation (bit 0 at `011ca214`).
const LAST_POSITION: u32 = 0x011c_a208;
const LAST_POSITION_INITIALIZED: u32 = 0x011c_a214;
/// JIP's seam at this function's first byte (JIP MiniMap's `RET`).
const JIP_SEEN_BITS_RET: u32 = 0x0055_5c20;
/// `FLT_MAX` (`float`).
const FLOAT_MAX: u32 = 0x0101_6970;
/// `4096.0` (`double`): one exterior cell.
const CELL_SIZE: u32 = 0x0101_7a10;
/// The float setting whose value (`00403e20`) is the seen distance.
const SEEN_DISTANCE_SETTING: u32 = 0x011c_a094;

/// `00406d90` of the float word `bits` (pushed after `FLD`).
fn float_to_int(e: &mut Engine, bits: u32) -> i32 {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d90,
        crate::crt::game_wrappers::round_to_int(e, crate::word_as(x87_quiet_bits(bits)))
    )
    .into_ret()
    .i32()
}

/// `FILD dword`, `FSTP dword`: an integer as a float word.
fn int_to_float(value: i32) -> u32 {
    x87_store32(f64::from(value))
}

/// The seen distance (the float setting at `011ca094`) as an `x87_m32`
/// operand.
fn seen_distance(e: &mut Engine) -> f64 {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SEEN_DISTANCE_SETTING))
    )
    .into_ret()
    .u32();
    x87_m32(e.mem.u32(value))
}

/// The step toward a neighbouring cell along one axis: -1 when `position`
/// is within the seen distance of the low edge, 1 when it is within it of
/// the high edge (the exe's compares, NaN included), else 0.
fn edge_step(e: &mut Engine, position: u32, low: u32, high: u32) -> i32 {
    let below = x87_sub(x87_load32(position), seen_distance(e));
    let low = x87_load32(low);
    if !(low < below || low.is_nan() || below.is_nan()) {
        return -1;
    }
    let above = x87_add(x87_load32(position), seen_distance(e));
    let high = x87_load32(high);
    i32::from(high <= above)
}

// Typed from 00555c20
/// Updates the local map's seen data around the player (no name in the
/// engine map; no parameters). The first call sets the last position to
/// `(FLT_MAX, FLT_MAX, FLT_MAX)`. With a player, its position snapped to a
/// seen square (`00879ca0`) is compared with the last one (`00439090`);
/// when it moved, it becomes the last position and, in the player's cell:
/// an interior cell updates itself (`00555f60`); an exterior cell in a
/// world space updates itself and the neighbouring cells (`5875a0`) whose
/// edge is within the seen distance of the position (up to three more,
/// stopping at the first missing one).
///
/// JIP MiniMap writes a `RET` over its first byte once `InitMiniMap` has run (its own update
/// replaces this one): the seam at the entry answers then, and nothing is done.
pub fn fn_00555c20(e: &mut Engine) {
    if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0
        && e.site(JIP_SEEN_BITS_RET, &[]).is_some()
    {
        return;
    }
    let guard = e.global::<u32>(LAST_POSITION_INITIALIZED);
    if guard & 1 == 0 {
        e.set_global(LAST_POSITION_INITIALIZED, guard | 1);
        let max = x87_quiet_bits(e.global::<u32>(FLOAT_MAX));
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, LAST_POSITION, max, max, max)
        );
    }
    if e.global::<u32>(PLAYER_POINTER) == 0 {
        return;
    }
    e.with_stack(0x30, |e, locals| {
        let position = locals.addr();
        let cells = position + 0xc;
        let low = position + 0x1c;
        let high = position + 0x24;
        let player = e.global::<u32>(PLAYER_POINTER);
        let current = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_6aa0,
            crate::dispatch::refs::position(e, crate::word_as(player))
        )
        .addr();
        for i in 0..3 {
            let word = e.mem.u32(current + 4 * i);
            e.mem.set_u32(position + 4 * i, word);
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0087_9ca0,
            crate::dispatch::misc_018::fn_00879ca0(e, crate::word_as(position))
        );
        if !typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9090,
            crate::cell_refs::operations::multi_bound_marker_data_differs(
                e,
                crate::word_as(position),
                crate::word_as(LAST_POSITION)
            )
        )
        .into_ret()
        .bool()
        {
            return;
        }
        for i in 0..3 {
            let word = e.mem.u32(position + 4 * i);
            e.set_global(LAST_POSITION + 4 * i, word);
        }
        let player = e.global::<u32>(PLAYER_POINTER);
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        )
        .into_ret()
        .u32();
        if cell == 0 {
            return;
        }
        if typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::forms::FAMILY,
                0x0055_5f60,
                crate::forms::fallout_shared::update_cell_seen_data(
                    e,
                    crate::word_as(cell),
                    crate::word_as(position)
                )
            );
            return;
        }
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(cells),
                crate::word_as(0u32),
                crate::word_as(0x10u32)
            )
        );
        e.mem.set_u32(cells, cell);
        let world_space = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ddd0,
            crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
        )
        .into_ret()
        .u32();
        if world_space != 0 {
            let x_bits = e.mem.u32(position);
            let cell_x = float_to_int(e, x_bits) >> 12;
            let y_bits = e.mem.u32(position + 4);
            let cell_y = float_to_int(e, y_bits) >> 12;
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_2dc0,
                crate::dispatch::math::point2_new(
                    e,
                    crate::word_as(low),
                    crate::word_as(int_to_float(cell_x.wrapping_shl(12))),
                    crate::word_as(int_to_float(cell_y.wrapping_shl(12)))
                )
            );
            let cell_size = e.global::<f64>(CELL_SIZE);
            let high_y = x87_store32(x87_add(f64::from(cell_y.wrapping_shl(12)), cell_size));
            let high_x = x87_store32(x87_add(f64::from(cell_x.wrapping_shl(12)), cell_size));
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_2dc0,
                crate::dispatch::math::point2_new(
                    e,
                    crate::word_as(high),
                    crate::word_as(x87_quiet_bits(high_x)),
                    crate::word_as(x87_quiet_bits(high_y))
                )
            );
            let (x, low_x, high_x) = (e.mem.u32(position), e.mem.u32(low), e.mem.u32(high));
            let step_x = edge_step(e, x, low_x, high_x);
            let (y, low_y, high_y) = (
                e.mem.u32(position + 4),
                e.mem.u32(low + 4),
                e.mem.u32(high + 4),
            );
            let step_y = edge_step(e, y, low_y, high_y);
            let mut count = 1u32;
            if step_x != 0 {
                let neighbour = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0058_75a0,
                    crate::cell_refs::world_terrain::get_cell_from_cell_coord(
                        e,
                        crate::word_as(world_space),
                        crate::word_as(cell_x.wrapping_add(step_x)),
                        crate::word_as(cell_y)
                    )
                )
                .addr();
                e.mem.set_u32(cells + 4 * count, neighbour);
                count += 1;
            }
            if step_y != 0 {
                let neighbour = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0058_75a0,
                    crate::cell_refs::world_terrain::get_cell_from_cell_coord(
                        e,
                        crate::word_as(world_space),
                        crate::word_as(cell_x),
                        crate::word_as(cell_y.wrapping_add(step_y))
                    )
                )
                .addr();
                e.mem.set_u32(cells + 4 * count, neighbour);
                count += 1;
            }
            if step_x != 0 && step_y != 0 {
                let neighbour = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0058_75a0,
                    crate::cell_refs::world_terrain::get_cell_from_cell_coord(
                        e,
                        crate::word_as(world_space),
                        crate::word_as(cell_x.wrapping_add(step_x)),
                        crate::word_as(cell_y.wrapping_add(step_y))
                    )
                )
                .addr();
                e.mem.set_u32(cells + 4 * count, neighbour);
            }
        }
        for index in 0..4 {
            let cell = e.mem.u32(cells + 4 * index);
            if cell == 0 {
                break;
            }
            typed_call!(
                crate::forms::FAMILY,
                0x0055_5f60,
                crate::forms::fallout_shared::update_cell_seen_data(
                    e,
                    crate::word_as(cell),
                    crate::word_as(position)
                )
            );
        }
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0055_5c20, fn_00555c20())]
}
