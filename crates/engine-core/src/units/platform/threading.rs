//! Guest thread operations and the kernel objects they wait on.

use super::{KernelObject, ERROR_INVALID_HANDLE, LAYER};
use crate::prelude::*;

// Platform: replaces KERNEL32.DLL GetCurrentThreadId (import): the running
// game thread's id (`crate::thread_host`; the main thread's is 1).
pub const MAIN_THREAD_ID: u32 = crate::thread_host::MAIN_THREAD_ID;
pub(super) fn get_current_thread_id(e: &mut Engine) -> u32 {
    crate::thread_host::current_id(e)
}

// Platform: replaces KERNEL32.DLL Sleep (import)
/// A switch point (`crate::thread_host`): on the main thread the host waits the time asked for
/// (`Engine::wait_clock_until_us`: really, with the real clock on) and the others get a pass;
/// another thread sleeps until the clock reaches its wake time, without moving it.
pub(super) fn sleep(e: &mut Engine, ms: u32) {
    crate::thread_host::host_for(e).sleep(e, ms, signalled);
}

/// `GetCurrentThread`'s pseudo handle.
pub const CURRENT_THREAD: u32 = 0xffff_fffe;
/// `CreateThread` flag.
const CREATE_SUSPENDED: u32 = 4;

// Platform: replaces KERNEL32.DLL GetCurrentThread (import)
pub(super) fn get_current_thread(_e: &mut Engine) -> u32 {
    CURRENT_THREAD
}

// Platform: replaces KERNEL32.DLL CreateThread (import)
/// `CreateThread(security, stack size, start, parameter, flags, id out)`:
/// the thread is recorded with the thread host (`crate::thread_host`; handle
/// returned, its id stored through the last argument if not null). It runs
/// `start(parameter)` at the next switch point once its suspend count is 0
/// (at once runnable without `CREATE_SUSPENDED`).
pub(super) fn create_thread(
    e: &mut Engine,
    _security: u32,
    _stack_size: u32,
    start: u32,
    parameter: u32,
    flags: u32,
    id_out: Ptr,
) -> u32 {
    let suspended = flags & CREATE_SUSPENDED != 0;
    let handle = e.kernel.insert(KernelObject::Thread {
        start,
        parameter,
        id: 0,
        suspend_count: u32::from(suspended),
        x87_control_word: crate::x87::DEFAULT_CONTROL_WORD,
    });
    let id = crate::thread_host::create(e, handle, start, parameter, suspended);
    if let Some(KernelObject::Thread { id: slot, .. }) = e.kernel.objects.get_mut(&handle) {
        *slot = id;
    }
    if !id_out.is_null() {
        e.mem.set_u32(id_out.addr(), id);
    }
    handle
}

/// Runs `f` as the thread `handle` (made by `CreateThread`) as far as the FPU
/// goes: the thread's x87 control word is loaded for `f` (into the thread
/// block's word and the FPU register, `crt::set_x87_control_word`), and when
/// `f` returns the word `f` left is kept in the thread's kernel object and the
/// running thread's word is loaded again. This is the FPU half of a thread
/// switch: work the game runs on another thread (the AI linear task threads
/// run the Havok step at 53-bit precision while the main thread runs at
/// 24-bit) runs with that thread's precision. The rest of the thread block is
/// the main thread's (one block). Panics when `handle` is not a thread.
pub fn run_as_thread<R>(e: &mut Engine, handle: u32, f: impl FnOnce(&mut Engine) -> R) -> R {
    let theirs = match e.kernel.objects.get(&handle) {
        Some(KernelObject::Thread {
            x87_control_word, ..
        }) => *x87_control_word,
        _ => panic!("run_as_thread: handle {handle:#x} is not a thread"),
    };
    let ours = crate::units::crt::x87_control_word(e);
    crate::units::crt::set_x87_control_word(e, theirs);
    let result = f(e);
    let left = crate::units::crt::x87_control_word(e);
    if let Some(KernelObject::Thread {
        x87_control_word, ..
    }) = e.kernel.objects.get_mut(&handle)
    {
        *x87_control_word = left;
    }
    crate::units::crt::set_x87_control_word(e, ours);
    result
}

