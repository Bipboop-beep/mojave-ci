//! Guest critical sections in aligned words or the shared fallback table.

use super::*;

/// The spin count a section uses at most before it parks ([`enter_critical_section`]).
const SECTION_SPIN_MAX: u32 = 4000;

/// A critical section's own words in its guest `RTL_CRITICAL_SECTION`, as Windows keeps them there:
/// the owner (`OwningThread`, +0xc: a thread id, 0 when free) and the threads waiting for it
/// (+4, where Windows keeps its `LockCount`), as atomics; the holds (`RecursionCount`, +8) and the
/// spin count (`SpinCount`, +0x14) are plain words only the owner (or the initialiser) writes.
/// `None` for a section not 4-aligned (the shared table then keeps it: [`World::sections`]).
fn section_words(e: &Engine, a: u32) -> Option<(&AtomicU32, &AtomicU32)> {
    Some((
        e.mem.atomic_u32(a.wrapping_add(0xc))?,
        e.mem.atomic_u32(a.wrapping_add(4))?,
    ))
}

/// Tries to make `me` the owner of a free section: one compare-exchange on its owner word.
fn take_section(owner: &AtomicU32, me: u32) -> bool {
    owner.load(Ordering::Relaxed) == 0
        && owner
            .compare_exchange(0, me, Ordering::Acquire, Ordering::Relaxed)
            .is_ok()
}

