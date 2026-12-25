//! Tests for `cell_entry_wait`.

use super::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// `ExteriorCellLoaderTask`'s vtable (`0102d028`) and its eight slots in the exe: the
/// destructor, run, finish, cancel, description, post-process, the key maker and the requeue.
const TASK_VTABLE: u32 = 0x0102_d028;
const TASK_SLOTS: [u32; 8] = [
    0x0052_7c40,
    0x0052_7cb0,
    0x0052_7ce0,
    0x0052_7d80,
    0x0052_7df0,
    0x0052_7d00,
    0x0043_db70,
    0x0044_0660,
];
const TASK_CONSTRUCT: u32 = 0x0052_7c00;
const TASK_STATE: u32 = 0x0c;
const TASK_KEY: u32 = 0x10;
/// The IO manager (`01202d98`), its real members used here (the bucket of a key `00c3e3a0`,
/// the add `00c3de80`) and the test's stand-ins for its map and its thread.
const IO_MANAGER: u32 = 0x0120_2d98;
const MANAGER_BUCKET: u32 = 0x00c3_e3a0;
const MANAGER_ADD: u32 = 0x00c3_de80;
const MANAGER_VTABLE: u32 = 0x00d0_0000;
const TEST_INSERT: u32 = 0x00d8_0010;
const TEST_REMOVE: u32 = 0x00d8_0014;
const TEST_THREAD_OF: u32 = 0x00d8_0058;
const SIGNAL_THREAD: u32 = 0x0044_2600;
/// The interlocked imports' slots: a test engine has no kernel bound to them.
const INTERLOCKED_COMPARE_EXCHANGE: u32 = 0x00fd_f1bc;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const MANAGER_COUNTS: u32 = 0x54;
const MANAGER_TOTAL: u32 = 0x58;
const MANAGER_MODE: u32 = 0x68;
const GET_CELL_PRIORITY: u32 = 0x0045_8be0;
const PRIORITY_CACHE: u32 = 0x011c_3f00;
const PRIORITY_CACHE_CELL: u32 = 0x011c_3f04;
/// A type-3 key's bucket is its priority times 7 (`00c3e3a0`).
const BUCKET_OF_PRIORITY_1: u32 = 7;
const BUCKET_OF_PRIORITY_3: u32 = 21;

type Keys = Rc<RefCell<Vec<u64>>>;

struct World {
    e: Box<Engine>,
    model_loader: u32,
    manager: u32,
    /// The keys the manager's map was asked to take out and to take in.
    removed: Keys,
    inserted: Keys,
    tasks: Rc<RefCell<Vec<u32>>>,
}

