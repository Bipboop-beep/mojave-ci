//! Run fork-join and drawing jobs on helper engines belonging to one run.

use super::*;

// ---------------------------------------------------------------------------------------------
// Helpers: engines for fork-join work inside a game thread's call (the parallel render's culling
// walk, `NV_PAR_RENDER`). Not game threads: no handle, not in the thread list, never seen by the
// game; each is made like a game thread's engine (`World::context`: the shared memory view, its own
// call cache, guest stack and TLS block) and runs only while the thread that forked waits for it.
// ---------------------------------------------------------------------------------------------

/// The first id a helper answers `GetCurrentThreadId` with (game threads have small ids).
const HELPER_ID_BASE: u32 = 0x0001_0000;
/// The first thread index a helper takes: its guest stack's slot in its engine, past every game
/// thread's (the thread list holds a few dozen), so `SuspendThread` of a game thread never finds it.
const HELPER_INDEX_BASE: usize = 1000;

/// Whether a pool of `helpers` fits the helper area beside the drawing helper's slot (one helper
/// at least).
fn pool_fits(helpers: usize) -> bool {
    helpers != 0 && helpers <= MOST_HELPERS
}

/// What the helpers and the caller of [`fork_join`] share.
struct Pool {
    /// The helpers made so far.
    count: usize,
    state: Mutex<PoolState>,
    /// A new job (the generation moved on).
    start: Condvar,
    /// The last helper of a job finished.
    done: Condvar,
    /// The run the pool was made in: its kernel ([`crate::units::platform::KernelRef::id`]) and
    /// its real threads' world (none with stepped threads). The helpers' engines are views of that
    /// run's memory and aliases of its kernel and device state, so no other run may fork on them.
    kernel: usize,
    world: Option<usize>,
    /// A [`fork_join`] is running: a second caller at the same time would overwrite the job.
    busy: std::sync::atomic::AtomicBool,
}

struct PoolState {
    generation: u64,
    /// The job, its lifetime erased: [`fork_join`] waits for every helper before it returns.
    job: Option<HelperJob<'static>>,
    /// The caller's x87 control word, which the helpers take for the job.
    control_word: u16,
    /// Helpers that have still to take the job (each takes it once), and helpers running it.
    to_take: usize,
    running: usize,
    /// The helpers this job runs on (numbers 1 to it); the pool's others skip it.
    helpers: usize,
    /// The first helper's panic in this job, resumed on the caller.
    panic: Option<Box<dyn std::any::Any + Send>>,
}

impl Pool {
    /// Stops a caller from another run than the pool's (`kernel`: its kernel's id; `world`: its
    /// real threads' world, none with stepped threads).
    fn assert_same_run(&self, kernel: usize, world: Option<usize>) {
        assert!(
            self.kernel == kernel && self.world == world,
            "fork_join: the helper pool belongs to another run (its helpers' engines are views of \
             that run's memory and kernel); one run per process may fork"
        );
    }
}

static POOL: std::sync::OnceLock<&'static Pool> = std::sync::OnceLock::new();

/// Runs `job` on `helpers` helper engines (numbers 1 to `helpers`, each on its own OS thread, made
/// at the first call) and on `e` itself (number 0) at the same time, and returns when all are done.
/// Each helper takes the caller's x87 control word (and with real threads counts as running game
/// code for the page barrier while it works). With stepped threads the memory becomes shared at the
/// first call. False (nothing run) on a helper, with a memory diagnostic that keeps memory unshared,
/// for more than [`MOST_HELPERS`], or when the pool was made with fewer helpers (a pool with more
/// runs the job on its first `helpers`). A helper's panic, or one in the caller's own part, is
/// resumed here after every helper is done.
///
/// The helpers take nothing from the game's heap: each has its TLS block and its stack for locals
/// at a fixed place of its own ([`crate::mem::HELPER_AREA`]). So a run lays the game's memory out
/// the same whether it forks or not, and when: every block the game allocates has the address it
/// has without the helpers.
///
/// One pool per process, for the run that first forks: a caller from another run (another
/// engine's kernel, as a second test in the same binary would be) stops with a panic. One caller
/// at a time: a call while another runs (from another thread, or from inside a job) stops too.
pub fn fork_join(e: &mut Engine, helpers: usize, job: HelperJob<'_>) -> bool {
    fork(e, helpers, job, true)
}