/// Changes a thread's suspend count by `delta` (both the handle's record and
/// the thread host's); the previous count, or -1 for a handle that is not a
/// thread. The current thread's pseudo handle reports 0.
fn change_suspend_count(e: &mut Engine, handle: u32, delta: i32) -> u32 {
    if handle == CURRENT_THREAD {
        return 0;
    }
    let previous = match e.kernel.objects.get_mut(&handle) {
        Some(KernelObject::Thread { suspend_count, .. }) => {
            let previous = *suspend_count;
            *suspend_count = previous.saturating_add_signed(delta);
            previous
        }
        _ => return 0xffff_ffff,
    };
    let mut start = None;
    if let Some(t) = crate::thread_host::by_handle(e, handle) {
        t.suspend_count = previous.saturating_add_signed(delta);
        start = (t.suspend_count == 0 && t.state == crate::thread_host::RunState::NotStarted)
            .then_some(t.id);
    }
    // Real threads: a thread made suspended starts once resumed to 0, on its own OS thread; one
    // that runs parks at its next platform call, wait or sleep while suspended.
    if e.real.is_some() {
        if let Some(i) = start.and_then(|id| e.kernel.threads.list.iter().position(|t| t.id == id))
        {
            crate::real_threads::start_thread(e, i);
        }
        if delta > 0 {
            crate::real_threads::suspend_called(e, handle, previous.saturating_add_signed(delta));
        }
        crate::real_threads::suspends_changed(e);
    }
    previous
}

// Platform: replaces KERNEL32.DLL ResumeThread (import)
/// Lowers a thread's suspend count (not below 0) and returns the previous
/// one; at 0 the thread runs at the next switch point.
pub(super) fn resume_thread(e: &mut Engine, handle: u32) -> u32 {
    change_suspend_count(e, handle, -1)
}

// Platform: replaces KERNEL32.DLL SuspendThread (import)
/// Raises a thread's suspend count and returns the previous one. (A thread
/// suspends another only between switch points here, so it never stops one
/// in the middle of its work; with real threads the target stops at its next
/// platform call, wait or sleep, `crate::real_threads`.)
pub(super) fn suspend_thread(e: &mut Engine, handle: u32) -> u32 {
    change_suspend_count(e, handle, 1)
}

/// `STILL_ACTIVE`: what `GetExitCodeThread` answers for a thread that has not ended.
const STILL_ACTIVE: u32 = 0x103;

// Platform: replaces KERNEL32.DLL GetExitCodeThread (import)
/// `GetExitCodeThread(handle, code out)`: a thread that ended (its start function returned or
/// it called `ExitThread`) gives its code, any other thread (not started, running, waiting, or
/// stopped by the run) `STILL_ACTIVE`, the current thread's pseudo handle too; TRUE. A handle
/// that is no thread: FALSE with `ERROR_INVALID_HANDLE`.
pub(super) fn get_exit_code_thread(e: &mut Engine, handle: u32, code: Ptr) -> u32 {
    let value = if handle == CURRENT_THREAD {
        STILL_ACTIVE
    } else if matches!(
        e.kernel.objects.get(&handle),
        Some(KernelObject::Thread { .. })
    ) {
        match crate::thread_host::by_handle(e, handle).map(|t| t.state.clone()) {
            Some(crate::thread_host::RunState::Finished { code }) => code,
            _ => STILL_ACTIVE,
        }
    } else {
        e.kernel.last_error = ERROR_INVALID_HANDLE;
        return 0;
    };
    e.mem.set_u32(code.addr(), value);
    1
}

// Platform: replaces KERNEL32.DLL ExitThread (import)
/// Ends the running game thread with `code` (its handle becomes signalled).
pub(super) fn exit_thread(e: &mut Engine, code: u32) {
    crate::thread_host::host_for(e).exit(e, code);
}