// Real threads: replaces KERNEL32.DLL EnterCriticalSection (import)
/// Takes the section for the calling thread (again, counted, when it holds it), as Windows does:
/// one compare-exchange on the section's own owner word when it is free (no shared lock), else
/// its spin count of tries, then the thread parks until the owner's leave wakes it. The kernel
/// lock, if this thread holds it, is given back while it waits.
pub(super) fn enter_critical_section(e: &mut Engine, section: Ptr) {
    let r = ctx(e);
    let (w, me) = (r.world, r.id);
    w.safe_point();
    park_here_keeping(e);
    let a = section.addr();
    let Some((owner, waiting)) = section_words(e, a) else {
        return enter_section_in_table(e, section);
    };
    let count_at = a.wrapping_add(8);
    if owner.load(Ordering::Relaxed) == me {
        e.mem.set_u32(count_at, e.mem.u32(count_at).wrapping_add(1));
        return;
    }
    if take_section(owner, me) {
        e.mem.set_u32(count_at, 1);
        return;
    }
    // The spin count's low 24 bits, capped; Windows' dynamic-spin flag (`0x02000000`, which
    // `DEFAULT_SECTION_SPIN` carries) is not followed: Windows tunes the count from how often
    // spinning paid off, in ntdll code that is not the game's and not documented, so the count it
    // starts with is kept. No spin while this thread holds the kernel lock (inside a platform
    // call): it would hold up every other thread's platform calls meanwhile, so it parks at once,
    // giving the lock back.
    let spins = if w.kernel.held_here() {
        0
    } else {
        (e.mem.u32(a.wrapping_add(0x14)) & 0x00ff_ffff).min(SECTION_SPIN_MAX)
    };
    for _ in 0..spins {
        std::hint::spin_loop();
        if take_section(owner, me) {
            e.mem.set_u32(count_at, 1);
            return;
        }
    }
    note_state(e, || {
        format!(
            "waiting for critical section {a:08x} (held by thread {})",
            owner.load(Ordering::Relaxed)
        )
    });
    // The kernel table's last-error code as this thread has it while it holds the lock, written back once the lock is
    // taken again, as [`keeping_table_last_error`] does (the wait and a park meanwhile run no game code of its own).
    let own_error = w.kernel.held_here().then(|| e.kernel.last_error);
    let held = w.kernel.release_all();
    let was = w.leave_guest();
    let started = timed_wait().then(std::time::Instant::now);
    let site = if started.is_some() { wait_site(e) } else { 0 };
    // Main's wait: the owner then, the platform function it is in and its processor time, for the hitch log.
    let owned_by = (started.is_some() && role() == 0 && crate::hitch::on()).then(|| {
        let thread = owner.load(Ordering::Relaxed);
        (
            thread,
            crate::thread_cpu::call_of(w.run, thread),
            crate::thread_cpu::cpu_ns(w.run, thread),
            crate::thread_cpu::render_wait_of(w.run, thread),
        )
    });
    // Counted, then listed, then the owner word tried: a leave that frees it after the count sees
    // the count and wakes the listed (`leave_critical_section`), so no wake is missed.
    waiting.fetch_add(1, Ordering::SeqCst);
    let parker = std::sync::Arc::new(Waiter {
        thread: std::thread::current(),
        handles: vec![a],
        woken: AtomicBool::new(false),
        all: false,
    });
    guard(&w.section_parkers).push(std::sync::Arc::clone(&parker));
    // The main thread ends the run when a game thread stopped (it may have stopped holding this
    // section, which then never comes free): the stop wakes the section's waiters.
    let mut stop = None;
    let mut woken = false;
    loop {
        if ctx(e).suspend.load(Ordering::Relaxed) {
            // Suspended meanwhile: it parks without taking the section.
            park_here(e);
        }
        parker.woken.store(false, Ordering::SeqCst);
        // Ordered before the owner word's load below (a Relaxed load may otherwise be read
        // before the store): a leave that read `woken` as still set, and so woke another
        // waiter, freed the section before this fence, and the load sees it free.
        std::sync::atomic::fence(Ordering::SeqCst);
        if take_section(owner, me) {
            break;
        }
        if woken {
            if let Some(stats) = lock_stats() {
                stats.spurious.fetch_add(1, Ordering::Relaxed);
            }
        }
        woken = true;
        if me == MAIN_THREAD_ID && w.any_stop.load(Ordering::SeqCst) {
            stop = guard(&w.stopped).clone();
            break;
        }
        if !parker.woken.load(Ordering::SeqCst) {
            std::thread::park();
        }
    }
    waiting.fetch_sub(1, Ordering::SeqCst);
    guard(&w.section_parkers).retain(|o| !std::sync::Arc::ptr_eq(o, &parker));
    if stop.is_none() {
        e.mem.set_u32(count_at, 1);
    }
    if let Some(t) = started {
        let d = t.elapsed();
        if let Some(stats) = lock_stats() {
            stats.section[role()].add(d);
        }
        hitch_wait(crate::hitch::WaitKind::Section, site, d);
        if let Some((thread, call, cpu_before, render_wait)) = owned_by {
            let ns = d.as_nanos().min(u128::from(u64::MAX)) as u64;
            if ns >= crate::hitch::HOLDER_WAIT_NS {
                crate::hitch::section_holder(
                    w.run,
                    crate::hitch::LockHolder {
                        section: a,
                        thread,
                        start: crate::thread_cpu::start_of(w.run, thread),
                        call,
                        call_name: call_words(w, call),
                        wait_ns: ns,
                        measured_ns: ns,
                        cpu_ns: cpu_before
                            .zip(crate::thread_cpu::cpu_ns(w.run, thread))
                            .map(|(b, after)| after.saturating_sub(b)),
                        site: String::new(),
                        handoffs: 0,
                        render_wait,
                    },
                );
            }
        }
    }
    if was {
        w.enter_guest();
    }
    w.kernel.take_again(w, held);
    if let Some(code) = own_error {
        e.kernel.last_error = code;
    }
    note_state(e, String::new);
    if let Some(why) = stop {
        panic!("{why}");
    }
}

// Real threads: replaces KERNEL32.DLL LeaveCriticalSection (import)
/// Counts a hold down (as on Windows and the stepped host, whoever calls it); at 0 the section is
/// free, and one thread waiting for it wakes to try for it again, as Windows wakes one: the first
/// not woken already (one woken that has not tried yet will try anyway). A waiter that loses the
/// section to another thread parks again, and that thread's leave wakes the next.
pub(super) fn leave_critical_section(e: &mut Engine, section: Ptr) {
    let w = ctx(e).world;
    let a = section.addr();
    let Some((owner, waiting)) = section_words(e, a) else {
        return leave_section_in_table(e, section);
    };
    let count_at = a.wrapping_add(8);
    let count = e.mem.u32(count_at);
    if count == 0 {
        return;
    }
    e.mem.set_u32(count_at, count - 1);
    if count == 1 {
        owner.store(0, Ordering::SeqCst);
        if waiting.load(Ordering::SeqCst) > 0 {
            if let Some(stats) = lock_stats() {
                stats.notifies.fetch_add(1, Ordering::Relaxed);
            }
            let parkers = guard(&w.section_parkers);
            if let Some(o) = parkers
                .iter()
                .find(|o| o.handles[0] == a && !o.woken.load(Ordering::SeqCst))
            {
                o.woken.store(true, Ordering::SeqCst);
                o.thread.unpark();
            }
        }
    }
}

