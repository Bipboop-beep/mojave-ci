//! Real threads (the default in play, `NV_THREADS=real`; ADR-0015, migration steps 5, 7, 8 and 9):
//! the game's threads run side by side on their own cores, as they do in the original, instead
//! of one at a time on the stepped host ([`crate::thread_host`]: `NV_THREADS=stepped`, the
//! engine's own default and the reference mode for tests, recordings and traces).
//!
//! **Per-thread context, shared world (step 5).** Each game thread runs on its own OS thread with
//! its own [`Engine`]: its registers live in its Rust frames as before, and the engine holds its
//! call stack, call cache, TLS block, guest stack for locals, x87 control word (the FPU register
//! of its OS thread, loaded from its TLS block), thread-local storage values, last-error code and
//! clock reading ([`Ctx`], [`Engine::real`]). What they share: guest memory (each engine holds a
//! view of the one memory, `Mem::start_sharing`: the same block, so loads and stores are the same
//! instructions as before), the kernel objects (`Engine::kernel`, one table every engine points
//! at, changed only under the kernel lock below), the function table (each engine has a copy made
//! from a template at start; functions registered later reach every engine, [`registered`]) and
//! the clock (every engine counts from the same real-time mark). The main thread's engine is the
//! host's own; the host touches it only between frames, as with stepped threads.
//!
//! **Real synchronisation (step 7).** The exe has no inline `lock`-prefixed instruction and no
//! memory `xchg` outside the C runtime's exception-handler cache lock (`0127073c`, counted over the
//! unpacked exe's code, measure/real-threads): every interlocked operation of the game goes
//! through the `Interlocked*` imports, which here are real atomic operations on the guest word
//! (sequentially consistent, as `lock`-prefixed instructions are; a word not 4-aligned is
//! serialised by a lock of its own). Critical sections keep their owner, holds, waiters and spin
//! count in their own guest `RTL_CRITICAL_SECTION` words, as Windows does: an uncontended enter
//! or leave is one atomic operation on the section and touches nothing shared; a contended enter
//! spins the section's spin count, then parks until the leave wakes it. `TlsGetValue`,
//! `TlsSetValue`, `GetCurrentThreadId`, `GetLastError` and `SetLastError` answer from the calling
//! thread's context, and so do `FlsGetValue` and `FlsSetValue` (found by name; the C runtime reads
//! its per-thread data through them on every thread); none of them takes the kernel lock. `Sleep`
//! sleeps for real (`Sleep(0)` yields). Events, semaphores and thread handles stay in the kernel
//! table: a wait checks them under the kernel lock and, when not signalled, the thread parks; a
//! change of an object (`SetEvent`, `ReleaseSemaphore`, a thread's end:
//! `thread_host::signal_object`) wakes only the threads waiting on that object, as Windows wakes
//! them. (Waking every waiter at every change kept about 12 cores busy in Goodsprings.)
//!
//! **Allocator and platform locks (step 8).** The heap (and the asked sizes `_msize` reads) is
//! behind one lock (`Mem`'s shared state). Every other platform function, the Direct3D 9, sound,
//! file, window and process ones, runs under one re-entrant kernel lock ([`locked_call`]), so the
//! platform layer's state (`Kernel::platform`) is changed by one thread at a time. The exe creates
//! its Direct3D device with `D3DCREATE_MULTITHREADED` (behaviour flags 0x54, `d3dxreal.rs`'s
//! `GAME_BEHAVIOR`), so the device itself serialises calls too; the lock keeps the platform's own
//! bookkeeping right. Pure functions are left outside it: the clock imports and D3DX's matrix,
//! vector and plane maths. The Direct3D 9 device and its objects (the layer's `device_calls`,
//! about 7,000 calls a frame) take a lock of their own instead, the device lock
//! ([`device_call`]); kernel-locked code that reaches the device's state takes it inside the
//! kernel lock ([`device_guard`]). **Lock order: the kernel lock, then the device lock; never the
//! kernel lock while the device lock is held.** Device functions touch no kernel object and no
//! last-error code, so they never need the kernel lock; their state is the layer's device state,
//! behind a pointer of its own (`Engine::device`, `units::platform::DeviceRef`), so they never
//! make a reference to the kernel either.
//!
//! **The host (step 9).** [`start`] turns real threads on for an engine before the game's `main`
//! runs; from then on `CreateThread` starts a real OS thread at once (or at `ResumeThread` to 0).
//! A thread that stops (an untranslated function, a fault) ends the run at main's next frame end,
//! naming the thread. **Diagnostics force stepped threads** (R6): a trace, a recording, a profile,
//! the heap census, the touch census, a watch, a per-call hook: [`start`] refuses and the run goes
//! on stepped. Three run with real threads: the block check (`NV_BLOCK_CHECK`; it sees allocations
//! and frees, each named with its thread, not stores), `NV_REAL_DUMP` ([`dump_threads`]; with
//! `NV_HANG_DUMP=SECS` also printed when main begins no frame for SECS seconds, [`watch_for_hangs`]) and
//! `NV_LOCK_STATS` (each frame's waits for the locks, [`LockStats`]).
//!
//! **Page-table changes.** Mapping pages is safe while other threads run (the page is committed
//! before the table says so). Handing pages back to the system is not: another thread may be
//! between its page test and its access. So unmapped pages stay committed (marked kept) and go
//! back only at a barrier ([`World::barrier`]): every game thread stopped at a safe point (a
//! platform call, an interlocked operation, a wait or sleep), done by the host between frames when
//! enough pages wait (`HAND_BACK_AT`).
//!
//! **What Rust's model says.** Two threads that access the same guest bytes without the game's
//! own synchronisation, one of them writing, are a data race: undefined behaviour in Rust's and
//! LLVM's model, where the original's races were defined by the processor (`mem.rs`, "Threads").
//! We rely on LLVM emitting plain moves for raw-pointer accesses and moving none across a call it
//! cannot see through; the game's synchronisation is such calls. A loop in typed code that waits
//! on guest memory must make such a call (docs/ENGINE_CRATE.md, "A risk for later").

use crate::abi::{AbiFn, Ret};
use crate::engine::AddrMap;
use crate::ptr::Ptr;
use crate::thread_host::{RunState, Signalled, ThreadHost, MAIN_THREAD_ID};
use crate::Engine;
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

#[path = "real_sync.rs"]
mod sync;
pub(crate) use sync::{handle_closed, sync_object, take_all_sync};

/// The kept pages over the limit that make the host hand them back at a frame's end (64 MB): a
/// barrier is a few hundred microseconds, so not every frame.
pub(crate) const HAND_BACK_AT: usize = 16384;

/// The synchronisation imports real threads replace with their own ([`sync_import`]).
const SYNC_IMPORTS: [&str; 17] = [
    "InterlockedIncrement",
    "InterlockedDecrement",
    "InterlockedExchange",
    "InterlockedExchangeAdd",
    "InterlockedCompareExchange",
    "TlsGetValue",
    "TlsSetValue",
    "GetCurrentThreadId",
    "GetLastError",
    "SetLastError",
    "EnterCriticalSection",
    "LeaveCriticalSection",
    "TryEnterCriticalSection",
    "InitializeCriticalSection",
    "DeleteCriticalSection",
    "InitializeCriticalSectionAndSpinCount",
    "Sleep",
];

/// Imports that only read the calling thread's clock or work on guest memory they are given:
/// they run outside the kernel lock as they are.
fn unlocked_import(name: &str) -> bool {
    matches!(
        name,
        "GetTickCount" | "timeGetTime" | "QueryPerformanceCounter" | "QueryPerformanceFrequency"
    ) || name.starts_with("D3DXMatrix")
        || name.starts_with("D3DXVec")
        || name.starts_with("D3DXPlane")
}

mod barrier;

/// The bytes of a real game thread's OS stack, as the stepped host's coroutines have.
const THREAD_STACK: usize = 64 << 20;

fn guard<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn wait<'a, T>(cv: &Condvar, g: MutexGuard<'a, T>) -> MutexGuard<'a, T> {
    cv.wait(g).unwrap_or_else(PoisonError::into_inner)
}

fn wait_for<'a, T>(cv: &Condvar, g: MutexGuard<'a, T>, t: Duration) -> MutexGuard<'a, T> {
    cv.wait_timeout(g, t)
        .unwrap_or_else(PoisonError::into_inner)
        .0
}

thread_local! {
    /// This OS thread's token for the kernel lock's owner word (never 0).
    static TOKEN: u64 = {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        NEXT.fetch_add(1, Ordering::Relaxed)
    };
    /// Whether this OS thread is counted as running game code ([`World::enter_guest`]).
    static COUNTED: Cell<bool> = const { Cell::new(false) };
    /// This OS thread runs a game thread other than main ([`run_thread`]); [`LockStats`] counts
    /// its waits apart from main's (and the host's).
    static GAME_THREAD: Cell<bool> = const { Cell::new(false) };
    /// This OS thread's game thread id for the kernel lock's holder word (0: main or the host).
    static GAME_ID: Cell<u32> = const { Cell::new(0) };
}

/// [`LockStats`]' row for this OS thread: 0 the main thread (or the host's), 1 another game thread.
fn role() -> usize {
    usize::from(GAME_THREAD.with(Cell::get))
}

/// Whether the running OS thread runs a game thread other than main (the hitch log's counters, `crate::hitch`).
#[inline]
pub fn on_other_game_thread() -> bool {
    GAME_THREAD.with(Cell::get)
}

/// Whether a wait here is timed: `NV_LOCK_STATS` is on, or the hitch log counts main's waits (this is main).
#[inline]
fn timed_wait() -> bool {
    lock_stats().is_some() || (crate::hitch::on() && role() == 0)
}

/// Main waited `d` for `kind` at `site` (the hitch log's counts; nothing for another game thread or with it off).
#[inline]
fn hitch_wait(kind: crate::hitch::WaitKind, site: u32, d: Duration) {
    if role() == 0 && crate::hitch::on() {
        crate::hitch::main_wait(kind, site, d.as_nanos().min(u128::from(u64::MAX)) as u64);
    }
}

/// One kind of wait in [`LockStats`]: the time, how many and the longest, since the last frame.
#[derive(Default)]
struct WaitSum {
    ns: AtomicU64,
    count: AtomicU64,
    max_ns: AtomicU64,
}

impl WaitSum {
    fn add(&self, d: Duration) {
        let ns = d.as_nanos().min(u128::from(u64::MAX)) as u64;
        self.ns.fetch_add(ns, Ordering::Relaxed);
        self.count.fetch_add(1, Ordering::Relaxed);
        self.max_ns.fetch_max(ns, Ordering::Relaxed);
    }

    /// The sums since the last take, in microseconds (time, count, longest), and a new start.
    fn take(&self) -> (u64, u64, u64) {
        (
            self.ns.swap(0, Ordering::Relaxed) / 1000,
            self.count.swap(0, Ordering::Relaxed),
            self.max_ns.swap(0, Ordering::Relaxed) / 1000,
        )
    }
}

/// `NV_LOCK_STATS=FILE` (a diagnostic of real threads): per main frame, how long the main thread
/// and the other game threads waited for the kernel lock, for critical sections (all behind one
/// table and one condition variable), for kernel objects (events, semaphores, threads) and in
/// sleeps; how many section leaves woke waiters and how many of those waiters found the section
/// still held; and how long the host held the kernel lock between frames. One line a frame
/// ([`Ctx::frame_ended`]), in microseconds.
/// Waits by (kind, site, argument): nanoseconds and count ([`LockStats::sites`]).
type SiteTable = std::collections::HashMap<(u8, u32, u32), (u64, u32)>;

struct LockStats {
    kernel: [WaitSum; 2],
    /// Waits for the device lock ([`World::device`]: the Direct3D 9 device's calls), apart from the
    /// kernel lock's: main, others.
    device: [WaitSum; 2],
    section: [WaitSum; 2],
    object: [WaitSum; 2],
    sleep: [WaitSum; 2],
    notifies: AtomicU64,
    spurious: AtomicU64,
    /// How many times a thread blocked on objects woke ([`World::wait_for_objects`]): main, others.
    wakes: [AtomicU64; 2],
    host_hold: WaitSum,
    host_since: Mutex<Option<std::time::Instant>>,
    /// The host's frame-end barrier (every game thread stopped at a safe point to hand kept pages
    /// back, [`World::frame_ended`]): how long main waited in it.
    barrier: WaitSum,
    /// This frame's sleeps and object waits by the game function that made them (the caller on the call
    /// stack), with the sleep's milliseconds or the object (main) or the thread's id: ns and count. A frame
    /// whose main-thread waits passed [`SITE_FRAME_MS`] writes them to the `.sites` file beside the
    /// statistics ([`LockStats::wait_at`]).
    sites: Mutex<SiteTable>,
    sites_out: Mutex<Option<std::io::BufWriter<std::fs::File>>>,
    out: Mutex<std::io::BufWriter<std::fs::File>>,
    frames: AtomicU64,
}

/// Whether `NV_LOCK_STATS` is on ([`LockStats`]).
pub(crate) fn lock_stats_on() -> bool {
    lock_stats().is_some()
}

/// [`LockStats`] when `NV_LOCK_STATS` names a file that could be made; read once.
fn lock_stats() -> Option<&'static LockStats> {
    static STATS: std::sync::OnceLock<Option<LockStats>> = std::sync::OnceLock::new();
    STATS
        .get_or_init(|| {
            let path = std::env::var_os("NV_LOCK_STATS")?;
            let file = std::fs::File::create(&path)
                .map_err(|why| eprintln!("NV_LOCK_STATS: {}: {why}", path.to_string_lossy()))
                .ok()?;
            let mut out = std::io::BufWriter::new(file);
            use std::io::Write;
            let _ = writeln!(
                out,
                "frame\tclock_us\tmain_kernel_us\tmain_kernel_n\tmain_kernel_max_us\tgame_kernel_us\t\
                 game_kernel_n\tgame_kernel_max_us\tmain_section_us\tmain_section_n\t\
                 main_section_max_us\tgame_section_us\tgame_section_n\tgame_section_max_us\t\
                 main_object_us\tmain_object_n\tmain_object_max_us\tgame_object_us\t\
                 game_object_n\tgame_object_max_us\tmain_sleep_us\tmain_sleep_n\tgame_sleep_us\t\
                 game_sleep_n\tsection_notifies\tsection_spurious\thost_hold_us\tmain_wakes\tgame_wakes\t\
                 barrier_us\tmain_device_us\tmain_device_n\tmain_device_max_us\tgame_device_us\t\
                 game_device_n\tgame_device_max_us"
            );
            Some(LockStats {
                kernel: Default::default(),
                device: Default::default(),
                section: Default::default(),
                object: Default::default(),
                sleep: Default::default(),
                notifies: AtomicU64::new(0),
                spurious: AtomicU64::new(0),
                wakes: Default::default(),
                host_hold: WaitSum::default(),
                barrier: WaitSum::default(),
                sites: Mutex::new(std::collections::HashMap::new()),
                sites_out: Mutex::new(
                    std::fs::File::create(format!("{}.sites", path.to_string_lossy()))
                        .ok()
                        .map(std::io::BufWriter::new),
                ),
                host_since: Mutex::new(None),
                out: Mutex::new(out),
                frames: AtomicU64::new(0),
            })
        })
        .as_ref()
}