/// As [`fork_join`], for a job that is shared work every one of them takes pieces of until none
/// is left (the caller's own part returns when the work is done): a helper that has not started
/// the job when the caller's part ends does not run it, so the caller never waits for a helper
/// that is still waking; it waits only for those that are in the job. The job may thus run on
/// fewer than `helpers` helpers, or on none.
pub fn fork_join_first(e: &mut Engine, helpers: usize, job: HelperJob<'_>) -> bool {
    fork(e, helpers, job, false)
}

/// [`fork_join`] (`every`: each helper runs the job) or [`fork_join_first`].
fn fork(e: &mut Engine, helpers: usize, job: HelperJob<'_>, every: bool) -> bool {
    if !pool_fits(helpers) || HELPER.with(Cell::get) {
        return false;
    }
    // A per-call diagnostic (a trace, a profile, a call log) sees the caller's calls only: the
    // caller does the work alone, so its record stays whole.
    if diagnostic_on(e).is_some() {
        return false;
    }
    // A typed family's dual run changes a guest word and then its mirror, one access at a time
    // (`typed::moved::Store::Dual`): the helpers would run game code beside it, so the caller does
    // the work alone.
    if e.typed_any_dual() {
        return false;
    }
    let world = e.real.as_ref().map(|r| r.world);
    let world_id = world.map(|w| w as *const World as usize);
    // Before anything changes: a caller from another run stops with its memory still its own.
    if let Some(pool) = POOL.get() {
        pool.assert_same_run(e.kernel.id(), world_id);
    }
    // With stepped threads the helpers run inside the caller's turn (it waits for them), so the run
    // stays as deterministic as stepped threads are. Their engines alias the kernel and the device
    // state and view the memory, so those live for good from here, as `start` makes them.
    if world.is_none() && !e.mem.is_shared() {
        if !e.mem.can_share() {
            return false;
        }
        e.kernel.leak();
        e.device.leak();
        e.mem.start_sharing();
    }
    let pool = *POOL.get_or_init(|| make_pool(e, world, helpers));
    // And once more with the pool in hand: of two runs that both found no pool above, one made it
    // and the other got it here; its helpers view the maker's memory, so the other stops too. By
    // then, with stepped threads, the other has already been changed just above: its memory may be
    // shared and its kernel and device state leaked (they live until the process ends). Only tests
    // run two engines' runs in one process, so only a test can get here.
    pool.assert_same_run(e.kernel.id(), world_id);
    if pool.count < helpers {
        return false;
    }
    assert!(
        pool.busy
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok(),
        "fork_join: called while another fork_join runs (one caller at a time)"
    );
    struct Busy(&'static Pool);
    impl Drop for Busy {
        fn drop(&mut self) {
            self.0.busy.store(false, Ordering::SeqCst);
        }
    }
    let _busy = Busy(pool);
    // SAFETY: the job's borrow is erased only while a helper may run it: a helper takes the
    // reference under the state lock and is counted in `running` from then until it is done, and
    // this function does not return (or unwind) before no helper may take it any more (`to_take`
    // 0, or the job withdrawn under the lock) and `running` is back to 0 (`Join` waits for both
    // when dropped); a helper does not use its copy of the reference after it counts itself done;
    // no other call replaces the job meanwhile (`busy`).
    let erased: HelperJob<'static> =
        unsafe { std::mem::transmute::<HelperJob<'_>, HelperJob<'static>>(job) };
    // The caller's x87 control word as `FSTCW` reads it (the engine's copy, which the register
    // always matches): each helper takes both for the job.
    let control_word = crate::units::crt::x87_control_word(e);
    {
        let mut s = guard(&pool.state);
        s.job = Some(erased);
        s.control_word = control_word;
        s.to_take = helpers;
        s.running = 0;
        s.helpers = helpers;
        s.panic = None;
        s.generation += 1;
        pool.start.notify_all();
    }
    // While it waits the caller is not running game code: a barrier another thread asks for (it
    // waits for every counted thread) must not wait for it while it waits for a helper that the
    // barrier holds in `enter_guest` or at a safe point.
    struct Join(&'static Pool, Option<&'static World>, bool);
    impl Drop for Join {
        fn drop(&mut self) {
            let counted = self.1.is_some_and(World::leave_guest);
            let mut s = guard(&self.0.state);
            if !self.2 {
                // The work is done: a helper that has not taken the job yet finds none.
                s.job = None;
                s.to_take = 0;
            }
            while s.running != 0 || s.to_take != 0 {
                s = wait(&self.0.done, s);
            }
            s.job = None;
            drop(s);
            if counted {
                if let Some(world) = self.1 {
                    world.enter_guest();
                }
            }
        }
    }
    let join = Join(pool, world, every);
    // The caller's own part. With stepped threads no time slice ends inside it: a switch there
    // would run another game thread beside the helpers, which otherwise run only while every game
    // thread stands still. (A wake asked for meanwhile sets the hook itself; it is then kept.)
    // Such a wake (a platform signal during the caller's part, thread_host) would stretch the
    // caller's slice and make two repeatable runs differ; the parallel walk's part makes no
    // platform signal call today, so it cannot happen now: a job that signals must not run here.
    let hook = e.slice_hook.take();
    let own = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(e, 0)));
    if e.slice_hook.is_none() {
        e.slice_hook = hook;
    }
    drop(join);
    if let Err(payload) = own {
        std::panic::resume_unwind(payload);
    }
    let panic = guard(&pool.state).panic.take();
    if let Some(payload) = panic {
        std::panic::resume_unwind(payload);
    }
    true
}

