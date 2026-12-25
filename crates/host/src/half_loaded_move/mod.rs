//! A half-loaded actor's process level change (`NV_HALF_LOADED_MOVE`), a fix of the `fixes`
//! preset ([`crate::fixes`], docs/FIXES.md): **not 1:1 with FalloutNV.exe**; in the `vanilla`
//! preset nothing here runs.
//!
//! **What the original does.** When a cell's references are loaded with their saved changes
//! (`BGSSaveLoadGame::LoadCell`, `00849b10`, on a loading thread), each changed actor gets two
//! passes. The first (`BGSSaveLoadGame::LoadForm`, `008495d0`) runs the actor's `LoadGame`
//! (`MobileObject::LoadGame` for a form buffer, `00932a00`), whose last step is the process's own
//! (vtable `+0x554`): every *reference* the process holds is stored as its saved form id, to be
//! found later. The second pass (`008492b0`) runs `InitLoadGame` (`00932b70`, then the process's
//! vtable `+0x55c`), which looks the ids up and stores the references (and marks the target
//! targeted, reserves its marker). Between the two, another loading thread can move the same actor
//! to another process level: finishing its 3D it sets its animation (`TESObjectREFR::SetAnimation`,
//! `00572e50`), which moves a middle-low or low actor to the high process (`00881d30`). The move
//! copies the old process into the new one and then works on the new one, and on the way follows
//! the saved ids as objects: the low level's copy (`00907510`) passes the target to `SetTarget`,
//! which marks it targeted through it (`TESObjectREFR::SetTargeted`, the flags at `id + 8`), then
//! `HighProcess::SetLastSeenLocation` (`008f6ea0`, the new process's vtable `+0x48`, from
//! `00882466`) reads the "target"'s vtable from `[id]` and calls through it. For an id such as
//! `0x0015413d` that is a word of low memory taken as a vtable: the original's own crash. The
//! port stopped one read earlier (the maintainer's run of 2026-11-09, "moving too fast": `read of
//! unmapped memory at 00154145 (in 00564db0 < 0091ea40 < 00907510 < 008d0660 < 00881d30 <
//! 00931920)`, on a loading thread). A recording of the original on the same fast route showed the
//! same interleaving (`LoadGame`, the other thread's `SetAnimation` and move to high, then
//! `InitLoadGame`, for one actor), with no target that time.
//!
//! **What this does.** It knows the gap as it is: from the return of the actor's `LoadGame` to
//! the start of its `InitLoadGame` (not the form flag `0x200000`, which `LoadForm` sets before
//! `LoadGame` begins: `LoadGame`'s own level change, `009319c0`, runs while the fields are still
//! references). A level change (`00881d30`, `00882b90`, `00883240`, `00883800`) of an actor in the
//! gap first takes the saved ids out of its process ([`SAVED_FIELDS`], [`SAVED_PACKAGES`]): the
//! fields read 0, the ordinary "no target, no furniture" state, so the whole move runs as the
//! translation's own for an actor without them (as in the recorded race). After it each id goes
//! back where the original's copy would have put it: into the new process at the same place when
//! the copy carries that field from the old level to the new one (and the field is still 0), and
//! nowhere when the copy drops it (the old process is deleted with it, as in the original); with
//! no new process, back into the old one. The second pass then resolves them as in a load without
//! the move: the target is marked and its marker reserved once. A package's id and its "still an
//! id" flag (bit 0 of `+0x14`, which `ActorPackage::MoveTo` leaves behind) and its target (`+8`)
//! go with the package. If the second pass reaches the actor while its move still runs, it puts
//! the ids back first; the move then puts back nothing.
//!
//! **A move during the load itself** (the maintainer's crash of 2026-12-01, walking east of
//! Goodsprings with real threads). `MobileObject::LoadGame` reads the saved level byte, sets the
//! process to that level (`009319c0`), runs the reference's own load (`005623d0`) and the mobile
//! fields, and last runs the process's load through its vtable (`+0x554`), which reads the data the
//! saved level's class wrote. A move to another level in between (another thread's, or the loading
//! thread's own from inside the reference's load: `TESObjectCELL::AddReference`, `00548230`, moves
//! an actor added to a loaded cell to the high or middle-high process) makes that last step the new
//! class's: a high process read a low one's bytes, `MiddleHighProcess::LoadGame` (`00927000`)
//! took a later byte as its id list's count and added 8-byte list nodes until the process died
//! (16 million of them in a few seconds). Moves still run when asked, on the thread asking, as in
//! the original. The row registers `00932a00` itself ([`mobile_load_game`]: the translation's
//! calls, the saved level kept) and guards only its last step ([`process_load`]): under the
//! actor's entry, which every level change also holds while it runs ([`guarded_level_change`]),
//! the process load runs only when no move is under way and the process is still at the saved
//! level; then a level change from another thread waits for it (microseconds, the game's own
//! `Sleep(0)`, at most [`MOVE_WAIT_LIMIT`]). Otherwise the actor was moved during the load: the
//! saved bytes are read into a scratch process of the saved class ([`scratch_process_load`]), so
//! `Actor::LoadGame` (`008ab3a0`) goes on reading its own fields in step, and the actor keeps its
//! new process, whose own fields the saved data does not fill. The scratch is not the actor's
//! process and is in no process list, but its load is the exe's and does what an unmoved load
//! does beyond the process: a created package it reads becomes a global form, and a saved
//! middle-high or high class acts on the actor itself (its saved weapon equipped, its animation
//! and character controller data queued for its 3D). The log says so every time, naming the
//! actor, the mover and both levels. The guarantee is against the four level changes only: other
//! writers of the actor's process (`Resurrect`, the delete paths) keep the original's races. The
//! original has the same window: the cell loader runs `00932a00` on its own thread while the model
//! loader's thread and main move actors, and `AddReference` moves on the loading thread itself;
//! the port's slower code most likely widens it (not measured).

