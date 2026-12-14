//! `TES`'s small members and the helpers around them: the critical section's enter and leave
//! (`004538a0`, `004538c0`, `004538e0`) and the lock step on `011c3d84` (`00453860`), the cell
//! node step (`00453900`), the reset sequence (`004539a0`, with `00453940`), the interior or grid
//! dispatch of two cell toggles (`00456a60`, `00456aa0`), the Havok world's save (`00456b10`) and
//! toggle (`00456be0`), the grid's byte at +0x60 (`00456cb0`), the node kinds' hide (`00456d00`,
//! `00457000`), the grid slot (`00457050`), and the small readers and wrappers next to them
//! (`00453850`, `00453980`, `004564f0`, `00456510`, `00456a20`, `00456c80`, `00456c90`).
//!
//! **Native.** What the family reads in place ([`super`]) is read in place here too: `TES`'s
//! interior cell (`005f36f0`), an integer setting's value (`0043d4d0`), a byte setting's address
//! (`00408d60`: the setting + 4; every setting here is a fixed global) and the exterior world
//! (`00451010`). `TES`'s interior cell is read again after each call that may change it, as the
//! exe asks for it again.

use super::{
    cell_frame, cells, grid_slot, readers, tes_buffers, FAMILY, TES_GRID, TES_INTERIOR_CELL,
};
use crate::{crt, dispatch, draw, multibound, scene};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet;
use engine_core::{args, typed_call, Engine};

/// The frame's scaled seconds, which `00453850` answers.
const SCALED_FRAME_SECONDS: u32 = 0x011d_ea30;
/// The integer setting whose value 1 makes `00453860` leave the lock alone (`011c3ea4`), and the
/// critical section it enters or leaves.
const LOCK_SKIP_SETTING: u32 = 0x011c_3ea4;
const LOCK: u32 = 0x011c_3d84;
/// An integer setting's value: the word at +4 (`0043d4d0`).
const SETTING_VALUE: u32 = 4;
/// `EnterCriticalSection`'s import slot and the leave function (`0082f1f0`).
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
/// `TESDataHandler`'s instance pointer.
pub(super) const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The grid's slot `00453940` calls (no stack words) and the two `cdecl` setters after it.
const GRID_SLOT_8: u32 = 0x08;
/// The integer setting `00453980` answers.
pub(super) const LOADED_CELLS_SETTING: u32 = 0x011c_3c90;
/// `004539a0`'s callees by address.
pub(super) const UNLOAD_CELL: u32 = 0x0046_2290;
/// `TES`'s byte `004539a0` sets last.
const TES_BYTE_B4: u32 = 0xb4;
/// The word `00456510` answers.
const DUMP_WORD: u32 = 0x011f_4500;
/// `FileFinder`'s instance and its `Exist` (`thiscall`, `RET 0x10`).
const FILE_FINDER: u32 = 0x011f_81dc;
const FILE_FINDER_EXIST: u32 = 0x00af_e0d0;
/// The byte settings `00456aa0` toggles and `00456c90` stores; a byte setting's value is at +4
/// (`00408d60`).
const TOGGLE_SETTING: u32 = 0x011c_a2dc;
const STORE_SETTING: u32 = 0x0126_7c24;
const BYTE_SETTING_VALUE: u32 = 4;
/// `TES`'s instance, and the exterior world's word (`00451010`).
const TES: u32 = 0x011d_ea10;
const EXTERIOR_WORLD: u32 = 0x011c_a0d8;
/// The path's buffer of `00456b10`, the string copy and append (`cdecl(to, size, from)`), the
/// `.hkx` suffix and the world's save (`thiscall(world, path)`).
const PATH_SIZE: u32 = 0x104;
const HKX_SUFFIX: u32 = 0x0101_7cec;
/// The flag byte `00456c80` stores.
const WORLD_FLAG: u32 = 0x011c_3c0d;
/// `TES`'s byte at +0x60 and the grid's member `00456cb0` hands it to.
const TES_BYTE_60: u32 = 0x60;
/// The node kinds' hidden bits (`00457000`).
const KIND_FLAGS: u32 = 0x011c_a08c;
/// `00456d00`: the water kind, the last kind the cells take, the kind the grid's cells leave out
/// (the exe's jump tables at `00456f9c` and `00456fb0`), the settings of the loop bounds, `TES`'s
/// cell arrays at +0x38 and +0x3c, the water node and the cell's own toggle.
const KIND_WATER: i32 = 0xb;
const KIND_LAST: i32 = 8;
const KIND_NOT_ON_GRID: i32 = 6;
pub(super) const LISTED_CELLS_SETTING: u32 = 0x011c_3e38;
const GRIDS_TO_LOAD: u32 = 0x011c_63cc;
pub(super) const TES_CELLS_38: u32 = 0x38;
pub(super) const TES_CELLS_3C: u32 = 0x3c;