/// A frame whose main-thread sleeps and object waits passed this (ms) writes them by site ([`LockStats::sites`]).
const SITE_FRAME_MS: u64 = 50;

/// The game function that called the running import: the caller on `e`'s call stack (0 when none).
fn wait_site(e: &Engine) -> u32 {
    e.call_stack.iter().rev().nth(1).copied().unwrap_or(0)
}

impl LockStats {
    /// A wait of `kind` made by `site`: main's sleep of `arg` ms (0) or object wait on handle `arg` (1), or a
    /// game thread's sleep (2) or object wait (3), `arg` its id.
    fn wait_at(&self, kind: u8, site: u32, arg: u32, d: Duration) {
        let ns = d.as_nanos().min(u128::from(u64::MAX)) as u64;
        let mut sites = guard(&self.sites);
        let at = sites.entry((kind, site, arg)).or_insert((0, 0));
        at.0 += ns;
        at.1 += 1;
    }

    /// Main's frame ended (the host took the kernel lock): the frame's line, and the hold starts.
    fn frame_ended(&self, clock_us: u64) {
        use std::io::Write;
        let frame = self.frames.fetch_add(1, Ordering::Relaxed) + 1;
        let mut line = format!("{frame}\t{clock_us}");
        for sums in [&self.kernel, &self.section, &self.object] {
            for s in sums {
                let (us, n, max) = s.take();
                line.push_str(&format!("\t{us}\t{n}\t{max}"));
            }
        }
        for s in &self.sleep {
            let (us, n, _) = s.take();
            line.push_str(&format!("\t{us}\t{n}"));
        }
        let (hold, _, _) = self.host_hold.take();
        line.push_str(&format!(
            "\t{}\t{}\t{hold}\t{}\t{}",
            self.notifies.swap(0, Ordering::Relaxed),
            self.spurious.swap(0, Ordering::Relaxed),
            self.wakes[0].swap(0, Ordering::Relaxed),
            self.wakes[1].swap(0, Ordering::Relaxed)
        ));
        line.push_str(&format!("\t{}", self.barrier.take().0));
        for s in &self.device {
            let (us, n, max) = s.take();
            line.push_str(&format!("\t{us}\t{n}\t{max}"));
        }
        let sites = std::mem::take(&mut *guard(&self.sites));
        let main_ns: u64 = sites
            .iter()
            .filter(|(k, _)| k.0 < 2)
            .map(|(_, v)| v.0)
            .sum();
        if main_ns > SITE_FRAME_MS * 1_000_000 {
            if let Some(out) = guard(&self.sites_out).as_mut() {
                let mut rows: Vec<_> = sites.into_iter().collect();
                rows.sort_by_key(|r| std::cmp::Reverse(r.1 .0));
                for ((kind, site, arg), (ns, n)) in rows.into_iter().take(24) {
                    let what = [
                        "main sleep ms",
                        "main object",
                        "game sleep thread",
                        "game object thread",
                    ][usize::from(kind)];
                    let ms = ns as f64 / 1e6;
                    let _ = writeln!(out, "{frame}\t{what}\t{site:08x}\t{arg:x}\t{ms:.1}\t{n}");
                }
                let _ = out.flush();
            }
        }
        let mut out = guard(&self.out);
        let _ = writeln!(out, "{line}");
        if frame % 60 == 0 {
            let _ = out.flush();
        }
        drop(out);
        *guard(&self.host_since) = Some(std::time::Instant::now());
    }

    /// The host gives the kernel lock back for main's next frame.
    fn frame_begins(&self) {
        if let Some(t) = guard(&self.host_since).take() {
            self.host_hold.add(t.elapsed());
        }
    }
}

fn token() -> u64 {
    TOKEN.with(|t| *t)
}

/// Who held the kernel lock when a wait of main's passed a millisecond ([`KernelLock::acquire_here`]): its game
/// thread id, the platform function it took the lock for, its processor time then and when that was.
struct Seen {
    thread: u32,
    call: u32,
    /// [`KernelLock::holder_site`] then (0: none).
    site: usize,
    /// What the holder was waiting for on the render thread then (`thread_cpu::render_wait_of`).
    render_wait: u32,
    cpu_ns: Option<u64>,
    at: std::time::Instant,
}

/// A platform function's name for the hitch log: its import name, else its kind of platform code and the offset in
/// that kind's range (a COM object's method: "DirectShow platform object +0x30"), else empty.
fn call_words(w: &World, call: u32) -> String {
    if call == 0 {
        return String::new();
    }
    if let Some(name) = w.import_names.get(&call) {
        return name.to_string();
    }
    crate::profile::platform_kind(call).map_or_else(String::new, |(kind, base)| {
        format!("{kind} +{:#x}", call - base)
    })
}