use crate::fixes::Fix;
use engine::prelude::*;
use engine::units::fallout_ai::actor::{fn_00881d30, fn_00882b90, fn_00883240, fn_00883800};
use engine::units::fallout_ai::mobileobject::fn_00932b70;
use engine::units::fallout_misc::bgssaveloadgame::fn_008492b0;
use std::collections::HashMap;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

/// The four process level changes (to the high, low, middle-low and middle-high process).
pub const LEVEL_CHANGES: [u32; 4] = [0x0088_1d30, 0x0088_2b90, 0x0088_3240, 0x0088_3800];
/// The level each of [`LEVEL_CHANGES`] moves to (the process level word: 0 high, 1 middle-high,
/// 2 middle-low, 3 low).
const LEVEL_CHANGE_TO: [i32; 4] = [0, 3, 2, 1];
/// `MobileObject::LoadGame` and `InitLoadGame` for a form buffer (Xbox PDB `_ov2`).
pub const LOAD_GAME: u32 = 0x0093_2a00;
pub const INIT_LOAD_GAME: u32 = 0x0093_2b70;
/// `BGSSaveLoadGame`'s second pass over the loaded buffers (each form's `InitLoadGame`, then
/// `FinishLoadGame`).
pub const SECOND_PASS: u32 = 0x0084_92b0;

/// The row in [`crate::fixes::FIXES`].
pub const FIX: Fix = Fix {
    name: "half-loaded actor's level change",
    env: "NV_HALF_LOADED_MOVE",
    addresses: &[
        LEVEL_CHANGES[0],
        LEVEL_CHANGES[1],
        LEVEL_CHANGES[2],
        LEVEL_CHANGES[3],
        LOAD_GAME,
        INIT_LOAD_GAME,
        SECOND_PASS,
    ],
    summary: "an actor moved to another AI level while its saved data loads keeps its saved references for the second pass instead of following them",
    install,
};

/// `Actor`'s process (`pCurrentProcess`, the word at +0x68 `00881d30` reads) and the
/// process's level word (`0045cd60`: 0 high, 1 middle-high, 2 middle-low, 3 low).
const ACTOR_PROCESS: u32 = 0x68;
const PROCESS_LEVEL: u32 = 0x28;

/// A process field the first pass leaves as a saved id: its offset, the lowest level that has
/// it (`level <= has`), and whether the level copy (`BaseProcess::Copy`, `008d0660`) takes it
/// from the old process to the new one.
struct SavedField {
    offset: u32,
    has: i32,
    copied: bool,
}

const fn field(offset: u32, has: i32, copied: bool) -> SavedField {
    SavedField {
        offset,
        has,
        copied,
    }
}

