//! The cell-entry wait and the cells loaded ahead (`NV_CELL_ENTRY_WAIT`), a fix of the `fixes`
//! preset ([`crate::fixes`], docs/FIXES.md): **not 1:1 with FalloutNV.exe**; in the `vanilla`
//! preset nothing here runs.
//!
//! **What the original does.** When the player's parent cell changes while the model loader
//! (`011c3b3c`) still has queued references of the new cell (`00447950`: the cell's count at
//! `+0xa0` is positive), `PlayerCharacter::Update` (`0094391c`..`00943964`) re-prioritises every
//! queued reference (`00446b50`: the entered cell's 3D-critical ones to priority 0, the others to
//! `TES::GetCellPriority`, 1 near and 3 far) and then waits in the IO manager for priority 0
//! (`00c3dfa0`). In the same crossing `TES::UpdateCurrentGridCell` has queued the row of cells
//! three cells ahead of the cell just left (`004528ba`, `00452920`, `0045294a`, through
//! `005283c0`): a pre-load into the cell buffer, which the grid itself only needs at its next
//! shift (and there it cancels whatever is still queued, `005281f0`, and loads what is missing
//! itself). The exterior cell loader queues each of those tasks at priority 0 (its constructor
//! `00527c00` gives `00440540` a 0), and the walk only knows the model loader's references. So
//! the wait for the entered cell also waits for the whole row, loaded one cell after another on
//! the one loader thread, and in the key order of the priority-0 bucket the entered cell's own
//! work stands behind it: 45 ms in the base game, about 150 ms with large plugins, for 1.5 ms of
//! the entered cell's own loads (measure/smooth-200/BORDERS.md, runs fd-dg1 and fd-dg2).
//!
//! **What this does.** Registered over the walk (`00446b50`). With a cell (the cell entry; the
//! walk's other caller, `0094cfd6`, passes none and waits for nothing) it runs the translation's
//! walk and then walks the exterior cell loader's own tasks (the loader at `011c9618` is their
//! map; the same iteration `00528110` and `005282d0` make) the way the walk treats references:
//! a task whose priority byte (`0043cc60`) differs from the wanted one is requeued through its
//! own virtual (slot `0x1c`, `00440660`, `IOManager::RequeueTask` `00c3df40`). Wanted is the
//! priority of the task's cell, 1 or 3. A queued task has no cell yet (its data's cell word,
//! `+0xc`, is filled when it runs, `00528620`), so the priority is `TES::GetCellPriority`'s own
//! arithmetic (`00458ca8`..`00458db0`) on the task's coordinates ([`cell_priority_at`]; the
//! function itself needs a cell and keeps a one-cell cache, `011c3f00` and `011c3f04`, which the
//! row leaves as it is). A task at the entered cell's own coordinates is left at 0 and waited
//! for, as in the original. The manager's requeue refuses a task that is running or done
//! (`00c3e690`: state 3 and up), so only a task still queued moves; one already running when the
//! player crosses is waited for as before.
//!
//! The wait itself is the original's. It then covers the entered cell's priority-0 loads and
//! their post-processing, which is what the code after it was given before too; the row of cells
//! ahead loads right after, in the background, at the priority its references get.

use crate::fixes::Fix;
use engine::prelude::*;
use engine::units::fallout_shared::modelloader_p3::fn_00446b50;

/// The model loader's walk over its queued references at a cell entry.
pub const WALK: u32 = 0x0044_6b50;

/// The row in [`crate::fixes::FIXES`].
pub const FIX: Fix = Fix {
    name: "cell entry waits for its own cell",
    env: "NV_CELL_ENTRY_WAIT",
    addresses: &[WALK],
    summary: "crossing into a new outdoor cell no longer pauses for the row of cells loaded ahead: they load in the background, after what the cell entered needs",
    install,
};

/// The exterior cell loader (the pointer at `011c9618`; the object is the map of its tasks).
const CELL_LOADER: u32 = 0x011c_9618;
/// The loader map's walk, as `00528110` and `005282d0` make it: the iterator (`00528c70`, ended
/// by `00528800`), its done test, the next entry (key and counted pointer out), the counted
/// pointer's start and release, and the pointer's word.
const ITERATOR_CONSTRUCT: u32 = 0x0052_8c70;
const ITERATOR_DESTRUCT: u32 = 0x0052_8800;
const ITERATOR_IS_DONE: u32 = 0x006e_bde0;
const MAP_NEXT_ENTRY: u32 = 0x0090_6570;
const TASK_POINTER_CONSTRUCT: u32 = 0x0052_8cb0;
const TASK_POINTER_DESTRUCT: u32 = 0x0044_cbf0;
const TASK_POINTER_GET: u32 = 0x0055_9450;
/// An exterior cell task's data (`005285c0`): the cell's x at `+0`, its y at `+4`.
const TASK_DATA: u32 = 0x1c;
/// The priority byte of a task's key (`0043cc60`), and the task's requeue virtual (`00440660`
/// for an exterior cell task).
const TASK_PRIORITY: u32 = 0x0043_cc60;
const SLOT_REQUEUE: u32 = 0x1c;
/// A cell's interior flag and an exterior cell's coordinates (`TESObjectCELL::GetDataX` and
/// `GetDataY`, Xbox PDB).
const CELL_IS_INTERIOR: u32 = 0x0042_5fd0;
const CELL_GET_DATA_X: u32 = 0x0054_4c30;
const CELL_GET_DATA_Y: u32 = 0x0054_4c60;
/// `TES` (`011dea10`) and its grid centre (`iCurrentGridX`, `iCurrentGridY`, Xbox PDB).
const TES: u32 = 0x011d_ea10;
const GRID_X: u32 = 0x24;
const GRID_Y: u32 = 0x28;
/// The `uGridsToLoad` setting and the reader of a setting's value (`0043d4d0`).
const GRIDS_TO_LOAD: u32 = 0x011c_63cc;
const SETTING_VALUE: u32 = 0x0043_d4d0;
/// The C runtime's `abs` (`00ec7d40`).
const ABSOLUTE_VALUE: u32 = 0x00ec_7d40;

