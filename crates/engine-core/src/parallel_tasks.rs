//! Worker counts and the shared Havok thread-memory budget. A manager may
//! be constructed and later used with different native families enabled.
use crate::prelude::*;
layout! {
    /// `BSParallelTaskManager` (Xbox PDB), 0x10 bytes; the PC constructor
    /// clears the same four fields at the same offsets.
    pub struct BSParallelTaskManager: 0x10 {
        /// `pThreads` (Xbox PDB): `BSParallelTaskThread**`.
        0x00 pThreads: u32,
        /// `pTaskFunc` (Xbox PDB).
        0x04 pTaskFunc: u32,
        /// `pData` (Xbox PDB).
        0x08 pData: u32,
        /// `bRunningTask` (Xbox PDB).
        0x0C bRunningTask: bool,
    }
}

/// The number of threads: the loop bound the code compares against
/// (`CMP [index],1; JNC`).
pub const THREAD_COUNT: u32 = 1;
/// The most threads `NV_PAR_TASKS` asks for.
const MAX_THREADS: u32 = 8;

/// `NV_PAR_TASKS=n` (off by default): the manager makes `n` parallel task threads (2 to [`MAX_THREADS`], fewer when
/// Havok's thread memory is short: [`capped_threads`]) instead of the exe's one. The split task (`00c44d90`)
/// hands its items out through one shared counter to every runner (the caller and each thread), and the exe already
/// runs any two of them at once in any order, so more runners take the same items and only the caller's share of
/// the work is smaller. The game's item sets (every caller of `00c44c90`, all on the one manager `TES` makes):
/// - on main, the physics results applied (task tag 0x04 of the end-of-frame step, `0087b990`): the actors' Havok
///   sync (`0087cfb0`, over `011df244`) and the moved nodes' updates (`0087cf50`, over `011df1c4`; a node of more
///   than ten children by each child, `0087d030`);
/// - on the AI linear task thread, each behind its setting: the actors' animation scene graphs (items `0096cb20`,
///   from `0096c970`; `bTaskletActorSceneGraphUpdates` `011f1260`, off in the game's defaults), the actors' movement
///   update (items `0096cf60`, each actor's slot 0x350, from `0096cda0`; `bTaskletActorAnimMovementUpdates`
///   `011f126c`, ON in the game's defaults) and the temporary effects' update (items `00974960`, each effect's slot
///   0x94, from `009746c0`; `bTaskletTempEffectsUpdate` `011f127c`, off in the game's defaults). The settings' names
///   and defaults are the exe's static setting constructors' (`00fa9800`, `00fa9830`, `00fa9860`).
/// A node two items update at once (a parent of more than ten children expanded while one of them is listed too, a
/// listed node inside a listed subtree) can end with any bound the interleaving makes: each item resets the bound
/// (radius 0), copies its first child's into it and merges the rest in place, and a merge reads the words it changes
/// again later, so one item's reset or copy inside the other's merge leaves a mix (`tests/par_manager.rs` saw one 41%
/// off with eight runners); a listed node that merges such a node's bound takes whatever that one held at the moment.
/// The exe's two runners race the same way; more runners make it likelier. The transforms are exact (both items
/// write the same words).
/// Read once; unset, 1 or anything else: the exe's one thread.
pub fn requested_threads() -> u32 {
    if let Some(n) = threads_override() {
        return n;
    }
    static N: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *N.get_or_init(|| {
        std::env::var("NV_PAR_TASKS")
            .ok()
            .and_then(|v| v.trim().parse::<u32>().ok())
            .map_or(THREAD_COUNT, |n| n.clamp(THREAD_COUNT, MAX_THREADS))
    })
}