// Real threads: replaces KERNEL32.DLL TryEnterCriticalSection (import)
pub(super) fn try_enter_critical_section(e: &mut Engine, section: Ptr) -> i32 {
    let me = ctx(e).id;
    let a = section.addr();
    let Some((owner, _)) = section_words(e, a) else {
        return try_enter_section_in_table(e, section);
    };
    let count_at = a.wrapping_add(8);
    if owner.load(Ordering::Relaxed) == me {
        e.mem.set_u32(count_at, e.mem.u32(count_at).wrapping_add(1));
        return 1;
    }
    if take_section(owner, me) {
        e.mem.set_u32(count_at, 1);
        return 1;
    }
    0
}

/// A section's words made free with `spin` as its spin count (`InitializeCriticalSection*`,
/// `DeleteCriticalSection`).
fn section_reset(e: &mut Engine, section: Ptr, spin: u32) {
    let a = section.addr();
    match section_words(e, a) {
        Some((owner, waiting)) => {
            owner.store(0, Ordering::SeqCst);
            waiting.store(0, Ordering::SeqCst);
            e.mem.set_u32(a.wrapping_add(8), 0);
            e.mem.set_u32(a.wrapping_add(0x14), spin);
        }
        None => {
            guard(&ctx(e).world.sections).remove(&a);
        }
    }
}

/// The spin word Windows writes for a section given no spin count of its own
/// (`InitializeCriticalSection`, or `InitializeCriticalSectionAndSpinCount` with 0): 2000 tries,
/// with its dynamic-spin flag in the top byte. Measured on Windows 11, 32- and 64-bit
/// (measure/real-threads/cs-spin).
const DEFAULT_SECTION_SPIN: u32 = 0x0200_07d0;

// Real threads: replaces KERNEL32.DLL InitializeCriticalSection (import)
pub(super) fn initialize_critical_section(e: &mut Engine, section: Ptr) {
    section_reset(e, section, DEFAULT_SECTION_SPIN);
}

// Real threads: replaces KERNEL32.DLL DeleteCriticalSection (import)
pub(super) fn delete_critical_section(e: &mut Engine, section: Ptr) {
    section_reset(e, section, 0);
}

// Real threads: replaces KERNEL32.DLL InitializeCriticalSectionAndSpinCount (import)
pub(super) fn initialize_critical_section_and_spin_count(
    e: &mut Engine,
    section: Ptr,
    spin: u32,
) -> i32 {
    let spin = if spin == 0 {
        DEFAULT_SECTION_SPIN
    } else {
        spin
    };
    section_reset(e, section, spin);
    1
}

/// [`enter_critical_section`] for a section not 4-aligned: the shared table ([`World::sections`]),
/// waiting by sleeping 0 ms (the exe's sections are aligned; this is a fallback).
fn enter_section_in_table(e: &mut Engine, section: Ptr) {
    let r = ctx(e);
    let (w, me) = (r.world, r.id);
    loop {
        {
            let mut table = guard(&w.sections);
            let s = table.entry(section.addr()).or_default();
            if s.owner == 0 || s.owner == me {
                s.owner = me;
                s.count += 1;
                return;
            }
        }
        keeping_table_last_error(e, |_| real_sleep(w, 0));
        main_stop_check(e);
    }
}

fn leave_section_in_table(e: &mut Engine, section: Ptr) {
    let w = ctx(e).world;
    let mut table = guard(&w.sections);
    if let Some(s) = table.get_mut(&section.addr()) {
        if s.count > 0 {
            s.count -= 1;
            if s.count == 0 {
                s.owner = 0;
            }
        }
    }
}

fn try_enter_section_in_table(e: &mut Engine, section: Ptr) -> i32 {
    let r = ctx(e);
    let (w, me) = (r.world, r.id);
    let mut table = guard(&w.sections);
    let s = table.entry(section.addr()).or_default();
    if s.owner == 0 || s.owner == me {
        s.owner = me;
        s.count += 1;
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests;