/// The process words each level's `LoadGame` (form buffer) stores as saved ids and its
/// `InitLoadGame` resolves. Low (`00910630` / `00910820`): the target `+0x40` (copied by
/// `00907510` through `SetTarget`), `+0x44`, `+0x48`, `+0x54` (not copied). Middle-low
/// (`0092eaa0`): none. Middle-high (`00927000` / `009278d0`): `+0x158` and the furniture `+0x140`
/// and `+0x164` (copied by `MiddleHighCopy`, `00914c60`), `+0x160`, `+0x1bc` (not copied). High
/// (`008fce90` / `008fdbd0`): `+0x30c`, `+0x2a4`, `+0x3f0`, `+0x41c`, `+0x370`, `+0x2ac` and the six
/// head-tracking targets `+0x3f8`..`+0x40c` (`HighProcess::HighCopy`, `008d9fa0`, runs only from a
/// high process to a high one, which no level change makes). The id lists (`+0x6c` low; `+0xc8`,
/// the active effects `+0x1b8` and the queued items `+0x230` middle-high; `+0x38c`, `+0x394`,
/// `+0x264`, the detection states high) stay where they are (module documentation of the PR).
const SAVED_FIELDS: &[SavedField] = &[
    field(0x40, 3, true),
    field(0x44, 3, false),
    field(0x48, 3, false),
    field(0x54, 3, false),
    field(0x140, 1, true),
    field(0x158, 1, true),
    field(0x164, 1, true),
    field(0x160, 1, false),
    field(0x1bc, 1, false),
    field(0x2a4, 0, false),
    field(0x2ac, 0, false),
    field(0x30c, 0, false),
    field(0x370, 0, false),
    field(0x3f0, 0, false),
    field(0x3f8, 0, false),
    field(0x3fc, 0, false),
    field(0x400, 0, false),
    field(0x404, 0, false),
    field(0x408, 0, false),
    field(0x40c, 0, false),
    field(0x41c, 0, false),
];

/// The packages in a process (`ActorPackage`, `008c6730` / `008c6970`): the current one at `+4`
/// (moved by the low copy) and the middle-high run-once one at `+0xe4` (moved by
/// `MiddleHighCopy`). Their saved ids: the target `+8`, and the package `+0` when bit 0 of `+0x14`
/// says it is still an id (a created package).
const SAVED_PACKAGES: &[SavedField] = &[field(0x04, 3, true), field(0xe4, 1, true)];
const PACKAGE_TARGET: u32 = 8;
const PACKAGE_FLAGS: u32 = 0x14;
const PACKAGE_STILL_AN_ID: u32 = 1;

/// The ids taken out of one process.
#[derive(Debug, Default, Clone)]
struct Parked {
    /// The process they came from.
    process: u32,
    /// (offset, id) of the fields.
    fields: Vec<(u32, u32)>,
    /// (package offset, the package's id when it is still one, its target id).
    packages: Vec<(u32, Option<u32>, u32)>,
}

#[derive(Debug)]
enum Gap {
    /// `LoadGame` returned; `InitLoadGame` has not begun.
    Open,
    /// A level change runs with the ids taken out.
    Moving(Parked),
}

type Key = (usize, u32);

fn gaps() -> MutexGuard<'static, HashMap<Key, Gap>> {
    static GAPS: OnceLock<Mutex<HashMap<Key, Gap>>> = OnceLock::new();
    GAPS.get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
}

fn level(e: &Engine, process: u32) -> i32 {
    e.mem.u32(process.wrapping_add(PROCESS_LEVEL)) as i32
}

/// Takes the saved ids out of `process` (they read 0 after).
fn park(e: &mut Engine, process: u32) -> Parked {
    let mut parked = Parked {
        process,
        ..Parked::default()
    };
    let at = level(e, process);
    for f in SAVED_FIELDS.iter().filter(|f| at <= f.has) {
        let id = e.mem.u32(process + f.offset);
        if id != 0 {
            parked.fields.push((f.offset, id));
            e.mem.set_u32(process + f.offset, 0);
        }
    }
    for p in SAVED_PACKAGES.iter().filter(|p| at <= p.has) {
        let package = process + p.offset;
        let flags = e.mem.u32(package + PACKAGE_FLAGS);
        let id = (flags & PACKAGE_STILL_AN_ID != 0).then(|| e.mem.u32(package));
        let target = e.mem.u32(package + PACKAGE_TARGET);
        if id.is_some() || target != 0 {
            parked.packages.push((p.offset, id, target));
            if id.is_some() {
                e.mem.set_u32(package, 0);
                e.mem
                    .set_u32(package + PACKAGE_FLAGS, flags & !PACKAGE_STILL_AN_ID);
            }
            e.mem.set_u32(package + PACKAGE_TARGET, 0);
        }
    }
    parked
}