/// The game's globals, an IO manager whose map and thread are stand-ins (its bucket rule,
/// add, requeue and counts are the translations), an exterior cell loader and a model loader
/// whose maps hand out the test's tasks and nothing, the grid centre at (-10, 1) with
/// `uGridsToLoad` 5. `fix` installs the row.
fn world(fix: bool) -> World {
    let mut e = Box::new(Engine::new());
    e.map(0x011c_0000, 0x6_0000);
    e.put_vtable(TASK_VTABLE, &TASK_SLOTS);
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], value);
        value.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        value.into_ret()
    });
    e.register(INTERLOCKED_COMPARE_EXCHANGE, |e, a| {
        let old = e.mem.u32(a[0]);
        if old == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        old.into_ret()
    });

    let manager = e.mem.alloc(0x84);
    let mut slots = [0u32; 0x17];
    slots[0x10 / 4] = TEST_INSERT;
    slots[0x14 / 4] = TEST_REMOVE;
    slots[0x24 / 4] = MANAGER_BUCKET;
    slots[0x48 / 4] = MANAGER_ADD;
    slots[0x58 / 4] = TEST_THREAD_OF;
    e.put_vtable(MANAGER_VTABLE, &slots);
    e.mem.set_u32(manager, MANAGER_VTABLE);
    let counts = e.mem.alloc(4 * 0x78);
    e.mem.set_u32(manager + MANAGER_COUNTS, counts);
    let threads = e.mem.alloc(4);
    e.mem.set_u32(manager + 0x50, threads);
    e.mem.set_u32(manager + MANAGER_MODE, 6);
    e.mem.set_u32(IO_MANAGER, manager);
    let removed: Keys = Rc::default();
    let inserted: Keys = Rc::default();
    let log = removed.clone();
    e.register_double(TEST_REMOVE, move |_, a| {
        log.borrow_mut()
            .push(u64::from(a[1]) | u64::from(a[2]) << 32);
        1u32.into_ret()
    });
    let log = inserted.clone();
    e.register_double(TEST_INSERT, move |_, a| {
        log.borrow_mut()
            .push(u64::from(a[1]) | u64::from(a[2]) << 32);
        1u32.into_ret()
    });
    e.register(TEST_THREAD_OF, |_, _| 0u32.into_ret());
    e.register(SIGNAL_THREAD, |_, _| Ret::default());

    let tes = e.mem.alloc(0x100);
    e.mem.set_u32(tes + GRID_X, -10i32 as u32);
    e.mem.set_u32(tes + GRID_Y, 1);
    e.mem.set_u32(TES, tes);
    e.mem.set_u32(GRIDS_TO_LOAD + 4, 5);

    // The two maps: the cell loader's hands out the tasks, each with a count taken as the
    // real map's iteration takes one; the model loader's has no queued reference.
    let cell_loader = e.mem.alloc(0x40);
    e.mem.set_u32(CELL_LOADER, cell_loader);
    let model_loader = e.mem.alloc(0x10);
    let references = e.mem.alloc(0x40);
    e.mem.set_u32(model_loader + 8, references);
    let tasks: Rc<RefCell<Vec<u32>>> = Rc::default();
    let handed = Rc::new(Cell::new(0usize));
    let list = tasks.clone();
    e.register_double(MAP_NEXT_ENTRY, move |e, a| {
        let next = if a[0] == cell_loader {
            list.borrow().get(handed.get()).copied()
        } else {
            None
        };
        let Some(task) = next else {
            handed.set(0);
            let flags = e.mem.u8(a[1] + 0x0c);
            e.mem.set_u8(a[1] + 0x0c, flags | 2);
            return 0u32.into_ret();
        };
        handed.set(handed.get() + 1);
        let data = e.mem.u32(task + TASK_DATA);
        let key = e.mem.u32(data) << 16 | e.mem.u32(data + 4) & 0xffff;
        e.mem.set_u32(a[2], key);
        e.mem.set_u32(a[3], task);
        let count = e.mem.u32(task + 8);
        e.mem.set_u32(task + 8, count + 1);
        1u32.into_ret()
    });
    if fix {
        install(&mut e);
    }
    World {
        e,
        model_loader,
        manager,
        removed,
        inserted,
        tasks,
    }
}

impl World {
    /// An exterior cell task for the cell at `x`, `y`, made by the exe's constructor
    /// (priority 0), held by the loader's map and queued with the manager; then put into
    /// `state` (1 queued, 3 running, 5 done).
    fn task(&mut self, x: i32, y: i32, state: u32) -> u32 {
        let e = &mut self.e;
        let data = e.mem.alloc(0x14);
        e.mem.set_u32(data, x as u32);
        e.mem.set_u32(data + 4, y as u32);
        let task = e.mem.alloc(0x20);
        let loader = e.mem.u32(CELL_LOADER);
        e.call(TASK_CONSTRUCT, &args![task, loader, data]);
        // The map's own count of the task.
        e.mem.set_u32(task + 8, 1);
        e.vcall(self.manager, 0x48, &args![task]);
        assert_eq!(e.mem.u32(task + TASK_STATE), 1);
        e.mem.set_u32(task + TASK_STATE, state);
        self.tasks.borrow_mut().push(task);
        task
    }

    /// An exterior cell at `x`, `y`, or an interior cell.
    fn cell(&mut self, place: Option<(i32, i32)>) -> u32 {
        let e = &mut self.e;
        let cell = e.mem.alloc(0x100);
        match place {
            Some((x, y)) => {
                let data = e.mem.alloc(8);
                e.mem.set_u32(data, x as u32);
                e.mem.set_u32(data + 4, y as u32);
                e.mem.set_u32(cell + 0x48, data);
            }
            None => e.mem.set_u8(cell + 0x24, 1),
        }
        cell
    }