/// A [`KernelLock::holder_site`] number as `file:line` (empty for 0).
fn site_words(site: usize) -> String {
    if site == 0 {
        return String::new();
    }
    // SAFETY: only `kernel_guard` stores it, from a `&'static Location<'static>`.
    let at = unsafe { &*(site as *const std::panic::Location<'static>) };
    format!("{}:{}", at.file(), at.line())
}

/// The kernel lock: re-entrant (a platform function that calls game code that calls another
/// takes it again), released whole by a wait ([`KernelLock::wait_change`]), whose condition
/// variable every change of an object's state wakes.
struct KernelLock {
    /// The holder's [`token`], 0 when free.
    owner: AtomicU64,
    /// How many times the holder holds it (only the holder changes it).
    depth: AtomicU32,
    /// Threads waiting to take it.
    waiters: AtomicU32,
    /// An object's state changed while it was held ([`Ctx::changed`]): its release wakes waiters.
    dirty: AtomicBool,
    m: Mutex<()>,
    free: Condvar,
    changed: Condvar,
    /// The holder's game thread id (0: main or the host) and the platform function it took the lock for (0:
    /// outside one), for the hitch log's naming of a long wait of main's ([`crate::hitch::LockHolder`]). Set by
    /// the holder only, relaxed: a waiter reads them as a hint.
    holder: AtomicU32,
    holder_call: AtomicU32,
    /// Where outside a platform call the holder took it ([`kernel_guard`]'s caller, a `&'static Location` as a
    /// number; 0: none), and how many times it has been taken (the holder counts each first take): a waiter tells
    /// one long hold from many short ones by it.
    holder_site: AtomicUsize,
    takes: AtomicU32,
    /// The device lock ([`World::device`]): its waits count apart in [`LockStats`].
    device: bool,
}

impl KernelLock {
    fn new() -> Self {
        Self::made(false)
    }

    /// The device lock: as the kernel lock, its waits counted apart.
    fn device() -> Self {
        Self::made(true)
    }

    fn made(device: bool) -> Self {
        KernelLock {
            device,
            owner: AtomicU64::new(0),
            depth: AtomicU32::new(0),
            holder: AtomicU32::new(0),
            holder_call: AtomicU32::new(0),
            holder_site: AtomicUsize::new(0),
            takes: AtomicU32::new(0),
            waiters: AtomicU32::new(0),
            dirty: AtomicBool::new(false),
            m: Mutex::new(()),
            free: Condvar::new(),
            changed: Condvar::new(),
        }
    }

    fn held_here(&self) -> bool {
        self.owner.load(Ordering::Relaxed) == token()
    }

    /// Takes it (again, when this thread holds it). A safe point for the barrier.
    fn lock(&self, w: &World) {
        let me = token();
        if self.owner.load(Ordering::Relaxed) == me {
            self.depth
                .store(self.depth.load(Ordering::Relaxed) + 1, Ordering::Relaxed);
            return;
        }
        w.safe_point();
        if self
            .owner
            .compare_exchange(0, me, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            let was = w.leave_guest();
            self.acquire(me, w);
            if was {
                w.enter_guest();
            }
        }
        self.depth.store(1, Ordering::Relaxed);
        self.holder
            .store(GAME_ID.with(Cell::get), Ordering::Relaxed);
        self.holder_call.store(0, Ordering::Relaxed);
        self.holder_site.store(0, Ordering::Relaxed);
        // Only the holder writes it: a plain load and store, no atomic read-modify-write.
        self.takes.store(
            self.takes.load(Ordering::Relaxed).wrapping_add(1),
            Ordering::Relaxed,
        );
    }

    /// Waits until it is free and takes it (not held by this thread). With `NV_LOCK_STATS` the
    /// wait is counted ([`LockStats`]).
    #[cold]
    fn acquire(&self, me: u64, w: &World) {
        let started = timed_wait().then(std::time::Instant::now);
        // Main's waits for the kernel lock name their holder when they pass a millisecond.
        let named = started.is_some() && role() == 0 && !self.device && crate::hitch::on();
        let takes_before = self.takes.load(Ordering::Relaxed);
        let seen = self.acquire_here(me, named.then_some(w.run));
        if let (Some(t), Some(seen)) = (started, seen) {
            let cpu_ns = seen
                .cpu_ns
                .zip(crate::thread_cpu::cpu_ns(w.run, seen.thread))
                .map(|(before, after)| after.saturating_sub(before));
            let call_name = call_words(w, seen.call);
            crate::hitch::lock_holder(
                w.run,
                crate::hitch::LockHolder {
                    section: 0,
                    thread: seen.thread,
                    start: crate::thread_cpu::start_of(w.run, seen.thread),
                    call: seen.call,
                    call_name,
                    wait_ns: t.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64,
                    measured_ns: seen.at.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64,
                    cpu_ns,
                    site: site_words(seen.site),
                    render_wait: seen.render_wait,
                    // Other threads' takes while main waited (this one's own comes after): 0 is one long hold.
                    handoffs: self
                        .takes
                        .load(Ordering::Relaxed)
                        .wrapping_sub(takes_before),
                },
            );
        }
        if let Some(t) = started {
            let d = t.elapsed();
            if let Some(s) = lock_stats() {
                let sums = if self.device { &s.device } else { &s.kernel };
                sums[role()].add(d);
            }
            use crate::hitch::WaitKind;
            let kind = if self.device {
                WaitKind::DeviceLock
            } else {
                WaitKind::KernelLock
            };
            hitch_wait(kind, 0, d);
        }
    }

    /// Spins, then parks until it takes the lock. With `named` (main's timed wait for the kernel lock), a wait
    /// still going after [`crate::hitch::HOLDER_WAIT_NS`] notes who holds the lock then and that thread's
    /// processor time ([`Seen`]); otherwise nothing is read.
    fn acquire_here(&self, me: u64, named: Option<usize>) -> Option<Seen> {
        for _ in 0..64 {
            std::hint::spin_loop();
            if self.owner.load(Ordering::Relaxed) == 0
                && self
                    .owner
                    .compare_exchange(0, me, Ordering::Acquire, Ordering::Relaxed)
                    .is_ok()
            {
                return None;
            }
        }
        let mut g = guard(&self.m);
        self.waiters.fetch_add(1, Ordering::SeqCst);
        let parked = std::time::Instant::now();
        let mut seen = None;
        while self
            .owner
            .compare_exchange(0, me, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            if let Some(run) = named.filter(|_| seen.is_none()) {
                let left = Duration::from_nanos(crate::hitch::HOLDER_WAIT_NS)
                    .saturating_sub(parked.elapsed());
                if !left.is_zero() {
                    g = wait_for(&self.free, g, left);
                    continue;
                }
                let thread = self.holder.load(Ordering::Relaxed);
                seen = Some(Seen {
                    thread,
                    call: self.holder_call.load(Ordering::Relaxed),
                    site: self.holder_site.load(Ordering::Relaxed),
                    render_wait: crate::thread_cpu::render_wait_of(run, thread),
                    cpu_ns: crate::thread_cpu::cpu_ns(run, thread),
                    at: std::time::Instant::now(),
                });
            }
            g = wait(&self.free, g);
        }
        self.waiters.fetch_sub(1, Ordering::SeqCst);
        seen
    }

    /// Gives one hold back; the last wakes the waiters of a change made under it and one thread
    /// waiting to take it.
    fn unlock(&self) {
        let depth = self.depth.load(Ordering::Relaxed) - 1;
        self.depth.store(depth, Ordering::Relaxed);
        if depth > 0 {
            return;
        }
        // Only the holder sets it, so a plain load answers for the common case (nothing changed)
        // without an atomic exchange on every release.
        if self.dirty.load(Ordering::Relaxed) {
            self.dirty.store(false, Ordering::Relaxed);
            let _g = guard(&self.m);
            self.changed.notify_all();
        }
        self.owner.store(0, Ordering::SeqCst);
        if self.waiters.load(Ordering::SeqCst) > 0 {
            let _g = guard(&self.m);
            self.free.notify_one();
        }
    }

    /// Gives every hold of this thread back, answering how many (none when it holds none) and what the holder was
    /// in ([`Holds`]).
    fn release_all(&self) -> Holds {
        if !self.held_here() {
            return Holds::default();
        }
        let held = Holds {
            depth: self.depth.load(Ordering::Relaxed),
            call: self.holder_call.load(Ordering::Relaxed),
            site: self.holder_site.load(Ordering::Relaxed),
        };
        self.depth.store(1, Ordering::Relaxed);
        self.unlock();
        held
    }

    /// Takes it again with the holds [`KernelLock::release_all`] gave back (nothing for none), and the platform
    /// function and port code site the holder was in then: a call that gives the lock back part way (a decode
    /// outside it, a wait) is still named by the hitch log when it works under the lock again.
    fn take_again(&self, w: &World, held: Holds) {
        if held.depth > 0 {
            self.lock(w);
            self.depth.store(held.depth, Ordering::Relaxed);
            self.holder_call.store(held.call, Ordering::Relaxed);
            self.holder_site.store(held.site, Ordering::Relaxed);
        }
    }

    /// Held by this thread: gives it back whole, waits until an object changes state (or
    /// `timeout`), and takes it again. The thread is not running game code meanwhile.
    fn wait_change(&self, w: &World, timeout: Option<Duration>) {
        let me = token();
        debug_assert!(self.held_here());
        let depth = self.depth.load(Ordering::Relaxed);
        let call = self.holder_call.load(Ordering::Relaxed);
        let site = self.holder_site.load(Ordering::Relaxed);
        let mut g = guard(&self.m);
        // Released while `m` is held, so a change made by the next holder is notified only once
        // this thread waits (it takes `m` to notify).
        if self.dirty.swap(false, Ordering::Relaxed) {
            self.changed.notify_all();
        }
        self.depth.store(0, Ordering::Relaxed);
        self.owner.store(0, Ordering::SeqCst);
        if self.waiters.load(Ordering::SeqCst) > 0 {
            self.free.notify_one();
        }
        let was = w.leave_guest();
        g = match timeout {
            Some(t) => wait_for(&self.changed, g, t),
            None => wait(&self.changed, g),
        };
        drop(g);
        if self
            .owner
            .compare_exchange(0, me, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            self.acquire(me, w);
        }
        self.depth.store(depth, Ordering::Relaxed);
        self.holder
            .store(GAME_ID.with(Cell::get), Ordering::Relaxed);
        self.holder_call.store(call, Ordering::Relaxed);
        self.holder_site.store(site, Ordering::Relaxed);
        if was {
            w.enter_guest();
        }
    }
}

/// What [`KernelLock::release_all`] gave back: the thread's holds (0: it held none) and the platform function and
/// port code site its hold was named by, which [`KernelLock::take_again`] restores.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Holds {
    depth: u32,
    call: u32,
    site: usize,
}

/// A critical section's owner (a thread id, 0 when free) and its count of holds.
#[derive(Default, Clone, Copy)]
struct Section {
    owner: u32,
    count: u32,
}

/// An engine moved to the OS thread that runs it (or kept as the template).
struct SendEngine(Box<Engine>);

// SAFETY: a thread's engine is used by the one OS thread it is moved to; what it shares with other
// engines (memory, the kernel table, the template's tables) is reached under the locks the module
// documentation names. Its `Rc`s (test doubles, the open handler) are not copied into it
// (`Engine::thread_context`).
unsafe impl Send for SendEngine {}

/// What the real threads of one run share.
pub struct World {
    /// The run this world is (`crate::units::platform::KernelRef::id`): the key of the hitch log's run-wide records
    /// (a test process runs several at once).
    run: usize,
    kernel: KernelLock,
    /// The device lock: the Direct3D 9 platform functions' own ([`device_call`], the layer's
    /// `device_calls`), so the thousands of device calls a frame do not take the kernel lock.
    /// Taken inside the kernel lock where both are held (a kernel-locked function that reaches the
    /// device's state: [`device_guard`]), never the other way round.
    device: KernelLock,
    /// Critical sections not 4-aligned (a fallback): their owners and holds. Aligned ones keep
    /// theirs in their own guest words (`section_words`).
    sections: Mutex<AddrMap<u32, Section>>,
    /// The threads parked waiting for a critical section, each with its section's address.
    section_parkers: Mutex<Vec<std::sync::Arc<Waiter>>>,
    /// Interlocked operations on words that are not 4-aligned.
    unaligned: Mutex<()>,
    /// Game threads running game code ([`World::enter_guest`]).
    running: AtomicUsize,
    /// A barrier is on: threads stop at their next safe point.
    stop: AtomicBool,
    barrier: Mutex<()>,
    barrier_moved: Condvar,
    /// Functions registered after the start, in order ([`registered`]).
    late: Mutex<Vec<(u32, AbiFn)>>,
    late_count: AtomicUsize,
    /// The import slots and their names (the kernel table's, copied at the start).
    import_names: AddrMap<u32, &'static str>,
    /// The engine new threads' engines are made from.
    template: Mutex<Option<SendEngine>>,
    /// The first stop of a game thread other than main, for main's next frame end.
    stopped: Mutex<Option<String>>,
    /// A game thread that has run has a suspend count above 0 (`SuspendThread`): threads look at
    /// their own at their next platform call, wait or sleep and park there ([`park_if_suspended`]):
    /// each thread's flag by its index in the thread host's list ([`Ctx::suspend`]), set under
    /// the kernel lock ([`suspends_changed`]).
    suspend_flags: Mutex<Vec<(usize, std::sync::Arc<AtomicBool>)>>,
    /// The threads blocked in a wait on kernel objects, each with its objects
    /// ([`World::wait_for_objects`]): a change of an object wakes only its own waiters.
    waiters: Mutex<Vec<std::sync::Arc<Waiter>>>,
    /// How many threads are in [`World::waiters`] (read without its lock: [`sync`]'s releases
    /// look at it before they look for those waiters).
    waiters_n: AtomicUsize,
    /// Events and semaphores by handle, kept off the kernel lock ([`sync`]).
    sync: Mutex<AddrMap<u32, std::sync::Arc<sync::Object>>>,
    /// Moved on when an event or a semaphore is made or closed: each thread's handle cache
    /// ([`Ctx::sync_cache`]) starts again.
    sync_epoch: AtomicU64,
    /// How many times blocked threads woke from waits on objects (all threads, the whole run).
    wakes: AtomicU64,
    /// Of [`World::wakes`], the passes whose park returned without a wake: at the wait's timeout,
    /// or early, as the system may return a park (`std::thread::park_timeout` allows it; Windows'
    /// waits on an address returned early hundreds of times a second while other threads of the
    /// process woke threads on many addresses, measured 2026-11-11). Such a pass looks once and
    /// parks again; it is not a wake.
    unwoken: AtomicU64,
    /// Threads parked by a suspend now, and parks so far ([`park_if_suspended`]).
    parked: AtomicU32,
    parks: AtomicU32,
    /// `SuspendThread` calls so far ([`suspend_called`]).
    suspends: AtomicU32,
    /// [`World::stopped`] holds a stop: the main thread's check before each sleep's end is one
    /// load ([`main_stop_check`]).
    any_stop: AtomicBool,
    /// [`start`] took the kernel lock on the host's thread for the start-up (the C runtime's, the
    /// static initializers, the host's own use of the kernel table); the first frame gives it back
    /// ([`Ctx::frame_begins`]).
    held_from_start: AtomicBool,
    /// Each thread-local storage index's generation: `TlsAlloc` and `TlsFree` move it on, so a
    /// value a thread set before reads 0 ([`Ctx::tls`]).
    tls_gen: Box<[AtomicU32]>,
    /// The same for fiber-local storage (`FlsAlloc`, `FlsFree`), and which indexes are allocated
    /// (`FlsSetValue` answers 0 for one that is not): real threads keep FLS values per thread too
    /// ([`Ctx::fls`]), off the kernel lock.
    fls_gen: Box<[AtomicU32]>,
    fls_in_use: Box<[AtomicBool]>,
    /// `NV_REAL_DUMP` (a diagnostic): every thread's record, for [`dump_threads`].
    dump: Option<Dump>,
    /// Frames main has begun ([`Ctx::frame_begins`]): `NV_HANG_DUMP`'s watchdog ([`watch_for_hangs`]) reads it.
    frames: AtomicU64,
}

impl World {
    fn new(import_names: AddrMap<u32, &'static str>, run: usize) -> Self {
        World {
            run,
            kernel: KernelLock::new(),
            device: KernelLock::device(),
            sections: Mutex::new(AddrMap::default()),
            section_parkers: Mutex::new(Vec::new()),
            unaligned: Mutex::new(()),
            running: AtomicUsize::new(0),
            stop: AtomicBool::new(false),
            barrier: Mutex::new(()),
            barrier_moved: Condvar::new(),
            late: Mutex::new(Vec::new()),
            late_count: AtomicUsize::new(0),
            import_names,
            template: Mutex::new(None),
            stopped: Mutex::new(None),
            suspend_flags: Mutex::new(Vec::new()),
            waiters: Mutex::new(Vec::new()),
            waiters_n: AtomicUsize::new(0),
            sync: Mutex::new(AddrMap::default()),
            sync_epoch: AtomicU64::new(0),
            wakes: AtomicU64::new(0),
            unwoken: AtomicU64::new(0),
            parked: AtomicU32::new(0),
            parks: AtomicU32::new(0),
            suspends: AtomicU32::new(0),
            any_stop: AtomicBool::new(false),
            held_from_start: AtomicBool::new(false),
            tls_gen: (0..TLS_INDEXES).map(|_| AtomicU32::new(0)).collect(),
            fls_gen: (0..FLS_INDEXES).map(|_| AtomicU32::new(0)).collect(),
            fls_in_use: (0..FLS_INDEXES).map(|_| AtomicBool::new(false)).collect(),
            dump: dump_from_env().then(Dump::default),
            frames: AtomicU64::new(0),
        }
    }

    /// The engine of a new game thread `id` (index `index` in the thread host's list).
    fn context(&'static self, id: u32, index: usize) -> Engine {
        let template = guard(&self.template);
        let template = &template
            .as_ref()
            .expect("real threads' template (made by `start`)")
            .0;
        let mut ctx = template
            .real
            .as_ref()
            .expect("the template is a real thread's engine")
            .for_thread(id, index);
        ctx.record = self.new_record(id);
        guard(&self.suspend_flags).push((index, std::sync::Arc::clone(&ctx.suspend)));
        let mut e = template.thread_context(ctx);
        e.mem.set_view_thread(id);
        if self.dump.is_some() {
            e.set_call_hook(Some(record_call));
        }
        e
    }

    /// `NV_REAL_DUMP`: a new record for thread `id`, listed for [`dump_threads`].
    fn new_record(&self, id: u32) -> Option<std::sync::Arc<ThreadRecord>> {
        let dump = self.dump.as_ref()?;
        let record = std::sync::Arc::new(ThreadRecord::new(id));
        guard(&dump.records).push(record.clone());
        Some(record)
    }

    /// Whether the platform function at `addr` (not a replaced synchronisation import) runs under
    /// the kernel lock.
    fn locked_addr(&self, addr: u32) -> bool {
        match self.import_names.get(&addr) {
            Some(name) => !SYNC_IMPORTS.contains(name) && !unlocked_import(name),
            // A platform object's code (COM methods, `GetProcAddress` answers). Game addresses are
            // the game's code, even where a platform version stands in (the memory manager, the
            // C runtime's heap: on the heap's own lock).
            None => crate::mem::PLATFORM_AREA.contains(&addr),
        }
    }
}

/// A thread blocked in a wait on kernel objects ([`World::wait_for_objects`]).
struct Waiter {
    thread: std::thread::Thread,
    handles: Vec<u32>,
    /// One of its objects changed since it last looked (set under the kernel lock).
    woken: AtomicBool,
    /// It waits for all of its objects at once (`WaitForMultipleObjects` with `bWaitAll`).
    all: bool,
}

/// How long a blocked wait watches for its signal before the thread parks ([`watch_briefly`]):
/// `NV_WAIT_SPIN_US` microseconds; unset, 50 on a machine with more than 2 logical processors
/// and 0 (park at once) on one with 2 or fewer, where a watching thread would hold up the one
/// that is to signal it. Waking a parked thread costs Windows tens of microseconds, and the game's
/// hand-offs answer within that: its file reads go through one thread (OEI's IO thread,
/// `00aa8430`), a request and a semaphore each way, about 12,000 of them in the Goodsprings load,
/// where those wake-ups were most of the time (measure/stutter/REAL-THREADS.md). A thread waiting
/// for longer pays this much CPU, once, most of it yielding (see [`watch_briefly`]).
fn wait_spin() -> Duration {
    static SPIN: std::sync::OnceLock<Duration> = std::sync::OnceLock::new();
    *SPIN.get_or_init(|| {
        let default = if std::thread::available_parallelism().map_or(1, |n| n.get()) > 2 {
            50
        } else {
            0
        };
        let us = std::env::var("NV_WAIT_SPIN_US")
            .ok()
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(default);
        Duration::from_micros(us)
    })
}

/// How long [`watch_briefly`] spins before it yields its time slice between looks.
const WATCH_SPIN_ONLY: Duration = Duration::from_micros(10);

/// Watches `flag` for [`wait_spin`] (or `timeout`, if shorter): whether it was set meanwhile. The
/// first [`WATCH_SPIN_ONLY`] it only spins; after that it yields between looks (`SwitchToThread`,
/// which returns at once when no other thread is ready to run), so a thread that is to set the
/// flag gets the processor when there is no other.
fn watch_briefly(flag: &AtomicBool, timeout: Option<Duration>) -> bool {
    let limit = timeout.map_or(wait_spin(), |t| t.min(wait_spin()));
    if limit.is_zero() {
        return flag.load(Ordering::Acquire);
    }
    let started = std::time::Instant::now();
    loop {
        for _ in 0..64 {
            if flag.load(Ordering::Acquire) {
                return true;
            }
            std::hint::spin_loop();
        }
        let spent = started.elapsed();
        if spent >= limit {
            return flag.load(Ordering::Acquire);
        }
        if spent >= WATCH_SPIN_ONLY {
            std::thread::yield_now();
        }
    }
}

impl World {
    /// Held by this thread (the kernel lock): gives it back whole, parks until one of `me`'s
    /// objects changes ([`object_signalled`]) or `timeout`, and takes it again. The thread is not
    /// running game code meanwhile. A change made after the flag is cleared here unparks it (it
    /// sets the flag under the lock, then unparks), so none is missed. It watches the flag
    /// briefly before it parks ([`watch_briefly`]); an unpark that finds it watching leaves the
    /// next park a spurious return, which the caller's loop takes as any other.
    fn wait_for_objects(&self, me: &Waiter, timeout: Option<Duration>) {
        me.woken.store(false, Ordering::SeqCst);
        let held = self.kernel.release_all();
        let was = self.leave_guest();
        let watched = std::time::Instant::now();
        let mut parked = false;
        if !me.woken.load(Ordering::SeqCst) && !watch_briefly(&me.woken, timeout) {
            match timeout {
                // What is left of the timeout after the watch.
                Some(t) => {
                    let left = t.saturating_sub(watched.elapsed());
                    if !left.is_zero() {
                        std::thread::park_timeout(left);
                        parked = true;
                    }
                }
                None => {
                    std::thread::park();
                    parked = true;
                }
            }
        }
        let unwoken = parked && !me.woken.load(Ordering::SeqCst);
        if was {
            self.enter_guest();
        }
        self.kernel.take_again(self, held);
        self.count_pass(unwoken);
    }

    /// Counts a pass of a blocked wait ([`World::wakes`]); `unwoken`: its park returned without a
    /// wake ([`World::unwoken`]). The pass is counted first, so a reader that loads `unwoken`
    /// before `wakes` never sees more unwoken passes than passes.
    fn count_pass(&self, unwoken: bool) {
        self.wakes.fetch_add(1, Ordering::SeqCst);
        if unwoken {
            self.unwoken.fetch_add(1, Ordering::SeqCst);
        }
        if let Some(s) = lock_stats() {
            s.wakes[role()].fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Wakes every thread blocked in a wait (a game thread stopped: the main thread ends with it).
    fn wake_all_waiters(&self) {
        for o in guard(&self.waiters)
            .iter()
            .chain(guard(&self.section_parkers).iter())
        {
            o.woken.store(true, Ordering::SeqCst);
            o.thread.unpark();
        }
        for o in guard(&self.sync).values() {
            o.wake_all();
        }
    }
}

/// The object `handle` changed so that waiters on it may go on (under the kernel lock,
/// `thread_host::signal_object`): wakes the threads waiting on it, and only them.
pub(crate) fn object_signalled(e: &Engine, handle: u32) {
    let Some(r) = &e.real else { return };
    for o in guard(&r.world.waiters).iter() {
        if o.handles.contains(&handle) {
            o.woken.store(true, Ordering::SeqCst);
            o.thread.unpark();
        }
    }
}

/// One game thread's own part of real threads (`Engine::real`).
pub struct Ctx {
    /// Its id (`GetCurrentThreadId`) and its index in the thread host's list.
    pub id: u32,
    pub index: usize,
    /// Its last-error code (`GetLastError`), swapped into the kernel table around each locked
    /// platform call.
    pub last_error: u32,
    /// Its thread-local storage values (`TlsGetValue`), by index, each with the index's generation
    /// when it was set ([`World::tls_gen`]): a value from before the index was freed or handed out
    /// again reads 0, as Windows clears an index on every thread.
    tls: Vec<(u32, u32)>,
    /// Its fiber-local storage values (`FlsGetValue`), as [`Ctx::tls`] (each game thread is one
    /// fiber).
    fls: Vec<(u32, u32)>,
    /// `NV_REAL_DUMP`: what this thread is doing, for [`dump_threads`]; `None` otherwise.
    record: Option<std::sync::Arc<ThreadRecord>>,
    /// This thread is suspended (`SuspendThread`) and parks at its next platform call, wait or
    /// sleep ([`World::suspend_flags`]).
    suspend: std::sync::Arc<AtomicBool>,
    /// The platform functions behind the kernel lock, by address: what [`locked_call`] runs.
    locked: Locked,
    /// How many of [`World::late`] this engine has taken.
    late_seen: usize,
    /// Events and semaphores this thread looked up, by handle (`None`: not one), while
    /// [`World::sync_epoch`] is [`Ctx::sync_seen`].
    sync_cache: AddrMap<u32, Option<std::sync::Arc<sync::Object>>>,
    sync_seen: u64,
    world: &'static World,
}

/// The functions behind the kernel and device locks ([`Ctx::locked`]), by address; those in the layer's device
/// ranges (`units::platform::layer_device_calls`) also by their place there, so [`device_call`] (once for every
/// Direct3D call the game makes, about 16,000 a frame in a crowded street) finds its function by an index instead
/// of a hash look-up.
#[derive(Clone, Default)]
struct Locked {
    by_addr: AddrMap<u32, AbiFn>,
    /// By the byte offset into the device ranges, laid end to end ([`device_slot`]).
    device: Vec<Option<AbiFn>>,
}

impl Locked {
    fn insert(&mut self, addr: u32, f: AbiFn) {
        self.insert_in(crate::units::platform::layer_device_calls(), addr, f);
    }

    /// [`Locked::insert`] with `ranges` as the device ranges.
    fn insert_in(&mut self, ranges: &[std::ops::Range<u32>], addr: u32, f: AbiFn) {
        self.by_addr.insert(addr, f);
        if let Some(slot) = device_slot_in(ranges, addr) {
            if self.device.len() <= slot {
                self.device.resize(slot + 1, None);
            }
            self.device[slot] = Some(f);
        }
    }

    fn get(&self, addr: u32) -> Option<AbiFn> {
        self.by_addr.get(&addr).copied()
    }

    /// [`Locked::get`] for a device function: by its slot when it has one, else by address.
    #[inline]
    fn device(&self, addr: u32) -> Option<AbiFn> {
        self.device_in(crate::units::platform::layer_device_calls(), addr)
    }

    /// [`Locked::device`] with `ranges` as the device ranges.
    #[inline]
    fn device_in(&self, ranges: &[std::ops::Range<u32>], addr: u32) -> Option<AbiFn> {
        match device_slot_in(ranges, addr) {
            Some(slot) => self.device.get(slot).copied().flatten(),
            None => self.get(addr),
        }
    }
}

/// `addr`'s byte offset into the layer's device ranges laid end to end, `None` outside them.
#[inline]
fn device_slot(addr: u32) -> Option<usize> {
    device_slot_in(crate::units::platform::layer_device_calls(), addr)
}

/// [`device_slot`] in `ranges`.
#[inline]
fn device_slot_in(ranges: &[std::ops::Range<u32>], addr: u32) -> Option<usize> {
    let mut base = 0usize;
    for r in ranges {
        if r.contains(&addr) {
            return Some(base + (addr - r.start) as usize);
        }
        base += r.len();
    }
    None
}

impl Ctx {
    /// A context like this one for game thread `id` at `index`: no TLS values, no last error.
    fn for_thread(&self, id: u32, index: usize) -> Ctx {
        Ctx {
            id,
            index,
            last_error: 0,
            tls: Vec::new(),
            fls: Vec::new(),
            record: None,
            suspend: std::sync::Arc::new(AtomicBool::new(false)),
            locked: self.locked.clone(),
            late_seen: self.late_seen,
            sync_cache: AddrMap::default(),
            sync_seen: u64::MAX,
            world: self.world,
        }
    }

    /// An object's state changed (under the kernel lock): its waiters look again when it is
    /// released (`thread_host::signal`).
    pub(crate) fn changed(&self) {
        // Only the holder sets the flag, which is what lets the release read it plainly.
        debug_assert!(
            self.world.kernel.held_here(),
            "an object changed without the kernel lock"
        );
        self.world.kernel.dirty.store(true, Ordering::Relaxed);
    }

    /// The main thread starts running game code (`true`, counted for the barrier) or ends.
    pub(crate) fn main_runs(&self, runs: bool) {
        if runs {
            self.world.enter_guest();
        } else {
            self.world.leave_guest();
        }
    }

    /// The main thread at its frame's end: gives the kernel lock back whole and stops running game
    /// code (`thread_host::end_main_frame`). Answers the holds to take again.
    pub(crate) fn release_kernel(&self) -> Holds {
        let depth = self.world.kernel.release_all();
        self.world.leave_guest();
        depth
    }

    /// The main thread at its next frame: runs game code again and takes the kernel lock with
    /// `depth` holds ([`Ctx::release_kernel`]).
    pub(crate) fn take_kernel(&self, depth: Holds) {
        self.world.enter_guest();
        self.world.kernel.take_again(self.world, depth);
    }

    /// The host hands a frame to main (`thread_host::begin_main_frame`): the kernel lock it took
    /// at the last frame's end goes back.
    pub(crate) fn frame_begins(&self, host_holds: bool) {
        self.world.frames.fetch_add(1, Ordering::Relaxed);
        if let Some(s) = lock_stats() {
            s.frame_begins();
        }
        if host_holds {
            self.world.kernel.unlock();
        }
        // The hold [`start`] took for the start-up before the first frame.
        if self.world.held_from_start.swap(false, Ordering::SeqCst) {
            self.world.kernel.unlock();
        }
    }
}

/// Turns real threads on for `e`, before the game makes its threads (the host, before the
/// game's `main`): its memory becomes shared, the synchronisation imports become real ones, the
/// other platform functions go behind the kernel lock, and `e` becomes the main thread's engine.
/// Refused (stepped threads stay) while a diagnostic is on, or once a game thread ran stepped; a
/// thread made earlier that has not run yet starts here, on its own OS thread (one made suspended
/// starts when resumed).
///
/// Returns holding the kernel lock on the calling (host's) thread: the start-up before the first
/// frame (the C runtime's, the static initializers, the host's own use of the kernel table) runs
/// with it, and game threads made then wait for it at their first platform call. The first
/// `Ctx::frame_begins` (`thread_host::begin_main_frame`) gives it back. A caller that runs no frames
/// (a test) keeps it: game threads then take it only while the caller waits or sleeps.
pub fn start(e: &mut Engine) -> Result<(), String> {
    if e.real.is_some() {
        return Ok(());
    }
    if let Some(why) = diagnostic_on(e) {
        return Err(format!(
            "NV_THREADS=real: {why} needs stepped threads (they run stepped)"
        ));
    }
    crate::thread_host::ensure_main(e);
    if let Some(t) = e.kernel.threads.list[1..]
        .iter()
        .find(|t| t.state != crate::thread_host::RunState::NotStarted)
    {
        return Err(format!(
            "NV_THREADS=real: game thread {} (start {:08x}) ran stepped already (they run stepped)",
            t.id, t.start
        ));
    }
    // No time slices and no wakes: the threads run beside each other.
    e.slice_hook = None;
    e.slice_len = 0;
    e.slice_left = 0;
    e.kernel.threads.wake_pending = false;
    e.kernel.threads.overrun = false;
    // The kernel table, the device state, the memory and the world below live for good: game
    // threads may still use them after the main engine is gone.
    e.kernel.leak();
    e.device.leak();
    // The compact culling copy's store track (`engine_typed::culling::compact`, NV_CULL_COMPACT on
    // or check) is made before the memory is shared, so every view carries it.
    if std::env::var("NV_CULL_COMPACT").is_ok_and(|v| v == "on" || v == "check") {
        let _ = e.mem.enable_track();
    }
    e.mem.start_sharing();
    let world: &'static World = Box::leak(Box::new(World::new(
        e.kernel.import_names.clone(),
        e.kernel.id(),
    )));
    // The events and semaphores made before (the C runtime's start-up, static initializers): kept
    // off the kernel lock from here as the ones made after ([`sync`]).
    let real_sync = sync::wanted();
    if real_sync {
        sync::adopt(world, e);
    }
    let mut locked = Locked::default();
    let mut addrs = e.registered_addrs();
    addrs.sort_unstable();
    for addr in addrs {
        if let Some(name) = world.import_names.get(&addr) {
            if let Some(f) = sync_import(name) {
                e.register_here(addr, f);
                continue;
            }
            // Events and semaphores off the kernel lock; their platform functions stay behind it
            // for the handles that are not ones ([`sync`]).
            if let Some(f) = sync::import(name).filter(|_| real_sync) {
                if let Some(original) = e.registered_fn(addr) {
                    locked.insert(addr, original);
                }
                e.register_here(addr, f);
                continue;
            }
        }
        if let Some(f) = real_fls(addr) {
            e.register_here(addr, f);
            continue;
        }
        if world.locked_addr(addr) {
            if let Some(f) = e.registered_fn(addr) {
                locked.insert(addr, f);
                e.register_here(addr, locked_call);
            }
        }
    }
    let tls = crate::units::platform::tls_values_of(e, MAIN_THREAD_ID)
        .into_iter()
        .map(|v| (v, 0))
        .collect();
    e.real = Some(Box::new(Ctx {
        id: MAIN_THREAD_ID,
        index: 0,
        last_error: e.kernel.last_error,
        tls,
        fls: Vec::new(),
        record: world.new_record(MAIN_THREAD_ID),
        suspend: std::sync::Arc::new(AtomicBool::new(false)),
        locked,
        late_seen: 0,
        sync_cache: AddrMap::default(),
        sync_seen: u64::MAX,
        world,
    }));
    e.mem.set_view_thread(MAIN_THREAD_ID);
    if world.dump.is_some() {
        e.set_call_hook(Some(record_call));
    }
    let template = {
        let ctx = e.real.as_ref().map(|r| r.for_thread(0, 0));
        e.thread_context(ctx.expect("the main thread's context"))
    };
    *guard(&world.template) = Some(SendEngine(Box::new(template)));
    // The host keeps the kernel table to itself between frames; from here until the first frame
    // too (threads made at start-up wait for it at their first platform call).
    world.kernel.lock(world);
    world.held_from_start.store(true, Ordering::SeqCst);
    if let Some(secs) = hang_dump_secs() {
        watch_for_hangs(world, secs);
    }
    for i in 1..e.kernel.threads.list.len() {
        if e.kernel.threads.list[i].suspend_count == 0 {
            start_thread(e, i);
        }
    }
    Ok(())
}