/// Thread-local storage indexes Windows provides (`TLS_MINIMUM_AVAILABLE`
/// 64 plus the 1024 expansion slots), and `TlsAlloc`'s failure value.
const TLS_INDEXES: usize = 1088;
const TLS_OUT_OF_INDEXES: u32 = 0xffff_ffff;

// Platform: replaces KERNEL32.DLL TlsAlloc (import)
/// The lowest free thread-local storage index (its value reads 0 on every
/// thread until set), or `TLS_OUT_OF_INDEXES` when all are taken.
pub(super) fn tls_alloc(e: &mut Engine) -> u32 {
    let used = &mut e.kernel.tls_allocated;
    if used.is_empty() {
        used.resize(TLS_INDEXES, false);
    }
    match used.iter().position(|u| !u) {
        Some(i) => {
            used[i] = true;
            crate::real_threads::tls_index_reset(e, i as u32);
            i as u32
        }
        None => TLS_OUT_OF_INDEXES,
    }
}

fn tls_in_use(e: &Engine, index: u32) -> bool {
    e.kernel
        .tls_allocated
        .get(index as usize)
        .copied()
        .unwrap_or(false)
}

// Platform: replaces KERNEL32.DLL TlsFree (import)
/// Frees an index and forgets its value on every thread; 0 for an index
/// that isn't allocated.
pub(super) fn tls_free(e: &mut Engine, index: u32) -> i32 {
    if !tls_in_use(e, index) {
        return 0;
    }
    e.kernel.tls_allocated[index as usize] = false;
    e.kernel.tls_values.retain(|&(_, i), _| i != index);
    crate::real_threads::tls_index_reset(e, index);
    1
}

// Platform: replaces KERNEL32.DLL TlsGetValue (import)
/// The calling thread's value at `index` (0 if never set). The calling
/// thread is `GetCurrentThreadId`'s.
pub(super) fn tls_get_value(e: &mut Engine, index: u32) -> u32 {
    let thread = get_current_thread_id(e);
    e.kernel
        .tls_values
        .get(&(thread, index))
        .copied()
        .unwrap_or(0)
}

// Platform: replaces KERNEL32.DLL TlsSetValue (import)
/// Stores the calling thread's value at `index`; 0 for an index past the
/// last one Windows provides. As on Windows, the index isn't checked against
/// the ones `TlsAlloc` handed out.
pub(super) fn tls_set_value(e: &mut Engine, index: u32, value: u32) -> i32 {
    if index as usize >= TLS_INDEXES {
        return 0;
    }
    let thread = get_current_thread_id(e);
    e.kernel.tls_values.insert((thread, index), value);
    1
}

// Platform: replaces KERNEL32.DLL SetThreadPriority (import)
/// Accepts any priority for a thread handle or the current thread (the
/// threads do not run, so it has no effect); 0 for another handle.
pub(super) fn set_thread_priority(e: &mut Engine, handle: u32, _priority: i32) -> i32 {
    (handle == CURRENT_THREAD
        || matches!(
            e.kernel.objects.get(&handle),
            Some(KernelObject::Thread { .. })
        )) as i32
}

// Platform: replaces KERNEL32.DLL SetThreadIdealProcessor (import)
/// Accepts any ideal processor for a thread handle or the current thread and answers 0, not the
/// previous ideal processor Windows would report (the threads are not pinned here, so it has no
/// effect; the only caller discards the answer). Another handle fails as on Windows: `(DWORD)-1`
/// with `ERROR_INVALID_HANDLE`. Havok's worker threads (`hkCpuJobThreadPool`'s thread function
/// `00d2cfb0`) set it by their thread number.
pub(super) fn set_thread_ideal_processor(e: &mut Engine, handle: u32, _processor: u32) -> u32 {
    if set_thread_priority(e, handle, 0) != 0 {
        0
    } else {
        e.kernel.last_error = ERROR_INVALID_HANDLE;
        u32::MAX
    }
}