fn setting(e: &Engine, setting: u32) -> u32 {
    e.mem.u32(setting.wrapping_add(SETTING_VALUE))
}

fn interior_cell(e: &Engine, tes: u32) -> u32 {
    e.mem.u32(tes.wrapping_add(TES_INTERIOR_CELL))
}

pub(super) fn tes_grid(e: &Engine, tes: u32) -> u32 {
    e.mem.u32(tes.wrapping_add(TES_GRID))
}

// Typed from 00453850
/// The frame's scaled seconds (`011dea30`: the seconds times the time scale setting), through the x87.
pub fn scaled_frame_seconds(e: &mut Engine) -> f32 {
    x87_quiet(e.global::<f32>(SCALED_FRAME_SECONDS))
}

// Typed from 00453860
/// (`thiscall`, `RET 4`, `this` unused.) Enters (`enter` set) or leaves the lock at `011c3d84`,
/// unless the setting `011c3ea4` is 1.
pub fn lock_step(e: &mut Engine, _this: Ptr, enter: u8) {
    if setting(e, LOCK_SKIP_SETTING) == 1 {
        return;
    }
    if enter != 0 {
        typed_call!(FAMILY, 0x0045_38a0, enter_lock(e, Ptr::new(LOCK), 0));
    } else {
        typed_call!(FAMILY, 0x0045_38c0, leave_lock(e, Ptr::new(LOCK)));
    }
}

// Typed from 004538a0
/// (`thiscall`, `RET 4`.) Hands its stack word on to `004538e0`.
pub fn enter_lock(e: &mut Engine, this: Ptr, word: u32) {
    typed_call!(FAMILY, 0x0045_38e0, enter_critical_section(e, this, word));
}

// Typed from 004538c0
/// (`thiscall`.) Leaves the critical section at `this` (`0082f1f0`).
pub fn leave_lock(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::main_unit::FAMILY,
        0x0082_f1f0,
        crate::main_unit::lifecycle::invoke_leave_critical_section(e, crate::word_as(this))
    );
}

// Typed from 004538e0
/// (`thiscall`, `RET 4`, the stack word unused.) `EnterCriticalSection(this)`.
pub fn enter_critical_section(e: &mut Engine, this: Ptr, _unused: u32) {
    e.call(ENTER_CRITICAL_SECTION, &args![this]);
}

// Typed from 00453900
/// (`thiscall`.) The interior cell's node update, or the grid's without one.
pub fn node_updates(e: &mut Engine, this: Ptr) {
    let cell = interior_cell(e, this.addr());
    if cell != 0 {
        typed_call!(FAMILY, 0x0055_2840, cells::cell_node_update(e, cell));
    } else {
        let grid = tes_grid(e, this.addr());
        typed_call!(FAMILY, 0x004b_aab0, cells::grid_node_updates(e, grid));
    }
}

// Typed from 00453940
/// (`thiscall`.) With a data handler: the grid's slot 8, then `00451570(0)` and `00451520(1)`.
pub fn grid_reset(e: &mut Engine, this: Ptr) {
    if e.global::<u32>(DATA_HANDLER) == 0 {
        return;
    }
    let grid = tes_grid(e, this.addr());
    e.vcall(grid, GRID_SLOT_8, &[]);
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
}

// Typed from 00453980
/// (`thiscall`, `this` unused.) The setting `011c3c90`'s value.
pub fn loaded_cells_count(e: &mut Engine, _this: Ptr) -> u32 {
    setting(e, LOADED_CELLS_SETTING)
}