/// The diagnostic that keeps real threads off (R6), if one is on.
pub(crate) fn diagnostic_on(e: &Engine) -> Option<&'static str> {
    if crate::profile::on() {
        return Some("the profile (NV_PROFILE)");
    }
    if e.call_trace().is_some() {
        return Some("an nv-trace record (NV_TRACE_OUT)");
    }
    if e.trace().is_some() {
        return Some("the return trace (NV_MOVE_TRACE)");
    }
    if e.call_log.is_some()
        || e.call_budget().is_some()
        || e.call_counts().is_some()
        || e.call_hook().is_some()
        || e.free_hook.is_some()
    {
        return Some("a per-call diagnostic");
    }
    if crate::census::settings().is_some() {
        return Some("the heap census (NV_CENSUS)");
    }
    if e.mem.diagnostics_on() {
        return Some("a memory diagnostic (NV_TOUCH, NV_WATCH, NV_RACE_CENSUS)");
    }
    if e.kernel.threads.order.is_some() {
        return Some("the thread order (NV_MOVE_THREADS)");
    }
    if crate::queue_check::enabled() {
        return Some("the queue check (NV_QUEUE_CHECK)");
    }
    if e.typed_any_dual() {
        return Some("a typed family's dual run (NV_TYPED=<family>:dual)");
    }
    None
}