/// The store of an interlocked import: the race census (`NV_RACE_CENSUS`) doesn't count it.
fn interlocked_store(e: &Engine, at: u32, value: i32) {
    match e.mem.race_census() {
        Some(r) => {
            r.interlocked(true);
            e.mem.set_i32(at, value);
            r.interlocked(false);
        }
        None => e.mem.set_i32(at, value),
    }
}

// Platform: replaces KERNEL32.DLL InterlockedIncrement (import)
pub(super) fn interlocked_increment(e: &mut Engine, target: Ptr) -> i32 {
    let v = e.mem.i32(target.addr()).wrapping_add(1);
    interlocked_store(e, target.addr(), v);
    v
}

// Platform: replaces KERNEL32.DLL InterlockedDecrement (import)
pub(super) fn interlocked_decrement(e: &mut Engine, target: Ptr) -> i32 {
    let v = e.mem.i32(target.addr()).wrapping_sub(1);
    interlocked_store(e, target.addr(), v);
    v
}

// Platform: replaces KERNEL32.DLL InterlockedExchange (import)
pub(super) fn interlocked_exchange(e: &mut Engine, target: Ptr, value: i32) -> i32 {
    let old = e.mem.i32(target.addr());
    interlocked_store(e, target.addr(), value);
    old
}

// Platform: replaces KERNEL32.DLL InterlockedExchangeAdd (import)
pub(super) fn interlocked_exchange_add(e: &mut Engine, target: Ptr, value: i32) -> i32 {
    let old = e.mem.i32(target.addr());
    interlocked_store(e, target.addr(), old.wrapping_add(value));
    old
}

// Platform: replaces KERNEL32.DLL InterlockedCompareExchange (import)
pub(super) fn interlocked_compare_exchange(
    e: &mut Engine,
    target: Ptr,
    exchange: i32,
    comparand: i32,
) -> i32 {
    let old = e.mem.i32(target.addr());
    if old == comparand {
        interlocked_store(e, target.addr(), exchange);
    }
    if crate::queue_check::enabled() {
        // Diagnostic only (`NV_QUEUE_CHECK`, not exe behaviour).
        crate::queue_check::exchange(e, target.addr(), exchange, comparand, old);
    }
    old
}

// Platform: replaces KERNEL32.DLL critical sections (imports)
// A critical section belongs to one thread at a time, as Windows has it: each is a mutex
// kernel object of this table (by the section's address; `RTL_CRITICAL_SECTION` itself is left
// as the game made it). Entering one another thread holds is a switch point (the thread waits
// as on an unsignalled object until the owner leaves); the owner may enter again (counted).
// Why it matters here: the IO thread holds an archive's lock across a seek and a read while
// the main thread reads the same archive; without the lock the reads interleaved (p112).

/// The mutex standing for the critical section at `section` (made on first use).
fn critical_section_mutex(e: &mut Engine, section: Ptr) -> u32 {
    if let Some(&handle) = e.kernel.critical_sections.get(&section.addr()) {
        return handle;
    }
    let handle = e.kernel.insert(KernelObject::Mutex {
        name: Vec::new(),
        owner: 0,
        count: 0,
    });
    e.kernel.critical_sections.insert(section.addr(), handle);
    handle
}

// Platform: replaces KERNEL32.DLL InitializeCriticalSection and DeleteCriticalSection (imports)
/// Makes the section new (unowned) / forgets it.
pub(super) fn critical_section_reset(e: &mut Engine, section: Ptr) {
    if let Some(handle) = e.kernel.critical_sections.remove(&section.addr()) {
        e.kernel.objects.remove(&handle);
    }
}

// Platform: replaces KERNEL32.DLL EnterCriticalSection (import)
/// Takes the section for the running thread, waiting (a switch point) while another holds it.
pub(super) fn enter_critical_section(e: &mut Engine, section: Ptr) {
    let handle = critical_section_mutex(e, section);
    wait_one(e, handle, INFINITE);
    if let Some(r) = e.mem.race_census() {
        r.lock_taken();
    }
}