    fn enter(&mut self, cell: u32) {
        self.e.call(WALK, &args![self.model_loader, cell]);
    }

    fn key(&self, task: u32) -> u64 {
        self.e.mem.u64(task + TASK_KEY)
    }

    fn priority(&self, task: u32) -> u32 {
        (self.key(task) >> 16) as u32 & 0xff
    }

    fn state(&self, task: u32) -> u32 {
        self.e.mem.u32(task + TASK_STATE)
    }

    fn bucket(&self, index: u32) -> u32 {
        let counts = self.e.mem.u32(self.manager + MANAGER_COUNTS);
        self.e.mem.u32(counts + 4 * index)
    }
}

/// The player crosses west from (-10, 1) into (-11, 1): the row three cells ahead of the
/// cell left is x = -13, y = -1..3, queued at priority 0.
fn row(w: &mut World) -> Vec<u32> {
    (-1..=3).map(|y| w.task(-13, y, 1)).collect()
}

#[test]
fn the_queued_cells_ahead_get_their_cells_priority() {
    let mut w = world(true);
    let row = row(&mut w);
    let own = w.task(-11, 1, 1);
    let running = w.task(-12, 1, 3);
    let done = w.task(-12, 2, 5);
    let before: Vec<u64> = w.tasks.borrow().iter().map(|t| w.key(*t)).collect();
    assert!(w.tasks.borrow().iter().all(|t| w.priority(*t) == 0));
    assert_eq!(w.bucket(0), 8);
    w.e.mem.set_u32(PRIORITY_CACHE, 0x1234);
    w.e.mem.set_u32(PRIORITY_CACHE_CELL, 0x5678);
    let queued_before = w.inserted.borrow().len();
    let entered = w.cell(Some((-11, 1)));

    w.enter(entered);

    // The row: 3 at its two ends and 1 between, as GetCellPriority answers for those cells
    // (the larger of -3 across and -2..2 down, signed); each still queued, under a new key.
    let after: Vec<u32> = row.iter().map(|t| w.priority(*t)).collect();
    assert_eq!(after, [3, 1, 1, 1, 3]);
    assert!(row.iter().all(|t| w.state(*t) == 1));
    // Taken out of the manager's map under the old keys, in the map's order, and put back.
    assert_eq!(*w.removed.borrow(), before[..5]);
    let requeued = w.inserted.borrow()[queued_before..].to_vec();
    let now: Vec<u64> = row.iter().map(|t| w.key(*t)).collect();
    assert_eq!(requeued, now);
    // The manager's counts follow: 5 left the priority-0 bucket the wait looks at.
    assert_eq!(w.bucket(0), 3);
    assert_eq!(w.bucket(BUCKET_OF_PRIORITY_1), 3);
    assert_eq!(w.bucket(BUCKET_OF_PRIORITY_3), 2);
    assert_eq!(w.e.mem.u32(w.manager + MANAGER_TOTAL), 8);
    // The entered cell's own task, a running one and a finished one: as they were.
    for (task, state, index) in [(own, 1, 5), (running, 3, 6), (done, 5, 7)] {
        assert_eq!(w.key(task), before[index]);
        assert_eq!(w.state(task), state);
    }
    // Every count taken while walking was given back.
    assert!(w.tasks.borrow().iter().all(|t| w.e.mem.u32(*t + 8) == 1));
    // GetCellPriority's cache was not touched.
    assert_eq!(w.e.mem.u32(PRIORITY_CACHE), 0x1234);
    assert_eq!(w.e.mem.u32(PRIORITY_CACHE_CELL), 0x5678);
}