// Typed from 004539a0
/// (`thiscall`, `RET 8`, two bytes.) `TES`'s reset: unloads the interior cell unless `first` is set
/// or `00454bd0` keeps it, and sets the byte at +0xb4.
pub fn reset(e: &mut Engine, this: Ptr, first: u8, second: u8) {
    let object = typed_call!(
        draw::FAMILY,
        0x0045_bb80,
        draw::packet::world_translate(e, this.addr())
    );
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, Ptr::new(object))
    );
    if first == 0 || interior_cell(e, this.addr()) != 0 {
        typed_call!(FAMILY, 0x0045_3940, grid_reset(e, this));
    }
    let audio = typed_call!(FAMILY, 0x0045_3a70, readers::audio(e));
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, audio)
    );
    typed_call!(
        FAMILY,
        0x0045_5200,
        tes_buffers::unload_exteriors(e, this.addr(), first, 0)
    );
    let cell = interior_cell(e, this.addr());
    if cell != 0 && first == 0 && {
        let cell = interior_cell(e, this.addr());
        !typed_call!(
            FAMILY,
            0x0045_4bd0,
            tes_buffers::contains_interior(e, this.addr(), cell)
        )
    } {
        let cell = interior_cell(e, this.addr());
        let handler = e.global::<u32>(DATA_HANDLER);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0046_2290, crate::forms::plugin_loading::unload_cell(e, crate::word_as(handler), crate::word_as(cell)); registers handler, cell);
    }
    typed_call!(
        FAMILY,
        0x0045_4d50,
        tes_buffers::unload_interiors(e, this.addr(), first)
    );
    if first == 0 && second == 0 {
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
    e.mem.set_u8(this.addr().wrapping_add(TES_BYTE_B4), 1);
}

// Typed from 004564f0
/// (`cdecl`.) `_strnicmp(first, second, count)`.
pub fn strnicmp(e: &mut Engine, first: Ptr, second: Ptr, count: u32) -> i32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_7ec0,
        crt::string::strnicmp(e, first.addr(), second.addr(), count)
    )
}

// Typed from 00456510
/// The word at `011f4500`.
pub fn dump_word(e: &mut Engine) -> u32 {
    e.global(DUMP_WORD)
}

// Typed from 00456a20
/// `FileFinder::Exist` (`cdecl`, four words): 0 without the instance, else its `00afe0d0`.
pub fn file_finder_exist(e: &mut Engine, path: u32, second: u32, third: u32, fourth: u32) -> u32 {
    let finder = e.global::<u32>(FILE_FINDER);
    if finder == 0 {
        return 0;
    }
    e.call(
        FILE_FINDER_EXIST,
        &args![finder, path, second, third, fourth],
    )
    .u32()
}

// Typed from 00456a60
/// (`thiscall`.) The interior cell's `00554910`, or the grid's `004bad40` without one.
pub fn cell_or_grid_query(e: &mut Engine, this: Ptr) -> u32 {
    let cell = interior_cell(e, this.addr());
    if cell != 0 {
        typed_call!(crate::cell_refs::FAMILY, 0x0055_4910, crate::cell_refs::operations::tesobjectcell_query_cell_havok_world(e, crate::word_as(cell)); registers cell).u32()
    } else {
        let grid = tes_grid(e, this.addr());
        typed_call!(
            crate::game_update::FAMILY,
            0x004b_ad40,
            crate::game_update::grid_cell_array::fn_004bad40(e, crate::word_as(grid))
        );
        0
    }
}

// Typed from 00456aa0
/// (`thiscall`.) Flips the byte setting `011ca2dc` and hands it to the interior cell's `005549d0`,
/// or the grid's `004bae20` without one.
pub fn toggle_cell_setting(e: &mut Engine, this: Ptr) -> u32 {
    let cell = interior_cell(e, this.addr());
    let value_at = TOGGLE_SETTING + BYTE_SETTING_VALUE;
    let flipped = u8::from(e.mem.u8(value_at) == 0);
    e.mem.set_u8(value_at, flipped);
    let value = u32::from(e.mem.u8(value_at));
    if cell != 0 {
        typed_call!(crate::cell_refs::FAMILY, 0x0055_49d0, crate::cell_refs::reference_updates::tesobjectcell_invoke_reference_update_for_flag(e, crate::word_as(cell), crate::word_as(value)); registers cell, value).u32()
    } else {
        let grid = tes_grid(e, this.addr());
        typed_call!(
            crate::game_update::FAMILY,
            0x004b_ae20,
            crate::game_update::grid_cell_array::fn_004bae20(
                e,
                crate::word_as(grid),
                crate::word_as(value)
            )
        );
        0
    }
}