/// Puts the ids back into `process`: every one when it is the process they came from, else only
/// those the level copy takes from their level to `process`'s; never over a word that is no
/// longer 0.
fn unpark(e: &mut Engine, parked: &Parked, process: u32) {
    if process == 0 {
        return;
    }
    let same = process == parked.process;
    let to = level(e, process);
    let from = if same { to } else { level(e, parked.process) };
    let goes = |offset: u32, table: &[SavedField]| {
        table
            .iter()
            .find(|f| f.offset == offset)
            .is_some_and(|f| same || (f.copied && from <= f.has && to <= f.has))
    };
    for &(offset, id) in &parked.fields {
        if goes(offset, SAVED_FIELDS) && e.mem.u32(process + offset) == 0 {
            e.mem.set_u32(process + offset, id);
        }
    }
    for &(offset, id, target) in &parked.packages {
        if !goes(offset, SAVED_PACKAGES) {
            continue;
        }
        let package = process + offset;
        if let Some(id) = id {
            if e.mem.u32(package) == 0 {
                e.mem.set_u32(package, id);
                let flags = e.mem.u32(package + PACKAGE_FLAGS);
                e.mem
                    .set_u32(package + PACKAGE_FLAGS, flags | PACKAGE_STILL_AN_ID);
            }
        }
        if target != 0 && e.mem.u32(package + PACKAGE_TARGET) == 0 {
            e.mem.set_u32(package + PACKAGE_TARGET, target);
        }
    }
}

/// What the row knows of an actor while a thread moves it or loads its saved data (one entry per
/// run and actor, removed when nothing is under way).
#[derive(Debug, Default)]
struct ActorGuard {
    /// `LoadGame` runs (`00932a00`) under way for the actor.
    in_load: u32,
    /// Level changes under way.
    moving: u32,
    /// The last thread that moved the actor while a load was under way, and the level it moved
    /// it to.
    mover: Option<(String, i32)>,
    /// The threads running the actor's process load (`+0x554`), one entry per load under way:
    /// their tags and names.
    process_loads: Vec<(u64, String)>,
}

impl ActorGuard {
    fn idle(&self) -> bool {
        self.in_load == 0 && self.moving == 0 && self.process_loads.is_empty()
    }
}

fn guards() -> MutexGuard<'static, HashMap<Key, ActorGuard>> {
    static GUARDS: OnceLock<Mutex<HashMap<Key, ActorGuard>>> = OnceLock::new();
    GUARDS
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
}

/// Runs `f` on the actor's entry, then drops the entry when nothing is under way.
fn with_guard<R>(key: Key, f: impl FnOnce(&mut ActorGuard) -> R) -> R {
    let mut guards = guards();
    let entry = guards.entry(key).or_default();
    let result = f(entry);
    if entry.idle() {
        guards.remove(&key);
    }
    result
}

fn this_thread() -> u64 {
    THREAD_TAG.with(|t| *t)
}

fn thread_name() -> String {
    std::thread::current()
        .name()
        .unwrap_or("a thread with no name")
        .to_string()
}

/// A run's counts for the log: level changes that waited for a process load, how long in all and
/// at most, and process loads skipped.
#[derive(Debug, Default)]
struct RunCounts {
    waits: u64,
    waited: Duration,
    longest: Duration,
    skips: u64,
}

fn run_counts() -> MutexGuard<'static, HashMap<usize, RunCounts>> {
    static COUNTS: OnceLock<Mutex<HashMap<usize, RunCounts>>> = OnceLock::new();
    COUNTS
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
}

/// The game's `Sleep` (`0040fca0`, one stack word: milliseconds), as its own waits call it
/// (`005289b0`).
const SLEEP: u32 = 0x0040_fca0;
/// The longest a level change waits for another thread's process load of the same actor (which
/// takes microseconds): past it the move goes ahead, said in the log each time.
pub const MOVE_WAIT_LIMIT: Duration = Duration::from_millis(250);
/// The most wait lines a run logs one by one (then every 64th, with the totals).
const WAITS_LOGGED: u64 = 64;

/// The level change `LEVEL_CHANGES[index]` of `actor` as the row runs it: when it was asked for, on
/// the thread asking, as in the original. It does not start while another thread runs the
/// actor's process load (`+0x554`, [`process_load`]): it waits for that, with the game's own
/// `Sleep(0)`, for at most [`MOVE_WAIT_LIMIT`]. While it runs, that load does not start (the
/// check of the level and the swap of the process are atomic). Then it runs with the saved ids
/// taken out in the gap ([`level_change`]).
fn guarded_level_change(e: &mut Engine, index: usize, actor: u32) -> bool {
    guarded_level_change_within(e, index, actor, MOVE_WAIT_LIMIT)
}

