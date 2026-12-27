//! Guest thread operations and the kernel objects they wait on.

use super::{signalled, KernelObject, ERROR_INVALID_HANDLE};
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

#[cfg(test)]
mod tests;