/// Starts game thread `i` of the thread host's list on its own OS thread (under the kernel lock:
/// `CreateThread`, `ResumeThread`).
pub(crate) fn start_thread(e: &mut Engine, i: usize) {
    let world = e
        .real
        .as_ref()
        .expect("a real thread starts from a real thread's engine")
        .world;
    let t = &mut e.kernel.threads.list[i];
    t.state = RunState::Running;
    let (id, start, parameter) = (t.id, t.start, t.parameter);
    let engine = SendEngine(Box::new(world.context(id, i)));
    std::thread::Builder::new()
        .name(format!("game thread {id}"))
        .stack_size(THREAD_STACK)
        .spawn(move || {
            qos::thread_started();
            run_thread(engine, world, i, start, parameter)
        })
        .expect("a real game thread");
}

/// `ExitThread`'s unwind (no panic message: [`std::panic::resume_unwind`]).
struct ThreadExit(u32);

/// A real game thread's body: `start(parameter)` on its own engine, then its end in the thread
/// host's list.
fn run_thread(engine: SendEngine, world: &'static World, i: usize, start: u32, parameter: u32) {
    let mut e = engine.0;
    GAME_THREAD.with(|g| g.set(true));
    let id = e.real.as_ref().map_or(0, |r| r.id);
    GAME_ID.with(|g| g.set(id));
    crate::thread_cpu::register(world.run, id, start);
    // What was registered since the template was made, replacements included (a call finds only
    // a missing function by itself).
    sync_registered(&mut e);
    world.enter_guest();
    let tls = e.new_tls_block();
    e.swap_tls(tls);
    crate::x87::set_control_word(crate::units::crt::x87_control_word(&mut e));
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        e.call(start, &[parameter]).eax
    }));
    let state = match out {
        Ok(code) => RunState::Finished { code },
        Err(payload) => match payload.downcast::<ThreadExit>() {
            Ok(exit) => RunState::Finished { code: exit.0 },
            Err(payload) => {
                let text = payload
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_default();
                let first = text.lines().next().unwrap_or("").to_string();
                let path: Vec<String> = e
                    .call_stack
                    .iter()
                    .rev()
                    .take(6)
                    .map(|a| format!("{a:08x}"))
                    .collect();
                RunState::Stopped(if path.is_empty() {
                    first
                } else {
                    format!("{first} (in {})", path.join(" < "))
                })
            }
        },
    };
    if let RunState::Stopped(why) = &state {
        dump_threads(world, &format!("game thread {id} stopped: {why}"));
    }
    world.leave_guest();
    world.kernel.lock(world);
    if let RunState::Stopped(why) = &state {
        let line = format!("{why} (in game thread {id}, start {start:08x})");
        eprintln!("real threads: {line}");
        guard(&world.stopped).get_or_insert(line);
        world.any_stop.store(true, Ordering::SeqCst);
        // Wake the main thread if it waits for a section this thread held, or on an object.
        world.wake_all_waiters();
    }
    let t = &mut e.kernel.threads.list[i];
    t.state = state;
    let handle = t.handle;
    crate::thread_host::signal(&mut e);
    // Its handle is signalled now: its waiters go on.
    object_signalled(&e, handle);
    world.kernel.unlock();
}

/// The function a call at `addr` reaches on this engine: what is registered there, or, for a function
/// real threads wrapped in a lock, the function behind the wrapper: the kernel lock's ([`locked_call`],
/// what the threads' start wraps) or the device lock's ([`device_call`], what a device function
/// registered after the start gets, as the game's device's are). `None` when nothing plain is
/// registered there. (The layer's test of its own create slots, REVIEW-1303 low 3.)
pub fn registered_behind_lock(e: &Engine, addr: u32) -> Option<AbiFn> {
    let f = e.registered_fn(addr)?;
    if crate::abi::same_fn(f, locked_call) || crate::abi::same_fn(f, device_call) {
        return e.real.as_ref()?.locked.device(addr);
    }
    Some(f)
}

/// A platform function under the kernel lock: the one registered at the called address
/// ([`Ctx::locked`]), with the thread's last-error code in the kernel table while it runs.
fn locked_call(e: &mut Engine, args: &[u32]) -> Ret {
    let addr = *e
        .call_stack
        .last()
        .expect("a platform call is on the call stack");
    let world = e
        .real
        .as_ref()
        .expect("a locked platform call on a real thread's engine")
        .world;
    world.kernel.lock(world);
    let _held = Held(world);
    if world.kernel.depth.load(Ordering::Relaxed) == 1 {
        world.kernel.holder_call.store(addr, Ordering::Relaxed);
    }
    // The platform function this game thread is in, for a section waiter's naming (`thread_cpu::call_of`).
    let _in_call = InCall(crate::thread_cpu::enter_call(addr));
    park_if_suspended(e);
    if world.late_count.load(Ordering::Acquire) != e.real.as_ref().map_or(0, |r| r.late_seen) {
        sync_registered(e);
    }
    let (f, mine) = {
        let r = e.real.as_ref().expect("checked above");
        let f = r
            .locked
            .get(addr)
            .unwrap_or_else(|| panic!("{addr:08x}: no locked platform function"));
        (f, r.last_error)
    };
    e.kernel.last_error = mine;
    let ret = f(e, args);
    let now = e.kernel.last_error;
    if let Some(r) = &mut e.real {
        r.last_error = now;
    }
    ret
}

/// [`locked_call`]'s note of the platform function this thread is in, put back however the call ends.
struct InCall(u32);

impl Drop for InCall {
    fn drop(&mut self) {
        crate::thread_cpu::leave_call(self.0);
    }
}