/// [`guarded_level_change`] with the wait's limit given.
fn guarded_level_change_within(e: &mut Engine, index: usize, actor: u32, limit: Duration) -> bool {
    let key = (e.kernel.id(), actor);
    let me = this_thread();
    let to = LEVEL_CHANGE_TO[index];
    let mut started: Option<Instant> = None;
    loop {
        let loader = with_guard(key, |g| {
            match g.process_loads.iter().find(|(tag, _)| *tag != me) {
                Some((_, name)) => Some(name.clone()),
                None => {
                    g.moving += 1;
                    if g.in_load > 0 {
                        g.mover = Some((thread_name(), to));
                    }
                    None
                }
            }
        });
        let Some(loader) = loader else { break };
        let start = *started.get_or_insert_with(Instant::now);
        if start.elapsed() >= limit {
            eprintln!(
                "half-loaded actor's level change: actor {actor:08x}'s move to level {to} by \
                 \"{}\" waited {} ms for \"{loader}\"'s load of its process and went ahead: that \
                 process may be freed under the load",
                thread_name(),
                limit.as_millis()
            );
            with_guard(key, |g| g.moving += 1);
            break;
        }
        e.call(SLEEP, &args![0u32]);
    }
    if let Some(start) = started {
        note_wait(e, actor, to, start.elapsed());
    }
    struct MoveDone(Key);
    impl Drop for MoveDone {
        fn drop(&mut self) {
            with_guard(self.0, |g| g.moving = g.moving.saturating_sub(1));
        }
    }
    let _done = MoveDone(key);
    level_change(e, actor, |e| {
        let this = Ptr::new(actor);
        match index {
            0 => fn_00881d30(e, this),
            1 => fn_00882b90(e, this),
            2 => fn_00883240(e, this),
            _ => fn_00883800(e, this),
        }
    })
}

/// Counts one wait in the run's totals and logs it (the first [`WAITS_LOGGED`], then every
/// 64th), with the run's count, total and longest so far.
fn note_wait(e: &Engine, actor: u32, to: i32, waited: Duration) {
    let (n, total, longest) = {
        let mut counts = run_counts();
        let c = counts.entry(e.kernel.id()).or_default();
        c.waits += 1;
        c.waited += waited;
        c.longest = c.longest.max(waited);
        (c.waits, c.waited, c.longest)
    };
    if n <= WAITS_LOGGED || n % 64 == 0 {
        eprintln!(
            "half-loaded actor's level change: actor {actor:08x}'s move to level {to} by \"{}\" \
             waited {:.3} ms for another thread's load of its process; this run: {n} waits, \
             {:.3} ms in all, the longest {:.3} ms",
            thread_name(),
            waited.as_secs_f64() * 1e3,
            total.as_secs_f64() * 1e3,
            longest.as_secs_f64() * 1e3
        );
    }
}

/// `operator new` (`00401000`) and, by level, the size and constructor `009320e0` makes a process
/// of that level with (high, middle-high, middle-low, low).
const OPERATOR_NEW: u32 = 0x0040_1000;
const PROCESS_MAKERS: [(u32, u32); 4] = [
    (0x46c, 0x008d_7510),
    (0x25c, 0x0091_3fe0),
    (200, 0x0092_c950),
    (0xb4, 0x0090_6dc0),
];

