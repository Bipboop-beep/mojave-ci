//! The optional grid loader spreads border cells over frames. A run can switch between
//! translated and native entries before the next frame, a save or a load drains the queue.

use crate::Engine;

/// One pending cell, by the place the loop found it, never by its pointer: a cell can be unloaded while it waits
/// (the game's unload of every cell, `004539a0`, from `ClearCellsIfTargetNotLoaded`: a door, a `coc` or a teleport to
/// an unloaded place, which a player can start right after a border, or with the console or a menu open, while the
/// grid update waits), and the grid loader finds it again as the loop found it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridStepsCell {
    pub tes: u32,
    pub world_space: u32,
    pub x: i32,
    pub y: i32,
    /// The `0054bcf0` flag the loop would pass (1: the loading menu is not up).
    pub flag: u8,
}

/// A run's pending cells, in the loop's order. Keyed by the run's kernel (the same in every real thread's engine of
/// a run); a run is in the list once the row is on for it.
struct GridStepsRun {
    id: usize,
    pending: std::collections::VecDeque<GridStepsCell>,
}

static GRID_STEPS_RUNS: std::sync::Mutex<Vec<GridStepsRun>> = std::sync::Mutex::new(Vec::new());

/// How many runs have the row on (changed under [`GRID_STEPS_RUNS`]'s lock): with none, each call of the row's
/// entries is this one load, with no lock taken.
static GRID_STEPS_ON: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn with_grid_steps<R>(e: &Engine, f: impl FnOnce(&mut GridStepsRun) -> R) -> Option<R> {
    if GRID_STEPS_ON.load(std::sync::atomic::Ordering::Relaxed) == 0 {
        return None;
    }
    let id = e.kernel.id();
    let mut runs = GRID_STEPS_RUNS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    runs.iter_mut().find(|r| r.id == id).map(f)
}

/// Turns the row on for `e`'s run (the host's fixes row installs it).
pub fn grid_steps_turn_on(e: &Engine) {
    let id = e.kernel.id();
    let mut runs = GRID_STEPS_RUNS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if !runs.iter().any(|r| r.id == id) {
        runs.push(GridStepsRun {
            id,
            pending: std::collections::VecDeque::new(),
        });
        GRID_STEPS_ON.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Turns the row off for `e`'s run and drops what it had pending. A run is keyed by its kernel's address, which a
/// later engine can get again (a test binary makes many), so an engine that turned the row on turns it off before
/// it goes.
pub fn grid_steps_turn_off(e: &Engine) {
    let id = e.kernel.id();
    let mut runs = GRID_STEPS_RUNS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let before = runs.len();
    runs.retain(|r| r.id != id);
    if runs.len() < before {
        GRID_STEPS_ON.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Leaves the cell at `(x, y)` of `world_space` pending as a shift in play does (flag 1), when the row is on for
/// `e`'s run: for the tests, in other crates, of the entries that finish pending cells (a save's, a load's).
#[doc(hidden)]
pub fn grid_steps_leave_pending(e: &Engine, tes: u32, world_space: u32, x: i32, y: i32) {
    let pending = GridStepsCell {
        tes,
        world_space,
        x,
        y,
        flag: 1,
    };
    enqueue(e, pending);
}

/// Whether the row is on for `e`'s run.
pub fn grid_steps_on(e: &Engine) -> bool {
    with_grid_steps(e, |_| ()).is_some()
}

/// How many cells `e`'s run has pending.
pub fn grid_steps_pending(e: &Engine) -> usize {
    with_grid_steps(e, |r| r.pending.len()).unwrap_or(0)
}

pub fn enqueue(e: &Engine, pending: GridStepsCell) {
    with_grid_steps(e, |r| r.pending.push_back(pending));
}

pub fn take_next(e: &Engine) -> Option<GridStepsCell> {
    with_grid_steps(e, |r| r.pending.pop_front()).flatten()
}
