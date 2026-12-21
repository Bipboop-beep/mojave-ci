//! TES cell transitions, texture cleanup and the flags read while moving the grid.

use super::{frame, scripts, CELL_REFERENCES, FAMILY};
use crate::{crt, render, scene};
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};

const LOADED_DATA: u32 = 0x64;
const LOADED_FLAGS: u32 = 0x10;
const TREE_UPDATE_FLAG: u32 = 0x0119_b8c8;
const ALLOW_UNUSED_PURGE: u32 = 0xb5;
const CLEANUP_LOCK: u32 = 0x011f_4480;
const CHECK_PURGE: u32 = 0x011c_70e9;
const GRID_LOAD_FLAG: u32 = 0x011a_f70c;
const UPDATE_GRID_STRING: u32 = 0x7d;
const WIND_PAIR: u32 = 0x011f_940c;
const FLOAT_SIZE: u32 = 4;
const CONTEXT_FLAGS: u32 = 0x244;
const KEEP_CURRENT_GRID: u32 = 0x20;
const GRID_LOADING: u32 = 0x10;
const EXTERIOR_LOADER: u32 = 0x011c_9618;
const LISTENER: u32 = 0x011c_c224;
const LISTENER_SIZE: u32 = 0xc;
const CELL_MARKER: u32 = 0x58;
const WORLD_MARKER: u32 = 0xe0;
const LIST_COUNT: u32 = 0x005a_e380;
const INTERIOR_BUFFER: u32 = 0x38;
const SLOT_SIZE: u32 = 4;
const NO_EXTRA_SCALE: u32 = 0x011f_9427;
const CELL_FLAGS: u32 = 0x24;
const SHOW_SKY: u8 = 0x80;
const TERRAIN_ROOT: u32 = 4;
const INTERIOR: u32 = 1;
const INTERIOR_SKY: u32 = 2;
const EXTERIOR: u32 = 3;
const GEOMETRY_DATA: u32 = 0xb8;
const FACE_COUNT: u32 = 0x40;

// Typed from 004523e0
pub fn reference_has_flags(e: &mut Engine, reference: u32, mask: u32) -> bool {
    let slot = reference.wrapping_add(LOADED_DATA);
    if e.mem.u32(slot) == 0 {
        return false;
    }
    let data = e.mem.u32(slot);
    typed_call!(FAMILY, 0x0045_2420, loaded_has_flags(e, data, mask))
}

// Typed from 00452420
pub fn loaded_has_flags(e: &mut Engine, data: u32, mask: u32) -> bool {
    e.mem.u32(data.wrapping_add(LOADED_FLAGS)) & mask != 0
}

// Typed from 00452440
pub fn is_cell_water(e: &mut Engine, base: u32) -> bool {
    const CELL_WATER: u32 = 0x4000_0000;
    typed_call!(FAMILY, 0x0045_2460, form_has_flags(e, base, CELL_WATER))
}

// Typed from 00452460
pub fn form_has_flags(e: &mut Engine, form: u32, mask: u32) -> bool {
    let flags = engine_core::typed_call!(crate::havok::FAMILY, 0x0062_4700, crate::havok::unplaced_a_006::island_entities_array(e, crate::word_as(form)); registers form).u32();
    e.mem.u32(flags) & mask != 0
}

// Typed from 00452480
pub fn tree_update_flag(e: &mut Engine) -> u8 {
    e.global(TREE_UPDATE_FLAG)
}

// Typed from 00452490
pub fn clean_up_unused_textures(e: &mut Engine, tes: u32, force: u8) {
    if typed_call!(FAMILY, 0x0045_2540, purge_permitted(e, tes); inline) == 0 {
        return;
    }
    typed_call!(FAMILY, 0x0045_2510, lock_cleanup(e); inline);
    typed_call!(
        scene::FAMILY,
        0x0066_4cd0,
        scene::tree_manager::clear_models(e, 1)
    );
    if typed_call!(FAMILY, 0x0045_24f0, allow_unused_purge(e, tes); inline) != 0 || force != 0 {
        typed_call!(
            render::FAMILY,
            0x00a6_1cd0,
            render::texture_palette::purge_unused_textures(e)
        );
    }
    typed_call!(
        scene::FAMILY,
        0x0066_4cd0,
        scene::tree_manager::clear_models(e, 1)
    );
    typed_call!(FAMILY, 0x0045_2530, unlock_cleanup(e); inline);
}

// Typed from 004524f0
pub fn allow_unused_purge(e: &mut Engine, tes: u32) -> u8 {
    e.mem.u8(tes.wrapping_add(ALLOW_UNUSED_PURGE))
}

// Typed from 00452510
pub fn lock_cleanup(e: &mut Engine) {
    scripts::lock(e, CLEANUP_LOCK);
}

// Typed from 00452530
pub fn unlock_cleanup(e: &mut Engine) {
    scripts::unlock(e, CLEANUP_LOCK);
}

// Typed from 00452540
pub fn purge_permitted(e: &mut Engine, _tes: u32) -> u8 {
    u8::from(
        e.global::<u8>(CHECK_PURGE) == 0
            || (typed_call!(
                crate::scripts::FAMILY,
                0x005d_4a40,
                crate::scripts::commands::fn_005d4a40(e)
            ) != 0),
    )
}