/// Reads the actor's saved process data (saved at level `saved`) into a scratch process of that
/// level, so the buffer's position ends where an unmoved load leaves it and `Actor::LoadGame`
/// (`008ab3a0`) reads its own fields next. False when no process data was saved (level -1).
///
/// The scratch is not the actor's process and no process list holds it (the constructors add it
/// to none; `InitLoadGame`, which marks targets and reserves markers, never runs on it). Its load
/// (`+0x554`) is the exe's, and reaches past the scratch as an unmoved load does: every level's
/// `BaseProcess::LoadGame` (`008d0f90`) runs `ActorPackage::LoadGame` (`008c6730`), which makes a
/// saved created package a new form (`TESPackage::CreatePackage`, `00670b90`: in the global form
/// map, the saved id mapped to it by `AddChangedFormID`, `0084aa30`) that only the scratch then
/// holds; a saved middle-high or high class's load (`MiddleHighProcess::LoadGame`, `00927000`)
/// takes the actor from the buffer and acts on it: with its change flags and inventory it sets the
/// scratch's weapon and, with the actor's 3D, sets the ammunition on the actor's real process and
/// equips the saved weapon on the actor, may clear the actor's knock state, and queues the actor's
/// animation and (high) character controller data, applied later to whatever 3D the actor has.
/// Each is what the same load does on the actor's own process; how many bytes each class's load
/// reads depends only on the buffer's version and change flags, not on the process object (by
/// reading the four loads, `00910630`, `0092eaa0`, `00927000`, `008fce90`).
///
/// It is never freed: its saved-id words and id lists hold ids, which its destructor would treat as
/// pointers. Each occurrence keeps the scratch block and what its constructor and load allocated:
/// a few KB (lists, the active effects, a dialogue item, the package data, a created package).
fn scratch_process_load(e: &mut Engine, buffer: u32, saved: i32) -> bool {
    let Some(&(size, make)) = usize::try_from(saved)
        .ok()
        .and_then(|level| PROCESS_MAKERS.get(level))
    else {
        return false;
    };
    let block = e.call(OPERATOR_NEW, &args![size]).u32();
    if block == 0 {
        return false;
    }
    e.call(make, &args![block]);
    e.vcall(block, PROCESS_LOAD_GAME_SLOT, &args![buffer]);
    true
}

/// `00932a00`'s last step, the process's own load (`+0x554`), guarded: under the actor's entry,
/// when no level change is under way and the process is still at the `saved` level, the load is
/// marked as running (level changes from other threads wait for it) and runs; otherwise the
/// actor was moved since `009319c0` set the saved level (by one of the four level changes or its
/// own thread), and the saved class's bytes go into a scratch process of that class
/// ([`scratch_process_load`]) instead: the buffer stays in step, and the actor keeps its new
/// process, whose own fields the saved data does not fill (what the scratch's load does to the
/// actor and the forms is an unmoved load's). Said in the log each time.
fn process_load(e: &mut Engine, actor: u32, buffer: u32, saved: i32) {
    let key = (e.kernel.id(), actor);
    let me = this_thread();
    let checked = with_guard(key, |g| {
        let process = e.mem.u32(actor.wrapping_add(ACTOR_PROCESS));
        if process == 0 {
            return Ok(0);
        }
        let now = level(e, process);
        if g.moving > 0 || now != saved {
            return Err((now, g.moving, g.mover.clone()));
        }
        g.process_loads.push((me, thread_name()));
        Ok(process)
    });
    match checked {
        Ok(0) => {}
        Ok(process) => {
            struct LoadDone(Key, u64);
            impl Drop for LoadDone {
                fn drop(&mut self) {
                    let me = self.1;
                    with_guard(self.0, |g| {
                        if let Some(at) = g.process_loads.iter().position(|(tag, _)| *tag == me) {
                            g.process_loads.remove(at);
                        }
                    });
                }
            }
            let _done = LoadDone(key, me);
            e.vcall(process, PROCESS_LOAD_GAME_SLOT, &args![buffer]);
        }
        Err((now, moving, mover)) => {
            let scratch = scratch_process_load(e, buffer, saved);
            let skips = {
                let mut counts = run_counts();
                let c = counts.entry(e.kernel.id()).or_default();
                c.skips += 1;
                c.skips
            };
            let by = match mover {
                Some((name, to)) => format!("moved to level {to} by \"{name}\""),
                None => "moved".to_string(),
            };
            let what = if scratch {
                "its saved process data was read into a scratch process of the saved class, kept \
                 (a few KB), and the actor keeps its new process with that process's own fields"
            } else {
                "no process data was saved"
            };
            eprintln!(
                "half-loaded actor's level change: actor {actor:08x} was {by} while \"{}\" loaded \
                 its saved data (saved level {saved}, now {now}, moves under way {moving}): \
                 {what} ({skips} in this run)",
                thread_name()
            );
        }
    }
}

/// Opens the actor's load (`00932a00`): a gap an earlier load left open closes (its
/// `InitLoadGame` never came), and the actor's entry counts the load. Its end ([`end_load`])
/// opens the gap when the load completed.
fn begin_load(e: &Engine, actor: u32) {
    let key = (e.kernel.id(), actor);
    let stale = {
        let mut gaps = gaps();
        let open = matches!(gaps.get(&key), Some(Gap::Open));
        if open {
            gaps.remove(&key);
        }
        open
    };
    if stale {
        openers().remove(&key);
    }
    with_guard(key, |g| g.in_load += 1);
}