/// The current Havok world: the interior cell's (`004543c0`) or the exterior world.
fn current_world(e: &mut Engine) -> u32 {
    let tes = e.global::<u32>(TES);
    let cell = interior_cell(e, tes);
    if cell != 0 {
        typed_call!(FAMILY, 0x0045_43c0, cell_frame::cell_havok_world(e, cell))
    } else {
        e.mem.u32(EXTERIOR_WORLD)
    }
}

// Typed from 00456b10
/// (`thiscall`, `RET 4`, `this` unused.) Saves the current Havok world to `name` + `.hkx`.
pub fn save_world(e: &mut Engine, _this: Ptr, name: u32) {
    if name == 0 {
        return;
    }
    let world = current_world(e);
    if world == 0 {
        return;
    }
    e.with_stack(PATH_SIZE, |e, path| {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(e, path, PATH_SIZE, Ptr::new(name))
        );
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(e, path, PATH_SIZE, Ptr::new(HKX_SUFFIX))
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_7430,
            crate::havok::world_queries::save_snapshot(e, crate::word_as(world), path.addr())
        );
    });
}

// Typed from 00456be0
/// (`thiscall`, `this` unused.) Flips the flag at `011c3c0d` and hands the old value to the
/// current world's toggle and to `00456c90`.
pub fn toggle_world(e: &mut Engine, _this: Ptr) {
    let flag = u8::from(typed_call!(FAMILY, 0x0045_6c70, readers::world_flag(e)) == 0);
    typed_call!(FAMILY, 0x0045_6c80, set_world_flag(e, flag));
    let world = current_world(e);
    let old = u8::from(flag == 0);
    if world != 0 {
        typed_call!(FAMILY, 0x0045_4380, set_world_toggle(e, world, old));
    }
    typed_call!(FAMILY, 0x0045_6c90, set_ragdoll_byte(e, old));
}

// Typed from 00456c80
/// (`cdecl`.) Stores the flag at `011c3c0d`.
pub fn set_world_flag(e: &mut Engine, value: u8) {
    e.set_global(WORLD_FLAG, value);
}

// Typed from 00456c90
/// (`cdecl`.) Stores the byte setting `01267c24`.
pub fn set_ragdoll_byte(e: &mut Engine, value: u8) {
    e.mem.set_u8(STORE_SETTING + BYTE_SETTING_VALUE, value);
}

// Typed from 00456cb0
/// (`thiscall`, `RET 4`.) Stores `TES`'s byte at +0x60 when it changes, and with a data handler
/// and no interior cell hands it to the grid's `004baca0`.
pub fn set_byte_60(e: &mut Engine, this: Ptr, value: u8) {
    let at = this.addr().wrapping_add(TES_BYTE_60);
    if e.mem.u8(at) == value {
        return;
    }
    e.mem.set_u8(at, value);
    if e.global::<u32>(DATA_HANDLER) == 0 || interior_cell(e, this.addr()) != 0 {
        return;
    }
    let grid = tes_grid(e, this.addr());
    typed_call!(
        crate::game_update::FAMILY,
        0x004b_aca0,
        crate::game_update::grid_cell_array::fn_004baca0(
            e,
            crate::word_as(grid),
            crate::word_as(u32::from(value))
        )
    );
}

/// A cell's node of `kind` (`00456fc0`) hidden or shown.
fn hide_cell_node(e: &mut Engine, cell: u32, kind: i32, hide: u8) {
    let node = typed_call!(
        multibound::FAMILY,
        0x0045_6fc0,
        multibound::getters::cell_child(e, Ptr::new(cell), kind as u32)
    );
    if node != 0 {
        typed_call!(
            scene::FAMILY,
            0x0045_0f90,
            scene::trees::set_app_culled(e, Ptr::new(node), hide)
        );
    }
}

fn kind_on_grid(kind: i32) -> bool {
    (0..=KIND_LAST).contains(&kind) && kind != KIND_NOT_ON_GRID
}