// Platform: replaces KERNEL32.DLL LeaveCriticalSection (import)
/// Counts the owner's hold down; at 0 the section is free and its waiters may go on.
pub(super) fn leave_critical_section(e: &mut Engine, section: Ptr) {
    let Some(&handle) = e.kernel.critical_sections.get(&section.addr()) else {
        return;
    };
    let freed = match e.kernel.objects.get_mut(&handle) {
        Some(KernelObject::Mutex { owner, count, .. }) if *count > 0 => {
            *count -= 1;
            if *count == 0 {
                *owner = 0;
                true
            } else {
                false
            }
        }
        _ => false,
    };
    if freed {
        crate::thread_host::signal(e);
    }
    if let Some(r) = e.mem.race_census() {
        r.lock_released();
    }
}

// Platform: replaces KERNEL32.DLL TryEnterCriticalSection (import)
/// Takes the section when it is free or the running thread's (1), else 0 without waiting.
pub(super) fn try_enter_critical_section(e: &mut Engine, section: Ptr) -> i32 {
    let handle = critical_section_mutex(e, section);
    if signalled(e, handle) {
        take(e, handle);
        if let Some(r) = e.mem.race_census() {
            r.lock_taken();
        }
        1
    } else {
        0
    }
}

// Platform: replaces KERNEL32.DLL InitializeCriticalSectionAndSpinCount (import)
pub(super) fn initialize_critical_section_and_spin_count(
    e: &mut Engine,
    section: Ptr,
    _spin: u32,
) -> i32 {
    critical_section_reset(e, section);
    1
}

// Platform: replaces KERNEL32.DLL InitializeCriticalSectionAndSpinCount
// (import, slot 00fdf130): one thread, nothing to set up; nonzero is success.

/// `WaitForSingleObject` timeout and results.
pub(super) const INFINITE: u32 = 0xffff_ffff;
pub(super) const WAIT_OBJECT_0: u32 = 0;
const WAIT_TIMEOUT: u32 = 0x102;
const WAIT_FAILED: u32 = 0xffff_ffff;

/// Named kernel objects (shared between processes) are not provided.
fn unnamed(call: &str, name: Ptr) {
    if !name.is_null() {
        panic!(
            "{call}: named object at {:08x}; named kernel objects are not provided \
             (platform, units/platform.rs)",
            name.addr()
        );
    }
}

/// Stops the engine: a wait nothing can satisfy.
fn stop_blocked(what: String) -> ! {
    panic!(
        "{what}: no game thread can go on to signal it \
         (KERNEL32.DLL import, platform; thread host)"
    )
}

/// Whether an object would let a waiter go on now, without taking it: a
/// signalled event, a semaphore with a count, an ended thread.
pub fn signalled(e: &Engine, handle: u32) -> bool {
    // Real threads keep events and semaphores off the kernel table (`real_threads::sync_object`).
    if let Some(o) = crate::real_threads::sync_object(e, handle) {
        return o.available();
    }
    match e.kernel.objects.get(&handle) {
        Some(KernelObject::Event { signalled, .. }) => *signalled,
        Some(KernelObject::Semaphore { count, .. }) => *count > 0,
        Some(KernelObject::Thread { .. }) => {
            crate::thread_host::thread_ended(e, handle).unwrap_or(false)
        }
        Some(KernelObject::Mutex { owner, .. }) => {
            *owner == 0 || *owner == crate::thread_host::current_id(e)
        }
        _ => false,
    }
}