fn end_load(e: &Engine, actor: u32, completed: bool) {
    if completed {
        loaded(e, actor);
    }
    with_guard((e.kernel.id(), actor), |g| {
        g.in_load = g.in_load.saturating_sub(1);
        if g.in_load == 0 {
            g.mover = None;
        }
    });
}

/// Runs the level change `f` of `actor` with its saved ids taken out when it is in the gap.
pub fn level_change<R>(e: &mut Engine, actor: u32, f: impl FnOnce(&mut Engine) -> R) -> R {
    let key = (e.kernel.id(), actor);
    let process = e.mem.u32(actor.wrapping_add(ACTOR_PROCESS));
    let mine = {
        let mut gaps = gaps();
        match gaps.get_mut(&key) {
            Some(gap @ Gap::Open) if process != 0 => {
                *gap = Gap::Moving(park(e, process));
                true
            }
            _ => false,
        }
    };
    if !mine {
        return f(e);
    }
    // Put back on the way out whatever happens inside (a guest exception or a stop unwinds).
    let result = catch_unwind(AssertUnwindSafe(|| f(e)));
    let parked = {
        let mut gaps = gaps();
        match gaps.get_mut(&key) {
            Some(gap @ Gap::Moving(_)) => match std::mem::replace(gap, Gap::Open) {
                Gap::Moving(parked) => Some(parked),
                Gap::Open => None,
            },
            // The second pass took them back already.
            _ => None,
        }
    };
    // The pass that was to close the gap ended during the move: it closes now.
    if parked.is_some() && !openers().contains_key(&key) {
        gaps().remove(&key);
    }
    if let Some(parked) = parked {
        let now = e.mem.u32(actor.wrapping_add(ACTOR_PROCESS));
        unpark(e, &parked, now);
    }
    match result {
        Ok(value) => value,
        Err(stop) => resume_unwind(stop),
    }
}

/// Who opened a gap: the thread (a tag of this module's) and how many second passes were running on
/// it then. The second pass that closes it is the next one to end on that thread at that depth.
type Opener = (u64, u32);

fn openers() -> MutexGuard<'static, HashMap<Key, Opener>> {
    static OPENERS: OnceLock<Mutex<HashMap<Key, Opener>>> = OnceLock::new();
    OPENERS
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
}