/// On a caller's own engine, around a [`fork_join`] in which it does a part of the work itself:
/// puts `f` at `addr` on this engine alone and answers what was there, to be put back the same way
/// after (the parallel render logs the accumulator calls a fade node makes while main walks its
/// share, as [`helper_register`] does on a helper). `None`, and nothing changed: on a helper; when
/// no plain function is registered there; or when replacing `addr` would permanently send a
/// still-direct family by address. A family already running by address needs no such protection.
pub fn caller_swap(e: &mut Engine, addr: u32, f: AbiFn) -> Option<AbiFn> {
    if HELPER.with(Cell::get) || e.typed.would_disable_family(addr) {
        return None;
    }
    let old = e.registered_fn(addr)?;
    e.register_here(addr, f);
    Some(old)
}

/// On a helper's own engine, inside a [`fork_join`] job: `f` at `addr` for this engine alone (the
/// parallel render logs the accumulator calls a fade node makes, instead of running them, while a
/// helper walks). False, and nothing changed, on any other thread.
pub fn helper_register(e: &mut Engine, addr: u32, f: AbiFn) -> bool {
    if !HELPER.with(Cell::get) {
        return false;
    }
    e.register_here(addr, f);
    true
}

/// The pool and its helpers' OS threads, each with an engine made on this thread.
fn make_pool(e: &mut Engine, world: Option<&'static World>, helpers: usize) -> &'static Pool {
    let pool: &'static Pool = Box::leak(Box::new(Pool {
        count: helpers,
        state: Mutex::new(PoolState {
            generation: 0,
            job: None,
            control_word: 0,
            to_take: 0,
            running: 0,
            helpers: 0,
            panic: None,
        }),
        start: Condvar::new(),
        done: Condvar::new(),
        kernel: e.kernel.id(),
        world: world.map(|w| w as *const World as usize),
        busy: std::sync::atomic::AtomicBool::new(false),
    }));
    for number in 1..=helpers {
        let id = HELPER_ID_BASE + u32::try_from(number).unwrap_or(0);
        let mut helper = match world {
            Some(world) => world.context(id, HELPER_INDEX_BASE + number),
            None => e.helper_context(),
        };
        // Its TLS block and stack for locals at its own fixed place outside the heap, so the
        // helpers take no heap block: the game's memory is laid out as in a run without them.
        let slot = u32::try_from(number - 1).unwrap_or(u32::MAX);
        helper.place_thread_memory(
            crate::mem::HELPER_AREA.start + slot * crate::mem::HELPER_SLOT,
            crate::mem::HELPER_SLOT,
        );
        let engine = SendEngine(Box::new(helper));
        std::thread::Builder::new()
            .name(format!("render helper {number}"))
            .stack_size(THREAD_STACK)
            .spawn(move || {
                qos::thread_started();
                run_helper(engine, world, pool, number)
            })
            .expect("a render helper thread");
    }
    pool
}