/// Waits until `handle` would let a waiter go on ([`signalled`]) and leaves it as it is: a
/// semaphore keeps its count and an auto-reset event stays set for the waiter that takes it
/// later. nv-rs's own, not an import (the fixes preset's `NV_SCRIPTS_AFTER_AI_TASKS`). The wait
/// is the imports' (`crate::thread_host`), under the kernel lock with real threads as theirs is;
/// one nothing can satisfy stops the engine.
pub fn wait_without_taking(e: &mut Engine, handle: u32) {
    let _kernel = crate::real_threads::kernel_guard(e);
    while !signalled(e, handle) {
        if !crate::thread_host::host_for(e).block(e, &[handle], false, None, signalled) {
            let what = describe(e, handle);
            stop_blocked(format!(
                "waiting for handle {handle:#x} without taking it would block forever on a {what}"
            ));
        }
    }
}

/// Takes an object a waiter goes on with: resets an auto-reset event, counts a
/// semaphore down; an ended thread stays signalled. `None` for a handle that
/// is not open.
fn take(e: &mut Engine, handle: u32) -> Option<bool> {
    if let Some(o) = crate::real_threads::sync_object(e, handle) {
        let taken = o.try_take();
        if taken {
            crate::thread_host::signal_taken(e);
        }
        return Some(taken);
    }
    let me = crate::thread_host::current_id(e);
    let taken = match e.kernel.objects.get_mut(&handle) {
        Some(KernelObject::Event {
            manual_reset,
            signalled,
        }) => {
            let was = *signalled;
            if was && !*manual_reset {
                *signalled = false;
            }
            was
        }
        Some(KernelObject::Semaphore { count, .. }) => {
            let was = *count > 0;
            if was {
                *count -= 1;
            }
            was
        }
        Some(KernelObject::Thread { .. }) => {
            crate::thread_host::thread_ended(e, handle).unwrap_or(false)
        }
        Some(KernelObject::Window) => false,
        Some(KernelObject::RegistryKey) => false,
        Some(KernelObject::UserObject(_)) => false,
        // A mutex is taken by its owner again (recursively) or by anyone when unowned.
        Some(KernelObject::Mutex { owner, count, .. }) => {
            if *owner == 0 || *owner == me {
                *owner = me;
                *count += 1;
                true
            } else {
                false
            }
        }
        // A file handle is signalled while no I/O is pending (all of it is synchronous here).
        Some(KernelObject::File(_)) => true,
        // Waiting on a file search handle is not provided (not measured).
        Some(KernelObject::FindFile(_)) => {
            panic!("waiting on file search {handle:#x} is not provided")
        }
        Some(KernelObject::Heap) => panic!("waiting on heap {handle:#x} is not provided"),
        None if handle == CURRENT_THREAD => false,
        None => return None,
    };
    if taken {
        crate::thread_host::signal_taken(e);
    }
    Some(taken)
}

/// What a waiter waits on, for a stop's message.
fn describe(e: &Engine, handle: u32) -> String {
    match e.kernel.objects.get(&handle) {
        Some(KernelObject::Event { manual_reset, .. }) => format!(
            "{} event not signalled",
            if *manual_reset {
                "manual-reset"
            } else {
                "auto-reset"
            }
        ),
        Some(KernelObject::Semaphore { maximum, .. }) => {
            format!("semaphore count 0 (maximum {maximum})")
        }
        Some(KernelObject::Thread { start, .. }) => {
            format!("thread (start {start:08x}) still running")
        }
        _ if handle == CURRENT_THREAD => "the current thread".to_string(),
        _ => "closed handle".to_string(),
    }
}

// Platform: replaces KERNEL32.DLL CreateEventA (import)
/// `CreateEventA(security, manual reset, initial state, name)`: a new
/// event's handle. Named events stop the engine.
pub(super) fn create_event_a(
    e: &mut Engine,
    _security: u32,
    manual_reset: i32,
    initial: i32,
    name: Ptr,
) -> u32 {
    unnamed("CreateEventA", name);
    e.kernel.insert(KernelObject::Event {
        manual_reset: manual_reset != 0,
        signalled: initial != 0,
    })
}