thread_local! {
    /// This thread's tag, and the second passes running on it (a pass can run another: its
    /// `FinishLoadGame` and, for a whole save, the queued loads run inside it).
    static THREAD_TAG: u64 = {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(1);
        NEXT.fetch_add(1, Ordering::Relaxed)
    };
    static PASS_DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

fn opener() -> Opener {
    (THREAD_TAG.with(|t| *t), PASS_DEPTH.with(|d| d.get()))
}

/// The actor's `LoadGame` returned: its process holds saved ids until `InitLoadGame`.
pub fn loaded(e: &Engine, actor: u32) {
    let key = (e.kernel.id(), actor);
    gaps().insert(key, Gap::Open);
    openers().insert(key, opener());
}

/// Runs a second pass (`008492b0`). When it ends, the gaps it was the one to close are closed
/// whether or not it reached their actors: it passes over a buffer whose form is gone, and that
/// actor's address may later be another actor's, which must not be taken for half-loaded. The
/// gaps of an outer pass on the same thread, and of other threads, stay open.
pub fn second_pass<R>(e: &mut Engine, f: impl FnOnce(&mut Engine) -> R) -> R {
    let (tag, depth) = opener();
    PASS_DEPTH.with(|d| d.set(depth + 1));
    let result = catch_unwind(AssertUnwindSafe(|| f(e)));
    PASS_DEPTH.with(|d| d.set(depth));
    let run = e.kernel.id();
    let stale: Vec<Key> = {
        let mut openers = openers();
        let keys: Vec<Key> = openers
            .iter()
            .filter(|(key, at)| key.0 == run && **at == (tag, depth))
            .map(|(key, _)| *key)
            .collect();
        for key in &keys {
            openers.remove(key);
        }
        keys
    };
    {
        let mut gaps = gaps();
        for key in &stale {
            // A move under way puts its ids back itself and finds nothing to do after.
            if matches!(gaps.get(key), Some(Gap::Open)) {
                gaps.remove(key);
            }
        }
    }
    match result {
        Ok(value) => value,
        Err(stop) => resume_unwind(stop),
    }
}

/// The actor's `InitLoadGame` begins: the gap closes; ids a running level change took out go back
/// into the actor's process first, for this pass to resolve.
pub fn initialising(e: &mut Engine, actor: u32) {
    openers().remove(&(e.kernel.id(), actor));
    let gap = gaps().remove(&(e.kernel.id(), actor));
    if let Some(Gap::Moving(parked)) = gap {
        let process = e.mem.u32(actor.wrapping_add(ACTOR_PROCESS));
        let parked = Parked { process, ..parked };
        unpark(e, &parked, process);
    }
}

/// `BGSLoadGameBuffer::LoadData` (`00864980`, `(buffer, destination, size)`) and `LoadFormID_ov2`
/// (`008648e0`, `(buffer, destination)`), and `TESObjectREFR::LoadGame` for a form buffer
/// (`005623d0`, `(reference, buffer)`).
const BUFFER_LOAD_DATA: u32 = 0x0086_4980;
const BUFFER_LOAD_FORM_ID: u32 = 0x0086_48e0;
const REFERENCE_LOAD_GAME: u32 = 0x0056_23d0;
/// The process's own `LoadGame` for a form buffer (its vtable slot).
const PROCESS_LOAD_GAME_SLOT: u32 = 0x554;

/// `MobileObject::LoadGame` for a form buffer (`00932a00`) as the translation runs it
/// (`mobile_object_load_game_ov2`, the same calls with the same arguments in the same order: a
/// test compares them), with the saved level byte, its first read, kept for the last step, the
/// guarded process load ([`process_load`]); between [`begin_load`] and [`end_load`].
pub fn mobile_load_game(e: &mut Engine, actor: u32, buffer: u32) {
    let saved = e.with_stack(1, |e, byte| {
        e.mem.set_u8(byte.addr(), 0xff);
        e.call(BUFFER_LOAD_DATA, &args![buffer, byte, 1u32]);
        e.mem.u8(byte.addr()) as i8
    });
    begin_load(e, actor);
    let result = catch_unwind(AssertUnwindSafe(|| {
        e.call(0x0093_19c0, &args![actor, i32::from(saved)]);
        e.call(REFERENCE_LOAD_GAME, &args![actor, buffer]);
        for (offset, size) in [
            (0x84u32, 1u32),
            (0x85, 1),
            (0x7c, 1),
            (0x7f, 1),
            (0x80, 1),
            (0x7d, 1),
            (0x7e, 1),
            (0x86, 1),
            (0x74, 4),
            (0x78, 4),
            (0x81, 1),
        ] {
            e.call(BUFFER_LOAD_DATA, &args![buffer, actor + offset, size]);
        }
        if e.vcall(buffer, 0, &args![]).u32() as u8 >= 8 {
            e.call(BUFFER_LOAD_DATA, &args![buffer, actor + 0x83, 1u32]);
        }
        e.call(BUFFER_LOAD_FORM_ID, &args![buffer, actor + 0x6c]);
        e.call(BUFFER_LOAD_FORM_ID, &args![buffer, actor + 0x70]);
        process_load(e, actor, buffer, i32::from(saved));
    }));
    end_load(e, actor, result.is_ok());
    if let Err(stop) = result {
        resume_unwind(stop);
    }
}

/// Registers the four level changes, `LoadGame` and the two passes' ends.
pub fn install(e: &mut Engine) {
    e.register(LEVEL_CHANGES[0], |e, a| {
        guarded_level_change(e, 0, a[0]).into_ret()
    });
    e.register(LEVEL_CHANGES[1], |e, a| {
        guarded_level_change(e, 1, a[0]).into_ret()
    });
    e.register(LEVEL_CHANGES[2], |e, a| {
        guarded_level_change(e, 2, a[0]).into_ret()
    });
    e.register(LEVEL_CHANGES[3], |e, a| {
        guarded_level_change(e, 3, a[0]).into_ret()
    });
    e.register(LOAD_GAME, |e, a| {
        mobile_load_game(e, a[0], a[1]);
        Ret::default()
    });
    e.register(INIT_LOAD_GAME, |e, a| {
        initialising(e, a[0]);
        fn_00932b70(e, Ptr::new(a[0]), Ptr::new(a[1]));
        Ret::default()
    });
    e.register(SECOND_PASS, |e, a| {
        second_pass(e, |e| fn_008492b0(e, Ptr::new(a[0]), a[1] as u8 != 0));
        Ret::default()
    });
}

#[cfg(test)]
mod tests;