/// A helper's body: waits for each job, runs it on its engine, counts itself done.
fn run_helper(
    engine: SendEngine,
    world: Option<&'static World>,
    pool: &'static Pool,
    number: usize,
) {
    HELPER.with(|h| h.set(true));
    let mut e = engine.0;
    let mut seen = 0u64;
    loop {
        let (job, control_word) = {
            let mut s = guard(&pool.state);
            while s.generation == seen {
                s = wait(&pool.start, s);
            }
            seen = s.generation;
            // A job for fewer helpers than the pool has: not this one's (it isn't counted, and
            // the caller may return before it would finish).
            if number > s.helpers {
                continue;
            }
            match s.job {
                // Taken under the lock: from here the caller waits for this helper.
                Some(job) => {
                    s.to_take -= 1;
                    s.running += 1;
                    (job, s.control_word)
                }
                // No job any more (the caller's part of a `fork_join_first` ended first).
                None => continue,
            }
        };
        if world.is_some() {
            sync_registered(&mut e);
        }
        // The engine's copy (what `FSTCW` reads, and what the CRT's `fabs` saves and restores
        // through `_ctrlfp`) and the register both: with the register alone, the helper's first
        // `fabs` would load its own block's default word, 53-bit precision.
        crate::units::crt::set_x87_control_word(&mut e, control_word);
        if let Some(world) = world {
            world.enter_guest();
        }
        let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(&mut e, number)));
        if let Some(world) = world {
            world.leave_guest();
        }
        let mut s = guard(&pool.state);
        if let Err(payload) = out {
            s.panic.get_or_insert(payload);
        }
        s.running -= 1;
        if s.running == 0 && s.to_take == 0 {
            pool.done.notify_all();
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The drawing helper (step 2: the world's draw on a thread of its own, measure/scope-1111/PLAN.md
// piece 7): one engine that runs a job posted to it beside the thread that posted it, which goes
// on and joins it later, where `fork_join`'s helpers run only while their caller waits. Not a game
// thread either: no handle, not in the thread list, never seen by the game. Its TLS block and
// stack for locals are the last slot of `HELPER_AREA` ([`DRAW_SLOT`]), which the pool never takes.
// ---------------------------------------------------------------------------------------------

/// The drawing helper's slot of [`crate::mem::HELPER_AREA`]: the one past the pool's.
const DRAW_SLOT: u32 = MOST_HELPERS as u32;
// The area's last slot, and no pool slot: the drawing helper's TLS block and stack are nobody
// else's, and nothing past the area.
const _: () = assert!(
    crate::mem::HELPER_AREA.start + (DRAW_SLOT + 1) * crate::mem::HELPER_SLOT
        == crate::mem::HELPER_AREA.end
        && MOST_HELPERS as u32 <= DRAW_SLOT
);
/// The id the drawing helper answers `GetCurrentThreadId` with, and its thread index: past the
/// pool's.
const DRAW_ID: u32 = HELPER_ID_BASE + 0x100;
const DRAW_INDEX: usize = HELPER_INDEX_BASE + 0x100;

/// The drawing helper and what it shares with the thread that posts to it.
struct DrawHelper {
    state: Mutex<DrawState>,
    /// The job may run.
    start: Condvar,
    /// The job finished.
    done: Condvar,
    /// The run it was made in, as [`Pool`]'s.
    kernel: usize,
    world: Option<usize>,
}

#[derive(Default)]
struct DrawState {
    /// A job is posted and not joined yet.
    posted: bool,
    /// The job, until the helper takes it.
    job: Option<DrawJob>,
    /// It may run now: at once with real threads, once its poster waits for it with stepped ones.
    go: bool,
    finished: bool,
    /// The poster's x87 control word, which the helper takes for the job.
    control_word: u16,
    /// The job's panic, resumed at [`join_draw`].
    panic: Option<Box<dyn std::any::Any + Send>>,
}

impl DrawHelper {
    /// Stops a poster from another run than the helper's, as [`Pool::assert_same_run`].
    fn assert_same_run(&self, kernel: usize, world: Option<usize>) {
        assert!(
            self.kernel == kernel && self.world == world,
            "post_draw: the drawing helper belongs to another run (its engine is a view of that \
             run's memory and kernel); one run per process may post"
        );
    }
}

static DRAW: std::sync::OnceLock<&'static DrawHelper> = std::sync::OnceLock::new();

thread_local! {
    /// This OS thread is the drawing helper.
    static DRAW_HELPER: Cell<bool> = const { Cell::new(false) };
}

/// Whether this OS thread is the drawing helper (the device model sends its calls to the drawing
/// side's state and command slot).
pub fn on_draw_helper() -> bool {
    DRAW_HELPER.with(Cell::get)
}

/// Posts `job` to the drawing helper (made at the first post, on an OS thread named `nv-draw`),
/// which takes the poster's x87 control word for it (the engine's copy and the register, as
/// `FLDCW` loads them). With real threads it starts at once, counted as running game code for the
/// page barrier while it runs; with stepped threads it runs when the poster waits for it
/// ([`wait_draw`], [`join_draw`]), so a run stays deterministic: the job's place in the run is the
/// poster's wait. Answers false and posts nothing (the poster does the work itself) on a helper,
/// while a typed family runs dual (`typed::moved::Store::Dual`, as [`fork_join`]), while a per-call
/// diagnostic is on (its record stays whole), while an earlier job is posted and not joined, or
/// when the memory cannot be shared (a memory diagnostic). With stepped threads the memory becomes
/// shared at the first post, as `fork_join` makes it. One drawing helper per process, for the run
/// that first posts: a poster from another run stops with a panic.
///
/// The job's thread, as the game sees it: with stepped threads it runs as the poster (main):
/// `GetCurrentThreadId` answers main's id and the TLS and FLS values are main's. With real threads
/// it is a thread of its own, id `DRAW_ID` (0x10100), whose TLS and FLS values start empty (a slot
/// main set reads 0 there), as a new thread's do; a guest lock main holds (a critical section, a
/// spin lock owned by thread id) is waited for as by any other thread. A stop in the job (an
/// untranslated function, a fault) is a stop of the run, as a game thread's is: it names
/// `nv-draw` and the job's innermost functions, and a thread waiting on a lock the job held stops
/// with it; the payload comes back at [`join_draw`].
pub fn post_draw(e: &mut Engine, job: DrawJob) -> bool {
    if HELPER.with(Cell::get)
        || on_draw_helper()
        || e.typed_any_dual()
        || diagnostic_on(e).is_some()
    {
        return false;
    }
    let world = e.real.as_ref().map(|r| r.world);
    let world_id = world.map(|w| w as *const World as usize);
    if let Some(d) = DRAW.get() {
        d.assert_same_run(e.kernel.id(), world_id);
        if guard(&d.state).posted {
            return false;
        }
    }
    if world.is_none() && !e.mem.is_shared() {
        if !e.mem.can_share() {
            return false;
        }
        e.kernel.leak();
        e.device.leak();
        e.mem.start_sharing();
    }
    let d = *DRAW.get_or_init(|| make_draw_helper(e, world));
    d.assert_same_run(e.kernel.id(), world_id);
    let control_word = crate::units::crt::x87_control_word(e);
    {
        let mut s = guard(&d.state);
        if s.posted {
            return false;
        }
        s.posted = true;
        s.finished = false;
        s.panic = None;
        s.control_word = control_word;
        s.job = Some(job);
        s.go = world.is_some();
    }
    d.start.notify_all();
    true
}

/// Whether a job is posted to the drawing helper and not joined yet.
pub fn draw_posted() -> bool {
    DRAW.get().is_some_and(|d| guard(&d.state).posted)
}

/// Returns once the posted job has finished; with stepped threads it runs now, while the poster
/// waits. False when none is posted. The poster does not count as running game code while it
/// waits, so a barrier does not wait for it, and it gives back the kernel and device locks it
/// holds until the job is done (the job's platform and device calls take them), as a wait on an
/// object gives back the kernel lock. The job's panic waits for [`join_draw`].
pub fn wait_draw(e: &Engine) -> bool {
    let Some(d) = DRAW.get() else {
        return false;
    };
    {
        let mut s = guard(&d.state);
        if !s.posted {
            return false;
        }
        if s.finished {
            return true;
        }
        s.go = true;
    }
    d.start.notify_all();
    let world = e.real.as_ref().map(|r| r.world);
    let held = world.map(|w| (w.kernel.release_all(), w.device.release_all()));
    let counted = world.is_some_and(World::leave_guest);
    let mut s = guard(&d.state);
    while !s.finished {
        s = wait(&d.done, s);
    }
    drop(s);
    if let Some(world) = world {
        if counted {
            world.enter_guest();
        }
        // In the order they are taken: the device lock around a device call's kernel calls.
        let (kernel, device) = held.unwrap_or_default();
        world.device.take_again(world, device);
        world.kernel.take_again(world, kernel);
    }
    true
}

/// What [`finish_draw_at_exit`] found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawAtExit {
    /// No job was posted (or it was joined already).
    None,
    /// A job that had not started (stepped threads run it only when the poster waits; real ones
    /// once the helper wakes) is dropped unrun.
    Dropped,
    /// The job finished (at once or within the limit) and is joined; a panic it had is dropped.
    Joined,
    /// The job was still running at the limit: the process ends without it.
    StillRunning,
}

/// At the end of the process (the platform layer's exit path, from any thread): the drawing job,
/// if one is posted, is finished before the device and the command stream go. One that has not
/// started is dropped unrun; a running one is waited for up to `limit`, the kernel and device
/// locks this thread holds given back meanwhile (taken again after a join, not after the limit),
/// so the process never hangs at exit on a job that cannot end. Never runs game code here.
pub fn finish_draw_at_exit(limit: Duration) -> DrawAtExit {
    if on_draw_helper() {
        return DrawAtExit::StillRunning;
    }
    let Some(d) = DRAW.get() else {
        return DrawAtExit::None;
    };
    let mut s = guard(&d.state);
    if !s.posted {
        return DrawAtExit::None;
    }
    // Not taken by the helper yet (stepped threads, or real ones before it woke): never run.
    if s.job.is_some() {
        s.job = None;
        s.posted = false;
        return DrawAtExit::Dropped;
    }
    if s.finished {
        s.posted = false;
        s.panic = None;
        return DrawAtExit::Joined;
    }
    drop(s);
    // The ending thread gives back the kernel and device locks it holds while it waits (main ends
    // the run inside its frame, holding the kernel lock), and does not count as running game code,
    // as [`wait_draw`] does: the job's calls take those locks.
    // SAFETY: the run's world is leaked at `start` and lives for good; the helper keeps its address.
    let world: Option<&'static World> = d.world.map(|w| unsafe { &*(w as *const World) });
    let held = world.map(|w| (w.kernel.release_all(), w.device.release_all()));
    let counted = world.is_some_and(World::leave_guest);
    let until = std::time::Instant::now() + limit;
    let found = {
        let mut s = guard(&d.state);
        loop {
            if s.finished {
                s.posted = false;
                s.panic = None;
                break DrawAtExit::Joined;
            }
            let now = std::time::Instant::now();
            if now >= until {
                break DrawAtExit::StillRunning;
            }
            s = wait_for(&d.done, s, until - now);
        }
    };
    // Taken again only after a join: a job still running may hold them, and the process is ending.
    if let (Some(world), DrawAtExit::Joined) = (world, found) {
        if counted {
            world.enter_guest();
        }
        let (kernel, device) = held.unwrap_or_default();
        world.device.take_again(world, device);
        world.kernel.take_again(world, kernel);
    }
    found
}

/// [`wait_draw`], then the job is joined (another may be posted) and its panic, if it had one, is
/// resumed here. False when none was posted.
pub fn join_draw(e: &Engine) -> bool {
    if !wait_draw(e) {
        return false;
    }
    let d = DRAW.get().expect("a job was posted");
    let panic = {
        let mut s = guard(&d.state);
        s.posted = false;
        s.panic.take()
    };
    if let Some(payload) = panic {
        std::panic::resume_unwind(payload);
    }
    true
}

/// The drawing helper and its OS thread, with an engine made on this thread.
fn make_draw_helper(e: &mut Engine, world: Option<&'static World>) -> &'static DrawHelper {
    let d: &'static DrawHelper = Box::leak(Box::new(DrawHelper {
        state: Mutex::new(DrawState::default()),
        start: Condvar::new(),
        done: Condvar::new(),
        kernel: e.kernel.id(),
        world: world.map(|w| w as *const World as usize),
    }));
    let mut helper = match world {
        Some(world) => world.context(DRAW_ID, DRAW_INDEX),
        None => e.helper_context(),
    };
    // Its TLS block and stack for locals at its own fixed place outside the heap, as the pool's.
    helper.place_thread_memory(
        crate::mem::HELPER_AREA.start + DRAW_SLOT * crate::mem::HELPER_SLOT,
        crate::mem::HELPER_SLOT,
    );
    let engine = SendEngine(Box::new(helper));
    std::thread::Builder::new()
        .name("nv-draw".into())
        .stack_size(THREAD_STACK)
        .spawn(move || {
            qos::thread_started();
            run_draw_helper(engine, world, d)
        })
        .expect("the drawing helper's thread");
    d
}