/// Sets an event's state; 0 if `handle` is not an open event.
fn set_event_state(e: &mut Engine, handle: u32, state: bool) -> i32 {
    match e.kernel.objects.get_mut(&handle) {
        Some(KernelObject::Event { signalled, .. }) => {
            *signalled = state;
            if state {
                crate::thread_host::signal_object(e, handle);
            }
            1
        }
        _ => 0,
    }
}

// Platform: replaces KERNEL32.DLL SetEvent (import)
/// On the main thread, the threads it lets go on run before it goes on
/// (`thread_host::Scheme::wake`; `thread_host::request_wake`).
pub(super) fn set_event(e: &mut Engine, handle: u32) -> i32 {
    let done = set_event_state(e, handle, true);
    if done != 0 {
        crate::thread_host::request_wake(e, signalled);
    }
    done
}

// Platform: replaces KERNEL32.DLL ResetEvent (import)
pub(super) fn reset_event(e: &mut Engine, handle: u32) -> i32 {
    set_event_state(e, handle, false)
}

// Platform: replaces KERNEL32.DLL CreateSemaphoreA (import)
/// `CreateSemaphoreA(security, initial count, maximum count, name)`: a new
/// semaphore's handle, or 0 for counts Windows rejects (maximum not
/// positive, initial outside 0..=maximum). Named semaphores stop the
/// engine.
pub(super) fn create_semaphore_a(
    e: &mut Engine,
    _security: u32,
    initial: i32,
    maximum: i32,
    name: Ptr,
) -> u32 {
    unnamed("CreateSemaphoreA", name);
    if maximum <= 0 || initial < 0 || initial > maximum {
        return 0;
    }
    e.kernel.insert(KernelObject::Semaphore {
        count: initial,
        maximum,
    })
}

// Platform: replaces KERNEL32.DLL ReleaseSemaphore (import)
/// `ReleaseSemaphore(handle, release count, previous count out)`: adds to
/// the count and stores the previous one (if the pointer is not null).
/// Returns 0 without a change if `handle` is not a semaphore, the release
/// count is not positive or the count would pass the maximum.
pub(super) fn release_semaphore(e: &mut Engine, handle: u32, release: i32, previous: Ptr) -> i32 {
    let old = match e.kernel.objects.get_mut(&handle) {
        Some(KernelObject::Semaphore { count, maximum })
            if release > 0 && release <= *maximum - *count =>
        {
            let old = *count;
            *count += release;
            old
        }
        _ => return 0,
    };
    crate::thread_host::signal_object(e, handle);
    if !previous.is_null() {
        e.mem.set_i32(previous.addr(), old);
    }
    // On the main thread, the threads it lets go on run now (`thread_host::Scheme::WAKE`).
    crate::thread_host::request_wake(e, signalled);
    1
}

// Platform: replaces KERNEL32.DLL WaitForSingleObject (import)
/// `WaitForSingleObject(handle, timeout)`: a signalled object is taken at
/// once (`WAIT_OBJECT_0`), resetting an auto-reset event or counting a
/// semaphore down; an ended thread's handle is signalled. Otherwise the wait
/// is a switch point (`crate::thread_host`): the other game threads run until
/// the object is signalled, none can go on, or (on the main thread) the clock
/// passes the timeout (after one pass, so a timeout of 0 gives each one
/// turn). Still not signalled, a finite wait times out (`WAIT_TIMEOUT`; the
/// clock is not advanced) and an `INFINITE` one would block forever and
/// stops the engine. An unknown handle gives `WAIT_FAILED`. A blocking call: a turn that used
/// up its time slice ends first (`thread_host::blocking_call`).
pub(super) fn wait_for_single_object(e: &mut Engine, handle: u32, timeout: u32) -> u32 {
    crate::thread_host::blocking_call(e);
    wait_one(e, handle, timeout)
}