fn half_grid(e: &mut Engine) -> i32 {
    let value = e.call(SETTING_VALUE, &args![GRIDS_TO_LOAD]).u32();
    (e.mem.u32(value) >> 1) as i32
}

/// The priority `TES::GetCellPriority` (`00458be0`) gives an exterior cell at `x`, `y` when it
/// works it out (its branch for a cell with no position given, `00458ca8`..`00458db0`): the
/// cell's distance from the grid centre along each axis, the larger of the two as signed numbers
/// (`00458d21`: not the larger distance), its size times 10 plus 10 as a byte, 1 up to 20 and 3
/// above. Read with the same calls; the function's cache of the last cell asked is neither read
/// nor written.
pub fn cell_priority_at(e: &mut Engine, x: i32, y: i32) -> u32 {
    let tes = e.global::<u32>(TES);
    let half = half_grid(e);
    let grid_x = e.mem.u32(tes.wrapping_add(GRID_X)) as i32;
    let offset_x = x.wrapping_sub(grid_x.wrapping_sub(half));
    let half = half_grid(e);
    let grid_y = e.mem.u32(tes.wrapping_add(GRID_Y)) as i32;
    let offset_y = y.wrapping_sub(grid_y.wrapping_sub(half));
    let half = half_grid(e);
    let across = offset_x.wrapping_sub(half);
    let half = half_grid(e);
    let down = offset_y.wrapping_sub(half);
    let farther = if across > down { across } else { down };
    let distance = e.call(ABSOLUTE_VALUE, &args![farther]).i32();
    let scaled = distance.wrapping_mul(10).wrapping_add(10) as u8;
    if scaled > 0x14 {
        3
    } else {
        1
    }
}

/// Gives every exterior cell task but the entered cell's own the priority of its cell, through
/// the task's own requeue (module documentation).
pub fn requeue_cells_ahead(e: &mut Engine, entered: Ptr) {
    let loader = e.global::<u32>(CELL_LOADER);
    if loader == 0 {
        return;
    }
    // An interior cell has no place in the grid: no exterior task is its own.
    let own = if e.call(CELL_IS_INTERIOR, &args![entered]).bool() {
        None
    } else {
        let x = e.call(CELL_GET_DATA_X, &args![entered]).i32();
        let y = e.call(CELL_GET_DATA_Y, &args![entered]).i32();
        Some((x, y))
    };
    e.with_stack(16, |e, iterator| {
        e.call(ITERATOR_CONSTRUCT, &args![iterator]);
        while !e.call(ITERATOR_IS_DONE, &args![iterator]).bool() {
            e.with_stack(8, |e, item| {
                e.call(TASK_POINTER_CONSTRUCT, &args![item, 0u32]);
                let found = e
                    .call(
                        MAP_NEXT_ENTRY,
                        &args![loader, iterator, item.addr() + 4, item, 1u32],
                    )
                    .bool();
                if found {
                    let task = e.call(TASK_POINTER_GET, &args![item]).u32();
                    let data = e.mem.u32(task.wrapping_add(TASK_DATA));
                    let place = (
                        e.mem.u32(data) as i32,
                        e.mem.u32(data.wrapping_add(4)) as i32,
                    );
                    if Some(place) != own {
                        let wanted = cell_priority_at(e, place.0, place.1);
                        let current = u32::from(e.call(TASK_PRIORITY, &args![task]).u8());
                        if current != wanted {
                            e.vcall(task, SLOT_REQUEUE, &args![wanted]);
                        }
                    }
                }
                e.call(TASK_POINTER_DESTRUCT, &args![item]);
            });
        }
        e.call(ITERATOR_DESTRUCT, &args![iterator]);
    });
}

/// The walk with the row on: the translation's, then, at a cell entry, the cells ahead.
pub fn walk(e: &mut Engine, loader: Ptr, cell: Ptr) {
    fn_00446b50(e, loader, cell);
    if !cell.is_null() {
        requeue_cells_ahead(e, cell);
    }
}

/// Registers the walk.
pub fn install(e: &mut Engine) {
    e.register(WALK, |e, a| {
        walk(e, Ptr::new(a[0]), Ptr::new(a[1]));
        Ret::default()
    });
}

#[cfg(test)]
mod tests;