/// The drawing helper's body: waits for each job, runs it on its engine, marks it finished.
fn run_draw_helper(engine: SendEngine, world: Option<&'static World>, d: &'static DrawHelper) {
    DRAW_HELPER.with(|h| h.set(true));
    let mut e = engine.0;
    loop {
        let (job, control_word) = {
            let mut s = guard(&d.state);
            while !(s.go && s.job.is_some()) {
                s = wait(&d.start, s);
            }
            (s.job.take().expect("checked above"), s.control_word)
        };
        if world.is_some() {
            sync_registered(&mut e);
        }
        // Both copies, as the pool's helpers take theirs ([`run_helper`]).
        crate::units::crt::set_x87_control_word(&mut e, control_word);
        if let Some(world) = world {
            world.enter_guest();
        }
        let mark = e.guest_stack_mark();
        let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(&mut e)));
        if let Some(world) = world {
            world.leave_guest();
        }
        if let Err(payload) = &out {
            if let Some(world) = world {
                draw_stopped(world, &e, &**payload);
            }
            // The stopped job's frames go: the next job starts at the same stack top.
            e.guest_stack_restore(mark);
            e.call_stack.clear();
            e.stack_frames.clear();
        }
        {
            let mut s = guard(&d.state);
            if let Err(payload) = out {
                s.panic = Some(payload);
            }
            s.finished = true;
            s.go = false;
        }
        d.done.notify_all();
    }
}

/// A stop in the drawing job (real threads) is the run's, as a game thread's is ([`run_thread`]):
/// named with `nv-draw` and the job's innermost functions, recorded for the main thread, and every
/// waiter woken, so a thread waiting on a lock the job held stops instead of waiting for ever.
fn draw_stopped(world: &'static World, e: &Engine, payload: &(dyn std::any::Any + Send)) {
    let text = payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_default();
    let first = text.lines().next().unwrap_or("");
    let path: Vec<String> = e
        .call_stack
        .iter()
        .rev()
        .take(6)
        .map(|a| format!("{a:08x}"))
        .collect();
    let line = if path.is_empty() {
        format!("{first} (in the drawing helper nv-draw)")
    } else {
        format!(
            "{first} (in {}, in the drawing helper nv-draw)",
            path.join(" < ")
        )
    };
    eprintln!("real threads: {line}");
    world.kernel.lock(world);
    guard(&world.stopped).get_or_insert(line);
    world.any_stop.store(true, Ordering::SeqCst);
    world.wake_all_waiters();
    world.kernel.unlock();
}

#[cfg(test)]
mod tests;