/// [`wait_for_single_object`] without the blocking call's turn end: `EnterCriticalSection`'s
/// wait, which switches only when the section is held (contended).
fn wait_one(e: &mut Engine, handle: u32, timeout: u32) -> u32 {
    let finite = timeout != INFINITE;
    let deadline = finite.then(|| e.clock_now_us() + u64::from(timeout) * 1000);
    loop {
        match take(e, handle) {
            None => return WAIT_FAILED,
            Some(true) => return WAIT_OBJECT_0,
            Some(false) => {}
        }
        if crate::thread_host::host_for(e).block(e, &[handle], false, deadline, signalled) {
            continue;
        }
        if finite {
            return WAIT_TIMEOUT;
        }
        let what = describe(e, handle);
        stop_blocked(format!(
            "WaitForSingleObject(handle {handle:#x}, INFINITE) would block forever on a {what}"
        ));
    }
}

// Platform: replaces KERNEL32.DLL WaitForMultipleObjects (import)
/// `WaitForMultipleObjects(count, handles, wait all, timeout)`: with `wait
/// all`, when every object is signalled they are all taken and
/// `WAIT_OBJECT_0` returned; otherwise the first signalled one (by index) is
/// taken and `WAIT_OBJECT_0 + index` returned. Not ready, it is a switch
/// point as in `WaitForSingleObject`, then times out or stops. A count of 0
/// or above 64, or a closed handle, gives `WAIT_FAILED`.
pub(super) fn wait_for_multiple_objects(
    e: &mut Engine,
    count: u32,
    handles: Ptr,
    all: i32,
    timeout: u32,
) -> u32 {
    if count == 0 || count > 64 {
        return WAIT_FAILED;
    }
    // A blocking call: a turn that used up its time slice ends first.
    crate::thread_host::blocking_call(e);
    // At most 64 handles (checked above): on the stack.
    let mut handles_read = [0u32; 64];
    for (i, h) in handles_read[..count as usize].iter_mut().enumerate() {
        *h = e.mem.u32(handles.addr() + 4 * i as u32);
    }
    let list = &handles_read[..count as usize];
    if list
        .iter()
        .any(|&h| !e.kernel.objects.contains_key(&h) && h != CURRENT_THREAD)
    {
        return WAIT_FAILED;
    }
    let all = all != 0;
    let finite = timeout != INFINITE;
    let deadline = finite.then(|| e.clock_now_us() + u64::from(timeout) * 1000);
    loop {
        // With real threads, events and semaphores are taken off the kernel lock too
        // (`real_threads::sync_object`): one seen free may be gone by the take, so a take's answer
        // counts, and those of a wait for all go together or not at all.
        if all {
            if list.iter().all(|&h| signalled(e, h)) && crate::real_threads::take_all_sync(e, list)
            {
                for &h in list {
                    if crate::real_threads::sync_object(e, h).is_none() {
                        take(e, h);
                    }
                }
                return WAIT_OBJECT_0;
            }
        } else if let Some(i) = list
            .iter()
            .position(|&h| signalled(e, h) && take(e, h) == Some(true))
        {
            return WAIT_OBJECT_0 + i as u32;
        }
        if crate::thread_host::host_for(e).block(e, list, all, deadline, signalled) {
            continue;
        }
        if finite {
            return WAIT_TIMEOUT;
        }
        let what: Vec<String> = list.iter().map(|&h| describe(e, h)).collect();
        stop_blocked(format!(
            "WaitForMultipleObjects({count}, all {all}, INFINITE) would block forever on {}",
            what.join(", ")
        ));
    }
}

// Platform: replaces KERNEL32.DLL CloseHandle (import)
/// Closes a handle from this table; 0 for one that is not open. A file handle that wrote
/// publishes the file's size and times to its directory entry ([`super::Layer::file_closed`]).
pub fn close_handle(e: &mut Engine, handle: u32) -> i32 {
    crate::real_threads::handle_closed(e, handle);
    match e.kernel.objects.remove(&handle) {
        Some(KernelObject::File(file)) => {
            if let Some(layer) = LAYER.get() {
                (layer.file_closed)(e, &file);
            }
            1
        }
        Some(_) => 1,
        None => 0,
    }
}

#[cfg(test)]
mod tests;