// Typed from 00456d00
/// (`thiscall`, `RET 0xc`.) Shows (`on`) or hides the nodes of `kind`: the water's for kind 0xb,
/// else those of the interior cell and the cells at +0x38, then those at +0x3c or, with
/// `everything`, every grid cell.
pub fn show_kind(e: &mut Engine, this: Ptr, kind: i32, on: u8, everything: u8) {
    let hide = u8::from(on == 0);
    typed_call!(FAMILY, 0x0045_7000, set_kind_flag(e, kind as u32, hide));
    let base = this.addr();
    if kind == KIND_WATER {
        let tes = e.global::<u32>(TES);
        if interior_cell(e, tes) != 0
            && typed_call!(
                scene::FAMILY,
                0x0045_18e0,
                scene::frame::cell_has_water(e, Ptr::new(interior_cell(e, e.global::<u32>(TES))))
            )
        {
            return;
        }
        let water = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_7ff0,
            crate::cell_refs::methods::teswater_read_global_water_root_slot(e)
        );
        typed_call!(
            scene::FAMILY,
            0x0045_0f90,
            scene::trees::set_app_culled(e, Ptr::new(water), hide)
        );
        return;
    }
    let count = if everything != 0 {
        0
    } else {
        e.mem.i32(LISTED_CELLS_SETTING + SETTING_VALUE)
    };
    let mut index: i32 = -1;
    while index < count {
        let cell = if index == -1 {
            interior_cell(e, base)
        } else {
            let cells = e.mem.u32(base.wrapping_add(TES_CELLS_38));
            e.mem
                .u32(cells.wrapping_add((index as u32).wrapping_mul(4)))
        };
        if cell != 0 && (0..=KIND_LAST).contains(&kind) {
            hide_cell_node(e, cell, kind, hide);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_7990,
                crate::cell_refs::reference_queries::tesobjectcell_invoke_cell_child_node(
                    e,
                    crate::word_as(cell),
                    crate::word_as(u32::from(hide)),
                    crate::word_as(kind)
                )
            );
        }
        index += 1;
    }
    if everything == 0 {
        let mut index: i32 = 0;
        while index < e.mem.i32(LOADED_CELLS_SETTING + SETTING_VALUE) {
            let cells = e.mem.u32(base.wrapping_add(TES_CELLS_3C));
            let cell = e
                .mem
                .u32(cells.wrapping_add((index as u32).wrapping_mul(4)));
            if cell != 0 && kind_on_grid(kind) {
                hide_cell_node(e, cell, kind, hide);
            }
            index += 1;
        }
    } else {
        let mut x = 0;
        while x < setting(e, GRIDS_TO_LOAD) {
            let mut y = 0;
            while y < setting(e, GRIDS_TO_LOAD) {
                let tes = e.global::<u32>(TES);
                let slot = typed_call!(FAMILY, 0x0045_7050, grid_cell(e, Ptr::new(tes), x, y));
                let cell = e.mem.u32(slot);
                if cell != 0 && kind_on_grid(kind) {
                    hide_cell_node(e, cell, kind, hide);
                }
                y += 1;
            }
            x += 1;
        }
    }
}

// Typed from 00457000
/// (`cdecl`.) Sets or clears the bit `kind` (mod 32) of the word at `011ca08c`.
pub fn set_kind_flag(e: &mut Engine, kind: u32, set: u8) {
    let bit = 1u32 << (kind & 0x1f);
    let flags = e.global::<u32>(KIND_FLAGS);
    let flags = if set != 0 { flags | bit } else { flags & !bit };
    e.set_global(KIND_FLAGS, flags);
}

// Typed from 00457050
/// (`thiscall`, `RET 8`.) The address of the grid's slot at (x, y).
pub fn grid_cell(e: &mut Engine, this: Ptr, x: u32, y: u32) -> u32 {
    let grid = tes_grid(e, this.addr());
    grid_slot(e, grid, x, y)
}

pub(super) fn current_interior(e: &mut Engine, tes: u32) -> u32 {
    typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, Ptr::new(tes))
    )
}

pub(super) fn setting_address(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, Ptr::new(setting))
    )
}

pub(super) fn setting_word(e: &mut Engine, setting: u32) -> u32 {
    let value = setting_address(e, setting);
    e.mem.u32(value)
}

// Typed from 00454380
pub fn set_world_toggle(e: &mut Engine, world: u32, value: u8) {
    const TOGGLE: u32 = 0x15;
    e.mem.set_u8(world.wrapping_add(TOGGLE), value);
}