/// Vanilla: the walk is the translation's, and no cell task moves.
#[test]
fn without_the_row_nothing_changes() {
    let mut w = world(false);
    row(&mut w);
    w.task(-11, 1, 1);
    w.task(-12, 1, 3);
    let before: Vec<u64> = w.tasks.borrow().iter().map(|t| w.key(*t)).collect();
    let queued_before = w.inserted.borrow().len();
    let entered = w.cell(Some((-11, 1)));
    w.enter(entered);
    let after: Vec<u64> = w.tasks.borrow().iter().map(|t| w.key(*t)).collect();
    assert_eq!(after, before);
    assert!(w.removed.borrow().is_empty());
    assert_eq!(w.inserted.borrow().len(), queued_before);
    assert_eq!(w.bucket(0), 7);
}

/// The walk's other caller (`0094cfd6`) passes no cell and waits for nothing: the cell tasks
/// stay. An interior cell entered has no task of its own: every queued one gets its
/// priority, one at (0, 0), which an interior's missing coordinates read as, included.
#[test]
fn no_cell_and_an_interior_cell() {
    let mut w = world(true);
    let row = row(&mut w);
    let origin = w.task(0, 0, 1);
    w.enter(0);
    assert!(w.removed.borrow().is_empty());
    assert!(w.tasks.borrow().iter().all(|t| w.priority(*t) == 0));

    let interior = w.cell(None);
    w.enter(interior);
    let after: Vec<u32> = row.iter().map(|t| w.priority(*t)).collect();
    assert_eq!(after, [3, 1, 1, 1, 3]);
    assert_eq!(w.priority(origin), 3);
    assert_eq!(w.removed.borrow().len(), 6);
}

/// A second entry finds the row at its priorities and requeues nothing; a task that then
/// runs is left alone by a later entry that would want another priority.
#[test]
fn a_task_at_its_priority_or_running_is_not_requeued() {
    let mut w = world(true);
    let row = row(&mut w);
    let entered = w.cell(Some((-11, 1)));
    w.enter(entered);
    assert_eq!(w.removed.borrow().len(), 5);
    let keys: Vec<u64> = row.iter().map(|t| w.key(*t)).collect();
    w.enter(entered);
    assert_eq!(w.removed.borrow().len(), 5);
    // The loader thread takes the first (state 3); the grid centre moves into the row, at
    // (-13, 2), where every cell of it would be priority 1: the two ends want another.
    w.e.mem.set_u32(row[0] + TASK_STATE, 3);
    let tes = w.e.mem.u32(TES);
    w.e.mem.set_u32(tes + GRID_X, -13i32 as u32);
    w.e.mem.set_u32(tes + GRID_Y, 2);
    w.enter(entered);
    assert_eq!(w.key(row[0]), keys[0]);
    assert_eq!(w.state(row[0]), 3);
    assert_eq!(w.priority(row[4]), 1);
    assert_eq!(w.removed.borrow().len(), 6);
}

/// [`cell_priority_at`] is `TES::GetCellPriority`'s answer for a cell at those coordinates,
/// for every cell around the centre and both grid sizes (the function's cache emptied before
/// each question, so it works the answer out).
#[test]
fn the_priority_is_get_cell_prioritys() {
    let mut w = world(false);
    let tes = w.e.mem.u32(TES);
    for grid in [5u32, 7] {
        w.e.mem.set_u32(GRIDS_TO_LOAD + 4, grid);
        for x in -15..=-5 {
            for y in -5..=7 {
                let cell = w.cell(Some((x, y)));
                w.e.mem.set_u32(PRIORITY_CACHE_CELL, 0);
                let games = w.e.call(GET_CELL_PRIORITY, &args![tes, cell, 0u32]).u32();
                assert_eq!(cell_priority_at(&mut w.e, x, y), games, "{x}, {y}");
            }
        }
    }
    // Far enough for the byte to wrap (25 cells: 260 as a byte is 4), as the game's does.
    let cell = w.cell(Some((15, 1)));
    w.e.mem.set_u32(PRIORITY_CACHE_CELL, 0);
    let games = w.e.call(GET_CELL_PRIORITY, &args![tes, cell, 0u32]).u32();
    assert_eq!((cell_priority_at(&mut w.e, 15, 1), games), (1, 1));
}