// Typed from 00452df0
pub fn same_grid_centre(e: &mut Engine, left: u32, right: u32) -> bool {
    e.mem.f32(left) == e.mem.f32(right)
        && e.mem.f32(left.wrapping_add(FLOAT_SIZE)) == e.mem.f32(right.wrapping_add(FLOAT_SIZE))
}

// Typed from 00452e40
pub fn set_grid_load_flag(e: &mut Engine, value: u8) {
    e.set_global(GRID_LOAD_FLAG, value);
}

// Typed from 00452e50
pub fn dirty_grid_string(e: &mut Engine, tes: u32) {
    e.mem.set_u8(tes.wrapping_add(UPDATE_GRID_STRING), 1);
}

// Typed from 00452e70
pub fn wind_value(e: &mut Engine, selector: u8) -> f32 {
    e.global(WIND_PAIR + FLOAT_SIZE * u32::from(selector != 0))
}

// Typed from 00452e90
pub fn keeps_current_grid(e: &mut Engine, context: u32) -> bool {
    e.mem.u32(context.wrapping_add(CONTEXT_FLAGS)) & KEEP_CURRENT_GRID != 0
}

// Typed from 00452eb0
pub fn cancel_exterior_loads(e: &mut Engine, _tes: u32) {
    let loader = e.global::<u32>(EXTERIOR_LOADER);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0052_8540,
        crate::cell_refs::operations::exterior_cell_loader_cancel_all_cell_loads(
            e,
            crate::word_as(loader)
        )
    );
}

// Typed from 00453500
pub fn set_grid_loading(e: &mut Engine, context: u32, loading: u8) {
    let at = context.wrapping_add(CONTEXT_FLAGS);
    let flags = e.mem.u32(at);
    e.mem.set_u32(
        at,
        if loading == 0 {
            flags & !GRID_LOADING
        } else {
            flags | GRID_LOADING
        },
    );
}

// Typed from 00453720
pub fn collision_listener(e: &mut Engine) -> u32 {
    if e.global::<u32>(LISTENER) != 0 {
        return e.global(LISTENER);
    }
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, LISTENER_SIZE)
    );
    if block.is_null() {
        return 0;
    }
    typed_call!(
        crate::havok::FAMILY,
        0x0062_3430,
        crate::havok::collision_listener::construct_listener(e, crate::word_as(block))
    )
    .addr()
}

// Typed from 004543a0
pub fn cell_location_name(e: &mut Engine, cell: u32) -> u32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(
            e,
            crate::word_as(cell.wrapping_add(CELL_MARKER))
        )
    )
}

// Typed from 00454400
pub fn reference_count(e: &mut Engine, cell: u32) -> u32 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(cell.wrapping_add(CELL_REFERENCES)))
    ))
    .u32()
}

// Typed from 00454420
pub fn interior_at(e: &mut Engine, tes: u32, index: i32) -> u32 {
    let buffer = e.mem.u32(tes.wrapping_add(INTERIOR_BUFFER));
    e.mem
        .u32(buffer.wrapping_add((index as u32).wrapping_mul(SLOT_SIZE)))
}

// Typed from 00454440
pub fn set_no_extra_scale(e: &mut Engine, value: u8) {
    e.set_global(NO_EXTRA_SCALE, value);
}

// Typed from 00454b10
pub fn shows_sky(e: &mut Engine, cell: u32) -> bool {
    e.mem.u8(cell.wrapping_add(CELL_FLAGS)) & SHOW_SKY != 0
}

// Typed from 00454b50
pub fn world_location_name(e: &mut Engine, world: u32) -> u32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(
            e,
            crate::word_as(world.wrapping_add(WORLD_MARKER))
        )
    )
}

// Typed from 00454b70
pub fn has_terrain_root(e: &mut Engine, manager: u32) -> bool {
    e.mem.u32(manager.wrapping_add(TERRAIN_ROOT)) != 0
}

// Typed from 00455400
pub fn set_sky_mode(e: &mut Engine, tes: u32, cell: u32) {
    let sky = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, tes));
    if typed_call!(
        scene::FAMILY,
        0x0047_6c90,
        scene::frame::word_at_f8(e, Ptr::new(sky))
    ) == 0
    {
        return;
    }
    let mode = if cell == 0 || !typed_call!(FAMILY, 0x0042_5fd0, frame::cell_is_interior(e, cell)) {
        EXTERIOR
    } else if typed_call!(FAMILY, 0x0045_4b10, shows_sky(e, cell)) {
        INTERIOR_SKY
    } else {
        INTERIOR
    };
    let sky = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, tes));
    engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_a3f0,
        crate::sky::state::set_mode(e, sky, mode)
    );
}

// Typed from 004567b0
pub fn geometry_face_count(e: &mut Engine, geometry: u32) -> u16 {
    let holder = geometry.wrapping_add(GEOMETRY_DATA);
    let data = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
    typed_call!(FAMILY, 0x0045_67e0, data_face_count(e, data))
}

// Typed from 004567e0
pub fn data_face_count(e: &mut Engine, data: u32) -> u16 {
    e.mem.u16(data.wrapping_add(FACE_COUNT))
}