/// The kernel lock's hold of [`locked_call`], given back however the call ends.
struct Held(&'static World);

impl Drop for Held {
    fn drop(&mut self) {
        self.0.kernel.unlock();
    }
}

/// Whether the platform function at `addr` runs under the device lock ([`device_call`]): one of
/// the layer's `device_calls`.
fn device_addr(addr: u32) -> bool {
    device_slot(addr).is_some()
}

/// A platform function of the Direct3D 9 device or one of its objects: under the device lock,
/// not the kernel lock. Their state (the device model and its forwarding, engine-platform's
/// `d3d9::DeviceState` behind `Engine::device`, apart from the kernel) is reached only under it:
/// by these functions, and by the kernel-locked ones that reach it through [`device_guard`]. They
/// touch no kernel object and no last-error code, and never make a reference to the kernel. A
/// suspended thread (`SuspendThread`, the game's task threads at quit) parks here before it takes
/// the device lock, as it does at a kernel-locked call; not while it holds the device lock (a
/// device function calling another), where parking would take the kernel lock inside it.
fn device_call(e: &mut Engine, args: &[u32]) -> Ret {
    let addr = *e
        .call_stack
        .last()
        .expect("a platform call is on the call stack");
    let world = e
        .real
        .as_ref()
        .expect("a device platform call on a real thread's engine")
        .world;
    let _held = device_call_lock(e, world);
    if world.late_count.load(Ordering::Acquire) != e.real.as_ref().map_or(0, |r| r.late_seen) {
        sync_registered(e);
    }
    let f = e
        .real
        .as_ref()
        .expect("checked above")
        .locked
        .device(addr)
        .unwrap_or_else(|| panic!("{addr:08x}: no device platform function"));
    f(e, args)
}

/// A hold of the device lock, given back when dropped ([`device_guard`], [`device_call`]); not
/// `Send`: the lock is the taking thread's, and only it can give it back.
pub struct DeviceGuard(&'static World, std::marker::PhantomData<*const ()>);

impl Drop for DeviceGuard {
    fn drop(&mut self) {
        self.0.device.unlock();
    }
}

/// The device lock for a platform function outside the device's own that reaches the device's
/// state (the windows the device presents in, D3DX's texture calls asking for the real device,
/// NvAPI's check of an `IDirect3D9`), held until the guard drops; `None` without real threads,
/// where one game thread runs at a time. Re-entrant: a device function that calls back into such
/// code takes it again. Take it inside the kernel lock, never the kernel lock inside it.
pub fn device_guard(e: &Engine) -> Option<DeviceGuard> {
    let world = e.real.as_ref()?.world;
    world.device.lock(world);
    Some(DeviceGuard(world, std::marker::PhantomData))
}

/// The device lock for a call that stands in for one of the device's own functions (the native
/// resources' creations, counts, locks, unlocks and descriptions, `native_draw`'s `Resources`),
/// held until the guard drops, taken as [`device_call`] takes it for the function it replaces
/// (REVIEW-1319 low 3): inside a world-draw half the half's hold is taken, or given up when another
/// thread waits for the lock ([`direct_hold`]), and a suspended thread parks before it takes the
/// lock (not while it holds it). So a waiting thread (an IO or loading thread's device call) gets
/// the lock between main's calls as it did at the old slots. `None` without real threads.
pub fn device_call_guard(e: &Engine) -> Option<DeviceGuard> {
    let world = e.real.as_ref()?.world;
    Some(device_call_lock(e, world))
}

/// Runs `f`, pure work inside a kernel-locked platform function that reaches no platform state
/// and no game memory (D3DX's texture translation, on its own copy of the file), with the kernel
/// lock given back meanwhile, so other threads' platform calls go on; then takes it again with
/// the same holds (also if `f` panics, for the platform function's own release). The thread stays
/// counted as running game code, so a barrier waits for it. Not while this thread holds the device
/// lock, which must never wait for the kernel lock: then `f` runs with both held. With stepped
/// threads it just runs `f`.
pub fn without_kernel_lock<R>(e: &Engine, f: impl FnOnce() -> R) -> R {
    released_kernel(e.real.as_ref().map(|r| r.world), f)
}

/// [`without_kernel_lock`] only when this thread holds the kernel lock once (a platform function the game called
/// directly): inside a nested hold (a platform function that runs game code that calls this one) the outer
/// function may be part way through changing platform state, so `f` then runs with the lock held, as before. The
/// kernel table's last-error code is kept across the window ([`keeping_table_last_error`]), so another thread's
/// platform call meanwhile does not leave its code for this thread's caller.
pub fn without_kernel_lock_if_outermost<R>(e: &mut Engine, f: impl FnOnce() -> R) -> R {
    keeping_table_last_error(e, |e| match e.real.as_ref().map(|r| r.world) {
        Some(world)
            if world.kernel.held_here() && world.kernel.depth.load(Ordering::Relaxed) > 1 =>
        {
            f()
        }
        world => released_kernel(world, f),
    })
}

/// Tests: the hold of the kernel lock [`start`] takes for the start-up given back, as the host's first frame does,
/// so this engine's platform calls are outermost ones (depth 1), as main's are in its frames.
#[cfg(any(test, feature = "test-support"))]
pub fn end_start_hold_for_tests(e: &Engine) {
    if e.real.is_some() {
        ctx(e).frame_begins(false);
    }
}

/// Tests: a probe of whether any thread holds the kernel lock of `e`'s run, to ask from another OS thread while `e`'s
/// thread waits inside a platform call (always free without real threads).
#[cfg(any(test, feature = "test-support"))]
pub fn kernel_lock_free_probe(e: &Engine) -> impl Fn() -> bool + Send + 'static {
    let world = e.real.as_ref().map(|r| r.world);
    move || match world {
        Some(w) => w.kernel.owner.load(Ordering::SeqCst) == 0,
        None => true,
    }
}

/// Tests: another OS thread that takes the device lock of `e`'s run once (waiting while another thread holds it) and
/// gives it back; the channel answers once it has it. `None` without real threads.
#[cfg(any(test, feature = "test-support"))]
pub fn device_taker_for_tests(
    e: &Engine,
) -> Option<(std::sync::mpsc::Receiver<()>, std::thread::JoinHandle<()>)> {
    let world = e.real.as_ref()?.world;
    let (tx, rx) = std::sync::mpsc::channel();
    let h = std::thread::spawn(move || {
        world.device.lock(world);
        let _ = tx.send(());
        world.device.unlock();
    });
    Some((rx, h))
}

/// Tests: another OS thread that holds the device lock of `e`'s run until a thread waits for it (at most five
/// seconds), then gives it back; the channel answers once it holds it, the join whether a thread waited meanwhile.
/// `None` without real threads.
#[cfg(any(test, feature = "test-support"))]
pub fn device_holder_for_tests(
    e: &Engine,
) -> Option<(std::sync::mpsc::Receiver<()>, std::thread::JoinHandle<bool>)> {
    let world = e.real.as_ref()?.world;
    let (tx, rx) = std::sync::mpsc::channel();
    let h = std::thread::spawn(move || {
        world.device.lock(world);
        let _ = tx.send(());
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        let mut waited = false;
        while !waited && std::time::Instant::now() < deadline {
            waited = world.device.waiters.load(Ordering::SeqCst) > 0;
            std::thread::yield_now();
        }
        world.device.unlock();
        waited
    });
    Some((rx, h))
}

/// Tests: until a thread waits for the device lock of `e`'s run (false after five seconds, or without real threads).
#[cfg(any(test, feature = "test-support"))]
pub fn device_waited_for_tests(e: &Engine) -> bool {
    let Some(world) = e.real.as_ref().map(|r| r.world) else {
        return false;
    };
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while world.device.waiters.load(Ordering::SeqCst) == 0 {
        if std::time::Instant::now() > deadline {
            return false;
        }
        std::thread::yield_now();
    }
    true
}

/// Tests: how many functions `e`'s run has registered after its start ([`registered`]); 0 without real threads.
#[cfg(any(test, feature = "test-support"))]
pub fn late_registrations_for_tests(e: &Engine) -> usize {
    e.real
        .as_ref()
        .map_or(0, |r| r.world.late_count.load(Ordering::Acquire))
}

/// Tests: `f` registered at `addr` by another game thread's engine, as [`registered`] hands it over (the run's list
/// and count of late registrations), with nothing done on `e`'s thread: `e` takes it at its next look
/// ([`sync_registered`]). Nothing without real threads.
#[cfg(any(test, feature = "test-support"))]
pub fn register_on_another_thread_for_tests(e: &Engine, addr: u32, f: AbiFn) {
    let Some(world) = e.real.as_ref().map(|r| r.world) else {
        return;
    };
    std::thread::spawn(move || {
        let mut late = guard(&world.late);
        late.push((addr, f));
        world.late_count.store(late.len(), Ordering::Release);
    })
    .join()
    .expect("the other thread's registration");
}

/// [`without_kernel_lock_mut`] only when this thread holds the kernel lock once (a platform function the game called
/// directly): inside a nested hold (a platform function that runs game code that calls this one) the outer function
/// may be part way through changing platform state, so `f` then runs with the lock held, as before. For game code a
/// platform function calls back (its own callbacks, as a stream reader's), which runs without the lock anyway when
/// the game calls it itself.
pub fn without_kernel_lock_mut_if_outermost<R>(
    e: &mut Engine,
    f: impl FnOnce(&mut Engine) -> R,
) -> R {
    match e.real.as_ref().map(|r| r.world) {
        Some(world)
            if world.kernel.held_here() && world.kernel.depth.load(Ordering::Relaxed) > 1 =>
        {
            f(e)
        }
        _ => without_kernel_lock_mut(e, f),
    }
}

/// [`without_kernel_lock`] for work that needs the engine itself (game code a platform function calls back, a test
/// that calls a seam's writes from a thread that does not hold the lock), keeping this thread's last-error code across
/// the window ([`keeping_last_error`]).
pub fn without_kernel_lock_mut<R>(e: &mut Engine, f: impl FnOnce(&mut Engine) -> R) -> R {
    keeping_last_error(e, |e| {
        let world = e.real.as_ref().map(|r| r.world);
        released_kernel(world, || f(e))
    })
}

/// Runs `f`, game code a platform function runs with the kernel lock given back, keeping this thread's last-error
/// code. Inside a platform function (this thread holds the lock) the kernel table's last-error code is the working
/// copy of its own (`locked_call` puts it there and keeps it after): it is kept in this thread's context across `f`,
/// where the game code's own platform calls and `GetLastError` find it and change it, and put back in the table after,
/// so a code another thread's platform call left in the table meanwhile is never the one this thread's caller reads.
/// Nothing when this thread does not hold the lock.
fn keeping_last_error<R>(e: &mut Engine, f: impl FnOnce(&mut Engine) -> R) -> R {
    let holds = e.real.as_ref().is_some_and(|r| r.world.kernel.held_here());
    if holds {
        let own = e.kernel.last_error;
        if let Some(r) = &mut e.real {
            r.last_error = own;
        }
    }
    let answer = f(e);
    if holds {
        if let Some(r) = &e.real {
            e.kernel.last_error = r.last_error;
        }
    }
    answer
}

/// Runs `f`, in which this thread gives every hold of the kernel lock back and takes it again with no game code of
/// its own running meanwhile (a wait, a sleep, a park, pure work: D3DX's texture translation), keeping the kernel
/// table's last-error code as this thread had it: read before (only while this thread holds the lock, when the table
/// is its own to read) and written back after, so another thread's platform call made meanwhile does not leave its
/// code for this thread's caller. This thread's context is left alone: game code that holds the lock outside a
/// platform function keeps its code there (`SetLastError`, `GetLastError`), not in the table.
pub fn keeping_table_last_error<R>(e: &mut Engine, f: impl FnOnce(&mut Engine) -> R) -> R {
    let holds = e.real.as_ref().is_some_and(|r| r.world.kernel.held_here());
    let own = holds.then(|| e.kernel.last_error);
    let answer = f(e);
    if let Some(code) = own {
        e.kernel.last_error = code;
    }
    answer
}

/// [`park_here`] keeping the table's last-error code ([`keeping_table_last_error`]): a suspended thread parks with the
/// kernel lock given back. Only a thread the game suspended (at quit) parks; others pass straight through.
fn park_here_keeping(e: &mut Engine) {
    if e.real
        .as_ref()
        .is_some_and(|r| r.suspend.load(Ordering::Relaxed))
    {
        keeping_table_last_error(e, |e| park_here(e));
    }
}

/// [`without_kernel_lock`]'s work on the run's lock world (`None`: stepped threads).
fn released_kernel<R>(world: Option<&'static World>, f: impl FnOnce() -> R) -> R {
    let Some(world) = world else {
        return f();
    };
    // The world draw's hold of the device lock (`NV_DRAW_DIRECT`) given back first, so the kernel lock
    // is released as without it; the next device call takes the hold again.
    release_direct(world);
    if world.device.held_here() || !world.kernel.held_here() {
        return f();
    }
    /// Takes the kernel lock back with the holds given up, however `f` ends.
    struct Retake(&'static World, Holds);
    impl Drop for Retake {
        fn drop(&mut self) {
            self.0.kernel.take_again(self.0, self.1);
        }
    }
    let _retake = Retake(world, world.kernel.release_all());
    f()
}

/// A hold of the kernel lock taken outside a platform call ([`kernel_guard`]), given back when
/// dropped; not `Send`: the lock is the taking thread's.
pub struct KernelGuard(&'static World, std::marker::PhantomData<*const ()>);

impl Drop for KernelGuard {
    fn drop(&mut self) {
        self.0.kernel.unlock();
    }
}

/// The kernel lock for code outside the platform's imports that reaches the platform layer's
/// state or the kernel's objects from a place where game code runs without the lock
/// (`crate::units::platform::wait_without_taking`). Held until the guard drops;
/// `None` without real threads, where one game thread runs at a time. Re-entrant. Never hold it
/// across a call into game code, and never take it inside the device lock.
#[track_caller]
pub fn kernel_guard(e: &Engine) -> Option<KernelGuard> {
    let world = e.real.as_ref()?.world;
    world.kernel.lock(world);
    if world.kernel.depth.load(Ordering::Relaxed) == 1 {
        let at: &'static std::panic::Location<'static> = std::panic::Location::caller();
        world.kernel.holder_site.store(
            at as *const std::panic::Location<'static> as usize,
            Ordering::Relaxed,
        );
    }
    Some(KernelGuard(world, std::marker::PhantomData))
}

/// Whether this thread may reach the platform layer's state: it holds the kernel lock, or there
/// are no real threads. For tests and debug assertions.
pub fn kernel_lock_held(e: &Engine) -> bool {
    e.real.as_ref().map_or(true, |r| r.world.kernel.held_here())
}

/// Whether this thread may reach the device's state: it holds the device lock, or there are no
/// real threads (one game thread runs at a time). For debug assertions in the platform layer.
pub fn device_lock_held(e: &Engine) -> bool {
    e.real.as_ref().map_or(true, |r| r.world.device.held_here())
}

/// `f` registered at `addr` on `e`, as real threads keep it: behind the kernel lock when it is a
/// platform function there.
fn install(e: &mut Engine, addr: u32, f: AbiFn) {
    if let (Some(real), true) = (real_fls(addr), e.real.is_some()) {
        e.register_here(addr, real);
        return;
    }
    let Some(r) = &mut e.real else { return };
    if r.world.locked_addr(addr) {
        r.locked.insert(addr, f);
        let wrapper = if device_addr(addr) {
            device_call
        } else {
            locked_call
        };
        e.register_here(addr, wrapper);
    } else {
        e.register_here(addr, f);
    }
}

/// `Engine::register` on a real thread's engine: kept there (under the kernel lock when it is a
/// platform function) and handed to every other engine ([`sync_registered`]).
pub(crate) fn registered(e: &mut Engine, addr: u32, f: AbiFn) {
    sync_registered(e);
    install(e, addr, f);
    let Some(r) = &mut e.real else { return };
    let mut late = guard(&r.world.late);
    late.push((addr, f));
    r.late_seen = late.len();
    r.world.late_count.store(late.len(), Ordering::Release);
    drop(late);
    native_look_again();
}

/// Takes the functions other engines registered since this one last looked; answers whether
/// there were any.
pub(crate) fn sync_registered(e: &mut Engine) -> bool {
    let Some(r) = &mut e.real else { return false };
    let new: Vec<(u32, AbiFn)> = {
        let late = guard(&r.world.late);
        let new = late[r.late_seen.min(late.len())..].to_vec();
        r.late_seen = late.len();
        new
    };
    let any = !new.is_empty();
    for (addr, f) in new {
        install(e, addr, f);
    }
    // Only a registration changes what the device entry's look found (the slots' functions).
    if any {
        native_look_again();
    }
    any
}

/// The real versions of the synchronisation imports the typed code calls most
/// ([`crate::sync_direct`]): each as registered at its slot (the words form, [`sync_import`]) and as
/// itself. One value each, so a direct call can tell that the slot still holds this registration.
#[allow(clippy::type_complexity)]
pub(crate) struct SyncFns {
    pub(crate) interlocked_increment: (AbiFn, fn(&mut Engine, Ptr) -> i32),
    pub(crate) interlocked_decrement: (AbiFn, fn(&mut Engine, Ptr) -> i32),
    pub(crate) interlocked_compare_exchange: (AbiFn, fn(&mut Engine, Ptr, i32, i32) -> i32),
    pub(crate) tls_get_value: (AbiFn, fn(&mut Engine, u32) -> u32),
    pub(crate) tls_set_value: (AbiFn, fn(&mut Engine, u32, u32) -> i32),
    pub(crate) get_current_thread_id: (AbiFn, fn(&mut Engine) -> u32),
    pub(crate) enter_critical_section: (AbiFn, fn(&mut Engine, Ptr)),
    pub(crate) leave_critical_section: (AbiFn, fn(&mut Engine, Ptr)),
}

/// [`SyncFns`]: what [`sync_import`] registers for those eight imports.
pub(crate) static SYNC: SyncFns = SyncFns {
    interlocked_increment: (
        crate::entry!(0, interlocked_increment(Ptr) -> i32).1,
        interlocked_increment,
    ),
    interlocked_decrement: (
        crate::entry!(0, interlocked_decrement(Ptr) -> i32).1,
        interlocked_decrement,
    ),
    interlocked_compare_exchange: (
        crate::entry!(0, interlocked_compare_exchange(Ptr, i32, i32) -> i32).1,
        interlocked_compare_exchange,
    ),
    tls_get_value: (crate::entry!(0, tls_get_value(u32) -> u32).1, tls_get_value),
    tls_set_value: (
        crate::entry!(0, tls_set_value(u32, u32) -> i32).1,
        tls_set_value,
    ),
    get_current_thread_id: (
        crate::entry!(0, get_current_thread_id() -> u32).1,
        get_current_thread_id,
    ),
    enter_critical_section: (
        crate::entry!(0, enter_critical_section(Ptr)).1,
        enter_critical_section,
    ),
    leave_critical_section: (
        crate::entry!(0, leave_critical_section(Ptr)).1,
        leave_critical_section,
    ),
};

/// The real version of a synchronisation import, by name.
fn sync_import(name: &str) -> Option<AbiFn> {
    Some(match name {
        "InterlockedIncrement" => SYNC.interlocked_increment.0,
        "InterlockedDecrement" => SYNC.interlocked_decrement.0,
        "InterlockedExchange" => crate::entry!(0, interlocked_exchange(Ptr, i32) -> i32).1,
        "InterlockedExchangeAdd" => crate::entry!(0, interlocked_exchange_add(Ptr, i32) -> i32).1,
        "InterlockedCompareExchange" => SYNC.interlocked_compare_exchange.0,
        "TlsGetValue" => SYNC.tls_get_value.0,
        "TlsSetValue" => SYNC.tls_set_value.0,
        "GetCurrentThreadId" => SYNC.get_current_thread_id.0,
        "GetLastError" => crate::entry!(0, get_last_error() -> u32).1,
        "SetLastError" => crate::entry!(0, set_last_error(u32)).1,
        "EnterCriticalSection" => SYNC.enter_critical_section.0,
        "LeaveCriticalSection" => SYNC.leave_critical_section.0,
        "TryEnterCriticalSection" => crate::entry!(0, try_enter_critical_section(Ptr) -> i32).1,
        "InitializeCriticalSection" => crate::entry!(0, initialize_critical_section(Ptr)).1,
        "DeleteCriticalSection" => crate::entry!(0, delete_critical_section(Ptr)).1,
        "InitializeCriticalSectionAndSpinCount" => {
            crate::entry!(0, initialize_critical_section_and_spin_count(Ptr, u32) -> i32).1
        }
        "Sleep" => crate::entry!(0, sleep(u32)).1,
        _ => return None,
    })
}

fn ctx(e: &Engine) -> &Ctx {
    e.real
        .as_deref()
        .expect("a real synchronisation import on a real thread's engine")
}

fn ctx_mut(e: &mut Engine) -> &mut Ctx {
    e.real
        .as_deref_mut()
        .expect("a real synchronisation import on a real thread's engine")
}

/// An interlocked operation on the word at `a`: `op` on the atomic word when it is 4-aligned and
/// mapped, else `plain` on the word under the lock for words that are not (the access faults as
/// any does when unmapped). A safe point. Answers the word's old value.
fn interlocked(
    e: &Engine,
    a: u32,
    op: impl FnOnce(&AtomicU32) -> u32,
    plain: impl FnOnce(u32) -> Option<u32>,
) -> u32 {
    let w = ctx(e).world;
    w.safe_point();
    park_here(e);
    if let Some(word) = e.mem.atomic_u32(a) {
        return op(word);
    }
    let _g = guard(&w.unaligned);
    let old = e.mem.u32(a);
    if let Some(new) = plain(old) {
        e.mem.set_u32(a, new);
    }
    old
}

// Real threads: replaces KERNEL32.DLL InterlockedIncrement (import)
fn interlocked_increment(e: &mut Engine, target: Ptr) -> i32 {
    let old = interlocked(
        e,
        target.addr(),
        |w| w.fetch_add(1, Ordering::SeqCst),
        |v| Some(v.wrapping_add(1)),
    );
    old.wrapping_add(1) as i32
}

// Real threads: replaces KERNEL32.DLL InterlockedDecrement (import)
fn interlocked_decrement(e: &mut Engine, target: Ptr) -> i32 {
    let old = interlocked(
        e,
        target.addr(),
        |w| w.fetch_sub(1, Ordering::SeqCst),
        |v| Some(v.wrapping_sub(1)),
    );
    old.wrapping_sub(1) as i32
}

// Real threads: replaces KERNEL32.DLL InterlockedExchange (import)
fn interlocked_exchange(e: &mut Engine, target: Ptr, value: i32) -> i32 {
    let value = value as u32;
    interlocked(
        e,
        target.addr(),
        |w| w.swap(value, Ordering::SeqCst),
        |_| Some(value),
    ) as i32
}

// Real threads: replaces KERNEL32.DLL InterlockedExchangeAdd (import)
fn interlocked_exchange_add(e: &mut Engine, target: Ptr, value: i32) -> i32 {
    let value = value as u32;
    interlocked(
        e,
        target.addr(),
        |w| w.fetch_add(value, Ordering::SeqCst),
        |v| Some(v.wrapping_add(value)),
    ) as i32
}

// Real threads: replaces KERNEL32.DLL InterlockedCompareExchange (import)
fn interlocked_compare_exchange(e: &mut Engine, target: Ptr, exchange: i32, comparand: i32) -> i32 {
    let (exchange, comparand) = (exchange as u32, comparand as u32);
    interlocked(
        e,
        target.addr(),
        |w| match w.compare_exchange(comparand, exchange, Ordering::SeqCst, Ordering::SeqCst) {
            Ok(old) | Err(old) => old,
        },
        |v| (v == comparand).then_some(exchange),
    ) as i32
}

/// `TLS_MINIMUM_AVAILABLE` plus the expansion slots, as `units/platform.rs` has them.
const TLS_INDEXES: usize = 1088;

// Real threads: replaces KERNEL32.DLL TlsGetValue (import)
fn tls_get_value(e: &mut Engine, index: u32) -> u32 {
    let r = ctx(e);
    match r.tls.get(index as usize) {
        Some(&(value, generation)) if value != 0 => {
            if r.world.tls_gen[index as usize].load(Ordering::Acquire) == generation {
                value
            } else {
                stale_tls(e, index, value);
                0
            }
        }
        _ => 0,
    }
}

// Real threads: replaces KERNEL32.DLL TlsSetValue (import)
fn tls_set_value(e: &mut Engine, index: u32, value: u32) -> i32 {
    if index as usize >= TLS_INDEXES {
        return 0;
    }
    let r = ctx_mut(e);
    let generation = r.world.tls_gen[index as usize].load(Ordering::Acquire);
    if r.tls.len() <= index as usize {
        r.tls.resize(index as usize + 1, (0, 0));
    }
    r.tls[index as usize] = (value, generation);
    1
}

/// Fiber-local storage indexes (`units/platform/loader.rs`).
const FLS_INDEXES: usize = crate::units::platform::loader::FLS_INDEX_COUNT;

/// The real version of `FlsGetValue` or `FlsSetValue` at `addr` (the code addresses
/// `GetProcAddress` gives them), if it is one of them: answered from the calling thread's own
/// values, off the kernel lock, as TLS is. (The C runtime reads its per-thread data through
/// `FlsGetValue` on every thread; under the kernel lock that was a large part of the game threads'
/// waits for it.)
fn real_fls(addr: u32) -> Option<AbiFn> {
    use crate::units::platform::loader::{FLS_GET_VALUE, FLS_SET_VALUE};
    match addr {
        FLS_GET_VALUE => Some(crate::entry!(0, fls_get_value(u32) -> u32).1),
        FLS_SET_VALUE => Some(crate::entry!(0, fls_set_value(u32, u32) -> i32).1),
        _ => None,
    }
}

/// `FlsAlloc` (`in_use`) or `FlsFree` of `index` (the platform's, under the kernel lock): with
/// real threads the index's value on every thread reads 0 from now on, and `FlsSetValue` takes
/// it only while allocated (as Windows, and the stepped host's table).
pub(crate) fn fls_index_changed(e: &Engine, index: u32, in_use: bool) {
    if let Some(r) = &e.real {
        let w = r.world;
        if let (Some(g), Some(u)) = (
            w.fls_gen.get(index as usize),
            w.fls_in_use.get(index as usize),
        ) {
            g.fetch_add(1, Ordering::AcqRel);
            u.store(in_use, Ordering::Release);
        }
    }
}

// Real threads: replaces KERNEL32.DLL FlsGetValue (found by name)
fn fls_get_value(e: &mut Engine, index: u32) -> u32 {
    let r = ctx(e);
    match (
        r.fls.get(index as usize),
        r.world.fls_gen.get(index as usize),
    ) {
        (Some(&(value, generation)), Some(g)) if g.load(Ordering::Acquire) == generation => value,
        _ => 0,
    }
}

// Real threads: replaces KERNEL32.DLL FlsSetValue (found by name)
fn fls_set_value(e: &mut Engine, index: u32, value: u32) -> i32 {
    let r = ctx_mut(e);
    let Some(generation) = r
        .world
        .fls_in_use
        .get(index as usize)
        .filter(|u| u.load(Ordering::Acquire))
        .map(|_| r.world.fls_gen[index as usize].load(Ordering::Acquire))
    else {
        return 0;
    };
    if r.fls.len() <= index as usize {
        r.fls.resize(index as usize + 1, (0, 0));
    }
    r.fls[index as usize] = (value, generation);
    1
}

// Real threads: replaces KERNEL32.DLL GetCurrentThreadId (import)

fn get_current_thread_id(e: &mut Engine) -> u32 {
    ctx(e).id
}

// Real threads: replaces KERNEL32.DLL GetLastError (import)
fn get_last_error(e: &mut Engine) -> u32 {
    ctx(e).last_error
}

// Real threads: replaces KERNEL32.DLL SetLastError (import)
fn set_last_error(e: &mut Engine, code: u32) {
    ctx_mut(e).last_error = code;
}

mod sections;
use sections::{
    delete_critical_section, enter_critical_section, initialize_critical_section,
    initialize_critical_section_and_spin_count, leave_critical_section, try_enter_critical_section,
};

// Real threads: replaces KERNEL32.DLL Sleep (import)
/// Sleeps for real (`Sleep(0)` gives the rest of the time slice up); a safe point.
fn sleep(e: &mut Engine, ms: u32) {
    let started = timed_wait().then(std::time::Instant::now);
    keeping_table_last_error(e, |e| real_sleep(ctx(e).world, ms));
    if let Some(t) = started {
        let d = t.elapsed();
        if let Some(stats) = lock_stats() {
            let (kind, arg) = if role() == 0 { (0, ms) } else { (2, ctx(e).id) };
            stats.wait_at(kind, wait_site(e), arg, d);
        }
        hitch_wait(crate::hitch::WaitKind::Sleep, wait_site(e), d);
    }
    park_here_keeping(e);
    main_stop_check(e);
}

/// `SuspendThread` and `ResumeThread` with real threads (`units/platform.rs`, under the kernel
/// lock): whether any game thread that has run is now suspended, and a change, so a parked thread
/// looks at its count again.
pub(crate) fn suspends_changed(e: &mut Engine) {
    let Some(w) = e.real.as_ref().map(|r| r.world) else {
        return;
    };
    for (i, flag) in guard(&w.suspend_flags).iter() {
        let on = e.kernel.threads.list.get(*i).is_some_and(|t| {
            t.suspend_count > 0
                && !matches!(
                    t.state,
                    RunState::NotStarted | RunState::Finished { .. } | RunState::Stopped(_)
                )
        });
        flag.store(on, Ordering::SeqCst);
    }
    crate::thread_host::signal(e);
}

/// Under the kernel lock: while this game thread's suspend count is above 0 (`SuspendThread`),
/// it waits, not running game code, until `ResumeThread` brings it to 0. Windows stops a
/// suspended thread wherever it is; here it stops at its next platform call, wait or sleep (the
/// game suspends its task threads to end them at quit, `00c42f00`, then closes their handles).
fn park_if_suspended(e: &Engine) {
    let Some(r) = &e.real else { return };
    let (w, i, id) = (r.world, r.index, r.id);
    if i == 0 || !r.suspend.load(Ordering::Relaxed) {
        return;
    }
    let mut parked = false;
    while e
        .kernel
        .threads
        .list
        .get(i)
        .is_some_and(|t| t.suspend_count > 0)
    {
        if !parked {
            parked = true;
            note_state(e, || "suspended (SuspendThread)".to_string());
            // The suspend path ran (a line for the first few: the game suspends its task
            // threads at quit).
            if w.parks.fetch_add(1, Ordering::Relaxed) < PARK_REPORTS {
                eprintln!("real threads: game thread {id} suspended (SuspendThread), parked");
            }
            w.parked.fetch_add(1, Ordering::SeqCst);
        }
        w.kernel.wait_change(w, None);
    }
    if parked {
        w.parked.fetch_sub(1, Ordering::SeqCst);
        note_state(e, String::new);
    }
}

/// `SuspendThread` with real threads (`units/platform.rs`): a line for the first few calls, so a
/// run shows the suspend path ran (the game suspends its task threads at quit, `00c42f00`); the
/// thread then parks at its next platform call, wait or sleep ([`park_if_suspended`]).
pub(crate) fn suspend_called(e: &Engine, handle: u32, count: u32) {
    let Some(r) = &e.real else { return };
    if r.world.suspends.fetch_add(1, Ordering::Relaxed) < PARK_REPORTS {
        let id = e
            .kernel
            .threads
            .list
            .iter()
            .find(|t| t.handle == handle)
            .map_or(0, |t| t.id);
        eprintln!(
            "real threads: SuspendThread on game thread {id} (handle {handle:#x}, count {count}) by thread {}",
            r.id
        );
    }
}

/// How many park lines [`park_if_suspended`] prints at most.
const PARK_REPORTS: u32 = 16;

/// Not under the kernel lock (an interlocked operation, a section enter, after a sleep): parks
/// the thread if it was suspended. One load when it is not.
fn park_here(e: &Engine) {
    let Some(r) = &e.real else { return };
    let w = r.world;
    if r.suspend.load(Ordering::Relaxed) {
        w.kernel.lock(w);
        park_if_suspended(e);
        w.kernel.unlock();
    }
}

/// On the main thread: a game thread that stopped ends the run now (main's next frame end would,
/// but a loop waiting for that thread, such as a spin lock it held, never gets there).
fn main_stop_check(e: &Engine) {
    if let Some(r) = &e.real {
        if r.id == MAIN_THREAD_ID && r.world.any_stop.load(Ordering::Relaxed) {
            if let Some(why) = guard(&r.world.stopped).clone() {
                panic!("{why}");
            }
        }
    }
}

fn real_sleep(w: &World, ms: u32) {
    let started = lock_stats().map(|_| std::time::Instant::now());
    real_sleep_here(w, ms);
    if let (Some(stats), Some(t)) = (lock_stats(), started) {
        stats.sleep[role()].add(t.elapsed());
    }
}

fn real_sleep_here(w: &World, ms: u32) {
    w.safe_point();
    let held = w.kernel.release_all();
    let was = w.leave_guest();
    if ms == 0 {
        std::thread::yield_now();
    } else {
        std::thread::sleep(Duration::from_millis(u64::from(ms)));
    }
    if was {
        w.enter_guest();
    }
    w.kernel.take_again(w, held);
}

/// The real threads' host (`thread_host::host_for`): waits block for real.
pub struct Real;

impl ThreadHost for Real {
    /// Under the kernel lock (the wait imports hold it): until the objects are signalled, the
    /// thread parks, and only a change of one of its objects wakes it ([`World::wait_for_objects`],
    /// [`object_signalled`]), as Windows wakes a thread blocked in `WaitForSingleObject`; a timed wait
    /// ends at its deadline. On the main thread a game thread's stop ends the wait (the run stops).
    fn block(
        &self,
        e: &mut Engine,
        handles: &[u32],
        all: bool,
        deadline: Option<u64>,
        signalled: Signalled,
    ) -> bool {
        let w = ctx(e).world;
        let i = e.thread_index();
        let ready = |e: &Engine| {
            if all {
                handles.iter().all(|&h| signalled(e, h))
            } else {
                handles.iter().any(|&h| signalled(e, h))
            }
        };
        let mut waiting = false;
        let mut started = None;
        let mut waiter: Option<std::sync::Arc<Waiter>> = None;
        let ready = loop {
            park_if_suspended(e);
            if ready(e) {
                break true;
            }
            let now = e.clock_now_us();
            if deadline.is_some_and(|d| now >= d) {
                break false;
            }
            if i == 0 {
                if let Some(why) = guard(&w.stopped).clone() {
                    panic!("{why}");
                }
            }
            if !waiting {
                waiting = true;
                started = timed_wait().then(std::time::Instant::now);
                note_state(e, || {
                    let list: Vec<String> = handles.iter().map(|h| format!("{h:x}")).collect();
                    format!(
                        "waiting on {} of handles [{}]",
                        if all { "all" } else { "any" },
                        list.join(", ")
                    )
                });
                if let Some(t) = e.kernel.threads.list.get_mut(i) {
                    t.state = RunState::Waiting {
                        handles: handles.to_vec(),
                        all,
                        deadline,
                    };
                }
            }
            let timeout = deadline.map(|d| Duration::from_micros(d - now));
            if waiter.is_none() {
                let me = std::sync::Arc::new(Waiter {
                    thread: std::thread::current(),
                    handles: handles.to_vec(),
                    woken: AtomicBool::new(false),
                    all,
                });
                guard(&w.waiters).push(std::sync::Arc::clone(&me));
                w.waiters_n.fetch_add(1, Ordering::SeqCst);
                waiter = Some(me);
                // Listed, then looked at again: an event or a semaphore set off the kernel lock
                // ([`sync`]) before the listing, by a thread that found no waiter listed, is seen
                // here (the release changes the state, then looks at the count of listed waiters).
                if ready(e) {
                    break true;
                }
            }
            let me = waiter.as_ref().expect("listed above");
            keeping_table_last_error(e, |_| w.wait_for_objects(me, timeout));
        };
        if let Some(me) = waiter {
            guard(&w.waiters).retain(|o| !std::sync::Arc::ptr_eq(o, &me));
            w.waiters_n.fetch_sub(1, Ordering::SeqCst);
        }
        if let Some(t) = started {
            let d = t.elapsed();
            if let Some(stats) = lock_stats() {
                stats.object[role()].add(d);
                let (kind, arg) = if role() == 0 {
                    (1, handles.first().copied().unwrap_or(0))
                } else {
                    (3, ctx(e).id)
                };
                stats.wait_at(kind, wait_site(e), arg, d);
            }
            hitch_wait(crate::hitch::WaitKind::Object, wait_site(e), d);
        }
        if waiting {
            note_state(e, String::new);
            if let Some(t) = e.kernel.threads.list.get_mut(i) {
                t.state = RunState::Running;
            }
        }
        ready
    }

    fn sleep(&self, e: &mut Engine, ms: u32, _signalled: Signalled) {
        // Under a platform function's hold (`ov_read`'s game thread waiting for its decoder) the sleep gives the lock
        // back: the thread's last-error code is kept across it.
        keeping_table_last_error(e, |e| real_sleep(ctx(e).world, ms));
        park_here_keeping(e);
        main_stop_check(e);
    }

    fn exit(&self, e: &mut Engine, code: u32) {
        assert!(
            !crate::thread_host::on_main(e),
            "ExitThread on the main thread ends the process (not provided)"
        );
        std::panic::resume_unwind(Box::new(ThreadExit(code)));
    }
}

/// `TlsAlloc` or `TlsFree` of `index` (the platform's, under the kernel lock): with real threads
/// the index's value on every thread reads 0 from now on, as Windows clears it on every thread
/// (the stepped host's table forgets them, `units/platform.rs`). The lock-free maps
/// (`0044dfc0`) keep each thread's accessor in an index of their own and free it with the map,
/// so a later map that gets the same index must not find the old map's freed accessor.
pub(crate) fn tls_index_reset(e: &Engine, index: u32) {
    if let Some(r) = &e.real {
        if let Some(generation) = r.world.tls_gen.get(index as usize) {
            generation.fetch_add(1, Ordering::AcqRel);
        }
    }
}

/// How many words of a thread's last calls [`ThreadRecord`] keeps, and of its call stack.
const RECORD_CALLS: usize = 32;
const RECORD_STACK: usize = 64;

/// `NV_REAL_DUMP` (a diagnostic, set to anything): every game thread keeps a record of what it
/// does, printed for all threads when one stops ([`dump_threads`]); with it, a value a thread
/// read from a freed thread-local storage index is reported ([`stale_tls`]). Read once.
fn dump_from_env() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("NV_REAL_DUMP").is_some() || hang_dump_secs().is_some())
}

/// `NV_HANG_DUMP=SECS` (a diagnostic, off unless set; `0` or `off` is off, a value that is no number 10 s): the
/// records of `NV_REAL_DUMP` are kept, and a watchdog thread ([`watch_for_hangs`]) prints [`dump_threads`] when main
/// has begun no frame for SECS seconds, and once more SECS later if still none: a freeze then says where every game
/// thread is, what it waits for and who holds it. Read once. Keeping those records makes the game
/// much slower and can change when a freeze shows; it is deliberately no test variable (a play run
/// keeps the player's settings). Its dumps share the run's limit of three with the stop dumps.
fn hang_dump_secs() -> Option<u64> {
    static SECS: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    *SECS.get_or_init(|| hang_secs(std::env::var("NV_HANG_DUMP").ok().as_deref()))
}

/// [`hang_dump_secs`]'s reading of the switch's value.
fn hang_secs(value: Option<&str>) -> Option<u64> {
    match value?.trim() {
        "" | "0" | "off" => None,
        v => Some(v.parse::<u64>().unwrap_or(10).max(1)),
    }
}

/// Whether `still` seconds without a new frame print a dump ([`watch_for_hangs`]): `secs` and `2 * secs` after the
/// last frame, and only once main has begun a first one (the start-up before it can be long).
fn hang_dump_due(frames: u64, still: u64, secs: u64) -> bool {
    frames > 0 && (still == secs || still == 2 * secs)
}

/// `NV_HANG_DUMP`'s watchdog: a thread of its own that looks at main's frame count once a second and, when it has
/// not moved for `secs` seconds (and `2 * secs`), prints [`dump_threads`]. Nothing else: it changes no state and
/// takes no lock but the dump's own brief ones.
fn watch_for_hangs(world: &'static World, secs: u64) {
    let watch = move || {
        let mut seen = world.frames.load(Ordering::Relaxed);
        let mut still = 0u64;
        loop {
            std::thread::sleep(Duration::from_secs(1));
            let now = world.frames.load(Ordering::Relaxed);
            if now != seen {
                seen = now;
                still = 0;
                continue;
            }
            still += 1;
            if hang_dump_due(now, still, secs) {
                dump_threads(
                    world,
                    &format!("NV_HANG_DUMP: no frame for {still} s; main has begun {now} frames"),
                );
            }
        }
    };
    if let Err(err) = std::thread::Builder::new()
        .name("hang watch".into())
        .spawn(watch)
    {
        eprintln!("NV_HANG_DUMP: the watchdog thread did not start ({err})");
    }
}

/// The records of every game thread ([`World::dump`]).
#[derive(Default)]
struct Dump {
    records: Mutex<Vec<std::sync::Arc<ThreadRecord>>>,
    /// Dumps printed (at most [`DUMPS`]) and stale values reported (at most [`STALE_REPORTS`]).
    dumps: AtomicU32,
    stale: AtomicU32,
}

const DUMPS: u32 = 3;
const STALE_REPORTS: u32 = 40;

/// What one game thread is doing, written by it and read by [`dump_threads`] on any thread: its
/// last calls (the functions it entered, oldest overwritten), its call stack, the kernel lock
/// token of the OS thread it last ran on and what it waits for.
struct ThreadRecord {
    id: u32,
    calls: [AtomicU32; RECORD_CALLS],
    count: AtomicU32,
    stack: [AtomicU32; RECORD_STACK],
    depth: AtomicU32,
    token: AtomicU64,
    state: Mutex<String>,
}

impl ThreadRecord {
    fn new(id: u32) -> Self {
        ThreadRecord {
            id,
            calls: std::array::from_fn(|_| AtomicU32::new(0)),
            count: AtomicU32::new(0),
            stack: std::array::from_fn(|_| AtomicU32::new(0)),
            depth: AtomicU32::new(0),
            token: AtomicU64::new(0),
            state: Mutex::new(String::new()),
        }
    }
}

/// `NV_REAL_DUMP`'s call hook (`Engine::call_hook`): a call entered (its function goes on the
/// record's last calls and call stack) or left.
fn record_call(e: &mut Engine, addr: u32, leaving: bool) {
    let Some(record) = e.real.as_ref().and_then(|r| r.record.as_deref()) else {
        return;
    };
    let depth = e.call_stack.len();
    if leaving {
        record.depth.store(depth as u32, Ordering::Relaxed);
        return;
    }
    let n = record.count.fetch_add(1, Ordering::Relaxed);
    record.calls[n as usize % RECORD_CALLS].store(addr, Ordering::Relaxed);
    if depth < RECORD_STACK {
        record.stack[depth].store(addr, Ordering::Relaxed);
    }
    record.depth.store(depth as u32 + 1, Ordering::Relaxed);
    record.token.store(token(), Ordering::Relaxed);
}

/// `NV_REAL_DUMP`: what the thread of `e` waits for from now on (empty: nothing).
fn note_state(e: &Engine, state: impl FnOnce() -> String) {
    if let Some(record) = e.real.as_ref().and_then(|r| r.record.as_deref()) {
        *guard(&record.state) = state();
    }
}

/// `NV_REAL_DUMP`: a thread read a thread-local storage value set before its index was freed or
/// handed out again (it reads 0, as on Windows): reported with the block the old value pointed
/// at, when the freed-block check knows it (`NV_BLOCK_CHECK=...,freed`).
#[cold]
fn stale_tls(e: &Engine, index: u32, value: u32) {
    let Some(r) = &e.real else { return };
    let Some(dump) = &r.world.dump else { return };
    if dump.stale.fetch_add(1, Ordering::Relaxed) >= STALE_REPORTS {
        return;
    }
    let block = e
        .mem
        .freed_block_info(value)
        .map_or_else(String::new, |b| format!("; {b}"));
    let at: Vec<String> = e
        .call_stack
        .iter()
        .rev()
        .take(6)
        .map(|a| format!("{a:08x}"))
        .collect();
    eprintln!(
        "real threads: thread {} read TLS index {index} after it was freed or handed out again \
         (in {}): its old value {value:08x} reads 0{block}",
        r.id,
        at.join(" < ")
    );
}

/// `NV_REAL_DUMP`: prints every game thread's record (the function it is in, its call stack's
/// top, its last calls, what it waits for), the critical sections each holds and the kernel
/// lock's holder, headed by `why`. At most [`DUMPS`] times a run.
pub(crate) fn dump_threads(w: &World, why: &str) {
    let Some(dump) = &w.dump else { return };
    if dump.dumps.fetch_add(1, Ordering::Relaxed) >= DUMPS {
        return;
    }
    let hex = |v: &[u32]| {
        v.iter()
            .map(|a| format!("{a:08x}"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let owner = w.kernel.owner.load(Ordering::Relaxed);
    let sections: Vec<(u32, Section)> = lock_briefly(&w.sections)
        .map(|table| table.iter().map(|(&a, &s)| (a, s)).collect())
        .unwrap_or_default();
    let records: Vec<std::sync::Arc<ThreadRecord>> = lock_briefly(&dump.records)
        .map(|list| list.clone())
        .unwrap_or_default();
    let mut out = format!("real threads: dump ({why})\n");
    for (name, lock) in [("kernel", &w.kernel), ("device", &w.device)] {
        if lock.owner.load(Ordering::Relaxed) != 0 {
            let thread = lock.holder.load(Ordering::Relaxed);
            let call = call_words(w, lock.holder_call.load(Ordering::Relaxed));
            let site = site_words(lock.holder_site.load(Ordering::Relaxed));
            out.push_str(&format!(
                "  the {name} lock: held by thread {thread} (0: main or the host); call [{call}]; site [{site}]\n"
            ));
        }
    }
    for r in &records {
        let depth = r.depth.load(Ordering::Relaxed) as usize;
        let stack: Vec<u32> = (0..depth.min(RECORD_STACK))
            .rev()
            .take(12)
            .map(|i| r.stack[i].load(Ordering::Relaxed))
            .collect();
        let n = r.count.load(Ordering::Relaxed) as usize;
        let calls: Vec<u32> = (n.saturating_sub(RECORD_CALLS)..n)
            .map(|k| r.calls[k % RECORD_CALLS].load(Ordering::Relaxed))
            .collect();
        let held: Vec<String> = sections
            .iter()
            .filter(|(_, s)| s.owner == r.id && s.count > 0)
            .map(|(a, s)| format!("{a:08x} x{}", s.count))
            .collect();
        let state = lock_briefly(&r.state)
            .map(|s| s.clone())
            .unwrap_or_default();
        let kernel = if owner != 0 && owner == r.token.load(Ordering::Relaxed) {
            ", holds the kernel lock"
        } else {
            ""
        };
        out.push_str(&format!(
            "  thread {}: in {} (depth {depth}){kernel}; {}; critical sections held: [{}]\n    \
             call stack, innermost first: {}\n    last {} calls, oldest first: {}\n",
            r.id,
            stack
                .first()
                .map_or_else(|| "-".to_string(), |a| format!("{a:08x}")),
            if state.is_empty() { "running" } else { &state },
            held.join(", "),
            hex(&stack),
            calls.len(),
            hex(&calls)
        ));
    }
    eprint!("{out}");
}

/// `m` locked, waiting up to 100 ms for it ([`dump_threads`] runs on a stopping thread: a lock
/// held by a thread that is stuck must not stop the dump); `None` when it stays held.
fn lock_briefly<T>(m: &Mutex<T>) -> Option<MutexGuard<'_, T>> {
    for _ in 0..100 {
        match m.try_lock() {
            Ok(g) => return Some(g),
            Err(std::sync::TryLockError::Poisoned(p)) => return Some(p.into_inner()),
            Err(std::sync::TryLockError::WouldBlock) => {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }
    None
}

/// The main thread stopped (`thread_host`'s main coroutine): [`dump_threads`] when the dump is on.
pub(crate) fn main_stopped(e: &Engine, why: &str) {
    if let Some(r) = &e.real {
        dump_threads(r.world, &format!("main stopped: {why}"));
    }
}

mod helpers;
pub use helpers::{
    caller_swap, draw_posted, finish_draw_at_exit, fork_join, fork_join_first, helper_register,
    join_draw, on_draw_helper, post_draw, wait_draw, DrawAtExit,
};

/// The most helpers a pool can have: the slots of [`crate::mem::HELPER_AREA`] but the last, the
/// drawing helper's (`DRAW_SLOT`).
pub const MOST_HELPERS: usize = ((crate::mem::HELPER_AREA.end - crate::mem::HELPER_AREA.start)
    / crate::mem::HELPER_SLOT) as usize
    - 1;

/// A job for [`fork_join`]: called once on each helper with its engine and number (1 to n), and on
/// the caller with number 0.
pub type HelperJob<'a> = &'a (dyn Fn(&mut Engine, usize) + Sync);

thread_local! {
    /// This OS thread is a helper: it never forks itself.
    static HELPER: Cell<bool> = const { Cell::new(false) };
}

/// A job for [`post_draw`]: run once on the drawing helper's engine.
pub type DrawJob = Box<dyn FnOnce(&mut Engine) + Send>;

/// Whether [`post_draw`] would take a job from `e` now: false where it would refuse (on a helper,
/// while a typed family runs dual, while a per-call diagnostic is on, while a job is posted, or
/// when the memory cannot be shared). Posts nothing and changes nothing, so a poster can ask
/// before it makes what the job needs (the drawing thread's cut, `crate::draw_thread`).
pub fn draw_post_ready(e: &Engine) -> bool {
    if HELPER.with(Cell::get)
        || on_draw_helper()
        || e.typed_any_dual()
        || diagnostic_on(e).is_some()
        || draw_posted()
    {
        return false;
    }
    e.real.is_some() || e.mem.is_shared() || e.mem.can_share()
}

#[cfg(test)]
mod tests;

mod device;
pub(crate) use device::native_look_again;
pub use device::{
    as_noted_call_for_tests, device_defer_begin, device_defer_end, device_defer_mark,
    device_deferred_make, device_deferring, device_draw_indexed_primitive, device_draw_primitive,
    device_leaf_unseen, device_leaf_watch, device_record_begin, device_record_end,
    device_record_pause, device_record_unseen, device_replay, device_set_binding,
    device_set_constants, device_set_pixel_constants, device_set_render_state,
    device_set_sampler_state, device_set_stage_state, device_set_stream_source, device_set_texture,
    device_set_transform, device_set_vertex_constants, device_structure, device_vcall,
    direct_begin, direct_calls, direct_end, direct_holds, direct_on_here, force_direct_for_tests,
    in_noted_call, install_device_writer, native_entry_calls, note_device_state, with_deferred,
    Deferral, Deferred, DeferredCall, DeviceCall, DeviceWriter, DirectHalf, DEVICE_CALL_MARK,
};
use device::{device_call_lock, release_direct};