static THREADS_OVERRIDE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Tests: the threads a manager made from now on asks for, whatever `NV_PAR_TASKS` says (clamped as the switch is;
/// `None`: the switch again). Process-wide, for the engine's integration tests, where one test binary makes a
/// manager with the exe's one thread and one with more.
#[doc(hidden)]
pub fn set_threads_for_tests(n: Option<u32>) {
    let n = n.map_or(0, |n| n.clamp(THREAD_COUNT, MAX_THREADS));
    THREADS_OVERRIDE.store(n, std::sync::atomic::Ordering::Relaxed);
}

/// [`set_threads_for_tests`]' count, when set.
fn threads_override() -> Option<u32> {
    match THREADS_OVERRIDE.load(std::sync::atomic::Ordering::Relaxed) {
        0 => None,
        n => Some(n),
    }
}

/// The managers that made more than the exe's one thread: (run, `crate::units::platform::KernelRef::id`; the
/// manager's address; its threads).
static MANAGERS: std::sync::Mutex<Vec<(usize, u32, u32)>> = std::sync::Mutex::new(Vec::new());

/// How many threads `this` made (the exe's one unless `NV_PAR_TASKS` asked for more when it was made).
pub fn thread_count(e: &Engine, this: Ptr<BSParallelTaskManager>) -> u32 {
    let key = (e.kernel.id(), this.addr());
    MANAGERS
        .lock()
        .ok()
        .and_then(|m| m.iter().find(|r| (r.0, r.1) == key).map(|r| r.2))
        .unwrap_or(THREAD_COUNT)
}

/// Notes that `this` made `n` threads (forgets it for the exe's one).
pub fn set_thread_count(e: &Engine, this: Ptr<BSParallelTaskManager>, n: u32) {
    let key = (e.kernel.id(), this.addr());
    if let Ok(mut m) = MANAGERS.lock() {
        m.retain(|r| (r.0, r.1) != key);
        if n != THREAD_COUNT {
            m.push((key.0, key.1, n));
        }
    }
}

/// `hkMemorySystem::getInstance`'s word (`00cbbfc0` reads it): the Havok memory system.
const HAVOK_MEMORY_SYSTEM: u32 = 0x0126_8418;
/// `hkFreeListMemorySystem`'s vtable: the only memory system the exe makes.
const FREE_LIST_MEMORY_SYSTEM_VTABLE: u32 = 0x010c_ad74;
/// Its thread memory records (`hkFreeListMemorySystem::threadInit`, `00cd0830`): 32 at `+0xc6c`, 0x138 apart, each
/// in use when its byte at `+0x12c` is set. Every game thread's `DoThreadSetup` (`00c80130`) takes one; with all 32
/// used the exe goes on with the record past the table (memory it does not own).
const THREAD_MEMORIES: u32 = 0xc6c;
const THREAD_MEMORY_SIZE: u32 = 0x138;
const THREAD_MEMORY_USED: u32 = 0x12c;
const THREAD_MEMORY_COUNT: u32 = 32;
/// Records left free for threads the game starts later (the Havok job pool's threads are made again when the
/// multithreaded resources change owner; loaders, the audio thread).
const THREAD_MEMORY_MARGIN: u32 = 8;

/// Per run (`KernelRef::id`): the extra threads (past the exe's one) Havok's thread memory allows, and those given. Every manager is made
/// at start-up, before its threads take their records (each takes it on its own thread in `OnStartup`), so the
/// records are counted once, at a run's first ask, and the extra threads given since are counted here.
static EXTRA_GIVEN: std::sync::Mutex<Vec<(usize, u32, u32)>> = std::sync::Mutex::new(Vec::new());

/// The threads a manager of this run makes for `asked` (the exe's one, or `NV_PAR_TASKS`'): each extra thread takes
/// one of Havok's 32 thread memory records, so the extra threads of all the run's managers together stay within the
/// records free at the run's first ask less [`THREAD_MEMORY_MARGIN`]. A cut is said once in the log. Without the
/// free-list memory system (no Havok yet, a test): the exe's one.
pub fn capped_threads(e: &Engine, asked: u32) -> u32 {
    if asked <= THREAD_COUNT {
        return asked;
    }
    let run = e.kernel.id();
    let mut given = EXTRA_GIVEN
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let at = match given.iter().position(|g| g.0 == run) {
        Some(at) => at,
        None => {
            let system = if e.mem.is_mapped(HAVOK_MEMORY_SYSTEM) {
                e.mem.u32(HAVOK_MEMORY_SYSTEM)
            } else {
                0
            };
            if system == 0 || e.mem.u32(system) != FREE_LIST_MEMORY_SYSTEM_VTABLE {
                eprintln!(
                    "NV_PAR_TASKS: Havok's memory system is not made yet; the parallel task manager keeps the exe's \
                     one thread"
                );
                return THREAD_COUNT;
            }
            let used = (0..THREAD_MEMORY_COUNT)
                .filter(|i| {
                    e.mem
                        .u8(system + THREAD_MEMORIES + i * THREAD_MEMORY_SIZE + THREAD_MEMORY_USED)
                        != 0
                })
                .count() as u32;
            let budget = THREAD_MEMORY_COUNT.saturating_sub(used + THREAD_MEMORY_MARGIN);
            given.push((run, budget, 0));
            given.len() - 1
        }
    };
    let (_, budget, so_far) = given[at];
    let extra = (asked - THREAD_COUNT).min(budget.saturating_sub(so_far));
    given[at].2 = so_far + extra;
    if extra < asked - THREAD_COUNT {
        eprintln!(
            "NV_PAR_TASKS: {asked} threads asked, {} made: Havok's thread memory has {budget} records to spare \
             beyond the game's own threads and a margin of {THREAD_MEMORY_MARGIN}",
            THREAD_COUNT + extra
        );
    }
    THREAD_COUNT + extra
}
/// Size of a `BSParallelTaskThread` on the PC (`0x5C`; the Xbox PDB's 0x6C
/// less the 0x10 the PC's `BSThread` is smaller).
#[cfg(feature = "test-support")]
pub mod test_support {
    use super::*;
    /// The cap's tests one at a time, each starting from no run's record ([`EXTRA_GIVEN`]): an engine dropped by another
    /// test leaves its record, and a new engine can come at its address (the run's key).
    static CAP_TESTS: std::sync::Mutex<()> = std::sync::Mutex::new(());

    pub fn fresh_cap() -> std::sync::MutexGuard<'static, ()> {
        let guard = CAP_TESTS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        EXTRA_GIVEN
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
        guard
    }

    /// A Havok free-list memory system at its word with `used` thread memory records in use.
    pub fn havok_memory(e: &mut Engine, used: u32) {
        let system = e.mem.alloc(THREAD_MEMORIES + 33 * THREAD_MEMORY_SIZE);
        e.mem.set_u32(system, FREE_LIST_MEMORY_SYSTEM_VTABLE);
        for i in 0..THREAD_MEMORY_COUNT {
            let record = system + THREAD_MEMORIES + i * THREAD_MEMORY_SIZE;
            e.mem
                .set_u8(record + THREAD_MEMORY_USED, u8::from(i < used));
        }
        e.map(HAVOK_MEMORY_SYSTEM & !0xfff, 0x1000);
        e.mem.set_u32(HAVOK_MEMORY_SYSTEM, system);
    }
}
