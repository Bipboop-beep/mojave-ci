use super::*;
use crate::args;

#[test]
fn start_installs_every_sync_import_in_its_slot() {
    let (mut e, slot) = engine_with_imports();
    start(&mut e).unwrap();
    assert_eq!(SYNC_IMPORTS.len(), 17);
    for (i, name) in SYNC_IMPORTS.iter().enumerate() {
        assert!(!SYNC_IMPORTS[..i].contains(name), "{name}");
        let expected = sync_import(name).unwrap_or_else(|| panic!("no replacement for {name}"));
        let installed = e.registered_fn(slot(name)).unwrap();
        assert!(crate::abi::same_fn(installed, expected), "{name}");
    }
    assert!(sync_import("MissingImport").is_none());
}

/// `NV_HANG_DUMP`: unset, empty, `0` and `off` are off; a number is its seconds (at least 1); anything else 10 s.
/// The watchdog dumps at `secs` and `2 * secs` without a frame, never before main's first frame.
#[test]
fn hang_dump_reads_its_seconds_and_dumps_twice() {
    assert_eq!(hang_secs(None), None);
    assert_eq!(hang_secs(Some("")), None);
    assert_eq!(hang_secs(Some("0")), None);
    assert_eq!(hang_secs(Some("off")), None);
    assert_eq!(hang_secs(Some("15")), Some(15));
    assert_eq!(hang_secs(Some(" 7 ")), Some(7));
    assert_eq!(hang_secs(Some("1")), Some(1));
    assert_eq!(hang_secs(Some("yes")), Some(10));
    let due: Vec<u64> = (1..=40).filter(|&s| hang_dump_due(5, s, 10)).collect();
    assert_eq!(due, [10, 20]);
    assert!(!hang_dump_due(0, 10, 10), "no dump before the first frame");
}

/// A device function's slot is its byte offset into the ranges laid end to end: every address
/// of each range has its own slot, the second range's follow the first's, and an address
/// outside them (just before, at an end, between) has none.
#[test]
fn device_slots_number_the_ranges_end_to_end() {
    let ranges = [0x1000..0x1010, 0x2000..0x2008];
    assert_eq!(device_slot_in(&ranges, 0x1000), Some(0));
    assert_eq!(device_slot_in(&ranges, 0x100f), Some(15));
    assert_eq!(device_slot_in(&ranges, 0x2000), Some(16));
    assert_eq!(device_slot_in(&ranges, 0x2007), Some(23));
    for outside in [0x0fff, 0x1010, 0x1fff, 0x2008, 0] {
        assert_eq!(device_slot_in(&ranges, outside), None, "{outside:#x}");
    }
    let all: std::collections::BTreeSet<usize> = ranges
        .iter()
        .flat_map(|r| r.clone())
        .filter_map(|a| device_slot_in(&ranges, a))
        .collect();
    assert_eq!(all.len(), 24);
    assert_eq!(device_slot_in(&[], 0x1000), None);
}

/// Without the layer's ranges (this crate's tests) a device function is found by its address,
/// and a later registration at the same address replaces the earlier for both look-ups.
#[test]
fn locked_functions_are_found_by_address_without_the_layer() {
    fn one(_: &mut Engine, _: &[u32]) -> Ret {
        Ret {
            eax: 1,
            ..Ret::default()
        }
    }
    fn two(_: &mut Engine, _: &[u32]) -> Ret {
        Ret {
            eax: 2,
            ..Ret::default()
        }
    }
    let mut l = Locked::default();
    assert!(l.device(0x5000).is_none() && l.get(0x5000).is_none());
    l.insert(0x5000, one);
    let mut e = Engine::new();
    assert_eq!(l.device(0x5000).expect("found")(&mut e, &[]).u32(), 1);
    l.insert(0x5000, two);
    assert_eq!(l.device(0x5000).expect("found")(&mut e, &[]).u32(), 2);
    assert_eq!(l.get(0x5000).expect("found")(&mut e, &[]).u32(), 2);
    assert!(l.device(0x5004).is_none());
    // With device ranges: found by slot, each address its own, the latest registration kept,
    // and the same function as by address.
    let ranges = [0x5000..0x5100, 0x9000..0x9010];
    let mut l = Locked::default();
    l.insert_in(&ranges, 0x5004, one);
    l.insert_in(&ranges, 0x9008, two);
    let call = |f: Option<AbiFn>, e: &mut Engine| f.expect("found")(e, &[]).u32();
    assert_eq!(call(l.device_in(&ranges, 0x5004), &mut e), 1);
    assert_eq!(call(l.device_in(&ranges, 0x9008), &mut e), 2);
    assert!(l.device_in(&ranges, 0x5008).is_none(), "not registered");
    assert!(l.device_in(&ranges, 0x9004).is_none(), "not registered");
    l.insert_in(&ranges, 0x5004, two);
    assert_eq!(call(l.device_in(&ranges, 0x5004), &mut e), 2);
    assert_eq!(call(l.get(0x5004), &mut e), 2);
    assert_eq!(
        call(l.clone().device_in(&ranges, 0x9008), &mut e),
        2,
        "a thread's copy"
    );
}

/// Import slots of a test engine, by name (the order of `units::platform::imports`).
pub(super) fn engine_with_imports() -> (Engine, impl Fn(&str) -> u32) {
    let mut e = Engine::new();
    let names: Vec<&'static str> = crate::units::platform::imports()
        .iter()
        .map(|(_, n, _)| *n)
        .collect();
    let slots: Vec<(u32, &'static str)> = names
        .iter()
        .enumerate()
        .map(|(i, n)| (0x00fd_f000 + 4 * i as u32, *n))
        .collect();
    e.mem.map(0x00fd_f000, 0x2000);
    let imports: Vec<crate::exe::Import> = crate::units::platform::imports()
        .iter()
        .enumerate()
        .map(|(i, (dll, name, _))| crate::exe::Import {
            dll: dll.to_string(),
            name: name.to_string(),
            slot: 0x00fd_f000 + 4 * i as u32,
        })
        .collect();
    e.register_imports(&imports);
    e.start_real_clock();
    let slot = move |name: &str| {
        slots
            .iter()
            .find(|(_, n)| *n == name)
            .unwrap_or_else(|| panic!("no import {name}"))
            .0
    };
    (e, slot)
}

/// A game thread's start: `count` (word at +0) increments of the word at `param + 4` with
/// `InterlockedIncrement` and `count` plain increments under the critical section at
/// `param + 0x60` (its 24 bytes clear of the other words), the word at `param + 0x40`; then it
/// ends with the thread's id.
fn worker(e: &mut Engine, a: &[u32]) -> Ret {
    let p = a[0];
    let n = e.mem.u32(p);
    let inc = e.mem.u32(p + 0x10);
    let enter = e.mem.u32(p + 0x14);
    let leave = e.mem.u32(p + 0x18);
    let id = e.mem.u32(p + 0x1c);
    for _ in 0..n {
        e.call(inc, &args![p + 4]);
        e.call(enter, &args![p + 0x60]);
        let v = e.mem.u32(p + 0x40);
        std::hint::black_box(());
        e.mem.set_u32(p + 0x40, v + 1);
        e.call(leave, &args![p + 0x60]);
    }
    Ret {
        eax: e.call(id, &[]).eax,
        ..Ret::default()
    }
}

/// Real threads count with real atomics and real critical sections: four threads, each 20000
/// increments of each kind, lose none; the main thread waits on their handles for real.
#[test]
fn real_threads_count_without_losing_increments() {
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    e.mem.map(0x0040_0000, 0x1000);
    e.register(0x0040_0000, worker);
    let p = e.mem.alloc(0x100);
    e.mem.set_u32(p, 20_000);
    e.mem.set_u32(p + 0x10, slot("InterlockedIncrement"));
    e.mem.set_u32(p + 0x14, slot("EnterCriticalSection"));
    e.mem.set_u32(p + 0x18, slot("LeaveCriticalSection"));
    e.mem.set_u32(p + 0x1c, slot("GetCurrentThreadId"));
    let handles = e.mem.alloc(16);
    for k in 0..4 {
        let h = e
            .call(
                slot("CreateThread"),
                &args![0u32, 0u32, 0x0040_0000u32, p, 0u32, 0u32],
            )
            .eax;
        assert_ne!(h, 0);
        e.mem.set_u32(handles + 4 * k, h);
    }
    let waited = e
        .call(
            slot("WaitForMultipleObjects"),
            &args![4u32, handles, 1u32, 0xffff_ffffu32],
        )
        .eax;
    assert_eq!(waited, 0, "every thread ended");
    assert_eq!(e.mem.u32(p + 4), 80_000, "interlocked increments");
    assert_eq!(e.mem.u32(p + 0x40), 80_000, "increments under the section");
    let code = e.mem.alloc(4);
    let h = e.mem.u32(handles + 8);
    e.call(slot("GetExitCodeThread"), &args![h, code]);
    assert_eq!(e.mem.u32(code), 4, "the third thread made is id 4");
}

/// Events and semaphores block for real: a thread waits on an event the main thread sets,
/// then releases a semaphore main waits on.
#[test]
fn real_waits_block_until_signalled() {
    // The hitch counters belong to the process. A parallel test can count a wait for us.
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--ignored",
            "--exact",
            "real_threads::tests::child_waits_on_event_and_semaphore",
        ])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.contains("1 passed"), "{text}");
}

#[test]
#[ignore = "run in a separate process by real_waits_block_until_signalled"]
fn child_waits_on_event_and_semaphore() {
    fn ping(e: &mut Engine, a: &[u32]) -> Ret {
        let p = a[0];
        let (wait, release) = (e.mem.u32(p), e.mem.u32(p + 4));
        let (event, semaphore) = (e.mem.u32(p + 8), e.mem.u32(p + 12));
        e.call(wait, &args![event, 0xffff_ffffu32]);
        e.mem.set_u32(p + 16, 0x5a5a);
        e.call(release, &args![semaphore, 1u32, 0u32]);
        Ret::default()
    }
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    e.register(0x0040_1000, ping);
    let p = e.mem.alloc(0x20);
    let event = e
        .call(slot("CreateEventA"), &args![0u32, 0u32, 0u32, 0u32])
        .eax;
    let semaphore = e
        .call(slot("CreateSemaphoreA"), &args![0u32, 0u32, 1u32, 0u32])
        .eax;
    e.mem.set_u32(p, slot("WaitForSingleObject"));
    e.mem.set_u32(p + 4, slot("ReleaseSemaphore"));
    e.mem.set_u32(p + 8, event);
    e.mem.set_u32(p + 12, semaphore);
    e.call(
        slot("CreateThread"),
        &args![0u32, 0u32, 0x0040_1000u32, p, 0u32, 0u32],
    );
    // The thread is blocked on the event: a timed wait on the semaphore times out.
    let wait = slot("WaitForSingleObject");
    use crate::hitch::{since, snapshot, Count};
    let before = snapshot();
    assert_eq!(e.call(wait, &args![semaphore, 20u32]).eax, 0x102);
    let counts = since(&snapshot(), &before);
    assert_eq!(counts[Count::ObjectWaits as usize], 1);
    assert!(counts[Count::ObjectWaitNs as usize] > 0);
    assert_eq!(e.mem.u32(p + 16), 0);
    e.call(slot("SetEvent"), &args![event]);
    assert_eq!(e.call(wait, &args![semaphore, 0xffff_ffffu32]).eax, 0);
    assert_eq!(e.mem.u32(p + 16), 0x5a5a);
}

/// Work outside the kernel lock: another thread takes the lock while it runs, and the holds
/// come back after it (also after a panic); with the device lock held it stays held.
#[test]
fn work_without_the_kernel_lock_lets_others_take_it() {
    let (mut e, _) = engine_with_imports();
    start(&mut e).expect("real threads on");
    let world = e.real.as_ref().expect("real threads").world;
    world.kernel.lock(world);
    assert_eq!(world.kernel.depth.load(Ordering::Relaxed), 2);
    let other = without_kernel_lock(&e, || {
        assert!(!world.kernel.held_here());
        std::thread::spawn(move || {
            world.kernel.lock(world);
            world.kernel.unlock();
            true
        })
        .join()
        .expect("the other thread")
    });
    assert!(other, "another thread took the kernel lock meanwhile");
    assert!(world.kernel.held_here());
    assert_eq!(world.kernel.depth.load(Ordering::Relaxed), 2);
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        without_kernel_lock(&e, || panic!("in the work"))
    }));
    assert!(caught.is_err());
    assert!(world.kernel.held_here(), "taken back after a panic");
    assert_eq!(world.kernel.depth.load(Ordering::Relaxed), 2);
    world.device.lock(world);
    without_kernel_lock(&e, || {
        assert!(world.kernel.held_here(), "kept under the device lock")
    });
    world.device.unlock();
    world.kernel.unlock();
}

/// Each thread has its own TLS values, thread id and last error; the heap serves every thread.
#[test]
fn per_thread_state_stays_per_thread() {
    fn own(e: &mut Engine, a: &[u32]) -> Ret {
        let p = a[0];
        let (get, set) = (e.mem.u32(p), e.mem.u32(p + 4));
        let (id, set_error, get_error) = (e.mem.u32(p + 8), e.mem.u32(p + 12), e.mem.u32(p + 16));
        let me = e.call(id, &[]).eax;
        e.call(set, &args![3u32, me * 100]);
        e.call(set_error, &args![me]);
        for _ in 0..1000 {
            let b = e.mem.alloc(24);
            e.mem.set_u32(b, me);
            std::hint::black_box(e.mem.u32(b));
            e.mem.free(b);
        }
        let ok = e.call(get, &args![3u32]).eax == me * 100 && e.call(get_error, &[]).eax == me;
        Ret {
            eax: u32::from(ok),
            ..Ret::default()
        }
    }
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    e.register(0x0040_2000, own);
    let p = e.mem.alloc(0x20);
    for (k, name) in [
        "TlsGetValue",
        "TlsSetValue",
        "GetCurrentThreadId",
        "SetLastError",
        "GetLastError",
    ]
    .iter()
    .enumerate()
    {
        e.mem.set_u32(p + 4 * k as u32, slot(name));
    }
    let handles = e.mem.alloc(32);
    for k in 0..8 {
        let h = e
            .call(
                slot("CreateThread"),
                &args![0u32, 0u32, 0x0040_2000u32, p, 0u32, 0u32],
            )
            .eax;
        e.mem.set_u32(handles + 4 * k, h);
    }
    e.call(
        slot("WaitForMultipleObjects"),
        &args![8u32, handles, 1u32, 0xffff_ffffu32],
    );
    let code = e.mem.alloc(4);
    for k in 0..8 {
        let h = e.mem.u32(handles + 4 * k);
        e.call(slot("GetExitCodeThread"), &args![h, code]);
        assert_eq!(e.mem.u32(code), 1, "thread {k} kept its own values");
    }
    assert_eq!(e.call(slot("GetCurrentThreadId"), &[]).eax, MAIN_THREAD_ID);
}

/// A thread-local storage index freed and handed out again reads 0 on every thread, as on
/// Windows: a lock-free map keeps each thread's accessor in its own index, so after a map is
/// destroyed the next map that gets the index must not find the old map's freed accessor (the
/// save-load stop of 2026-11-07: main walked the path manager's request map with a freed
/// accessor whose block then held another map).
#[test]
fn a_freed_tls_index_reads_0_on_every_thread_when_handed_out_again() {
    /// A game thread: sets its value at the index (word +0) to 0x7777, signals the event at +4,
    /// waits for the event at +8, then stores what the index reads at +12.
    fn keeper(e: &mut Engine, a: &[u32]) -> Ret {
        let p = a[0];
        let call = |e: &mut Engine, at: u32| e.mem.u32(p + at);
        let (get, set, signal, wait) = (call(e, 16), call(e, 20), call(e, 24), call(e, 28));
        let index = e.mem.u32(p);
        e.call(set, &args![index, 0x7777u32]);
        e.call(signal, &args![e.mem.u32(p + 4)]);
        e.call(wait, &args![e.mem.u32(p + 8), 0xffff_ffffu32]);
        let now = e.call(get, &args![index]).eax;
        e.mem.set_u32(p + 12, now);
        Ret::default()
    }
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    e.register(0x0040_5000, keeper);
    let index = e.call(slot("TlsAlloc"), &[]).eax;
    e.call(slot("TlsSetValue"), &args![index, 0x1234u32]);
    let p = e.mem.alloc(0x20);
    e.mem.set_u32(p, index);
    for (at, mapped) in [(4u32, 0u32), (8, 0)] {
        let event = e
            .call(slot("CreateEventA"), &args![0u32, mapped, 0u32, 0u32])
            .eax;
        e.mem.set_u32(p + at, event);
    }
    for (at, name) in [
        (16u32, "TlsGetValue"),
        (20, "TlsSetValue"),
        (24, "SetEvent"),
        (28, "WaitForSingleObject"),
    ] {
        e.mem.set_u32(p + at, slot(name));
    }
    let h = e
        .call(
            slot("CreateThread"),
            &args![0u32, 0u32, 0x0040_5000u32, p, 0u32, 0u32],
        )
        .eax;
    let set = e.mem.u32(p + 4);
    e.call(slot("WaitForSingleObject"), &args![set, 0xffff_ffffu32]);
    // The map goes and the next one gets the same index.
    e.call(slot("TlsFree"), &args![index]);
    assert_eq!(e.call(slot("TlsAlloc"), &[]).eax, index);
    assert_eq!(e.call(slot("TlsGetValue"), &args![index]).eax, 0, "main");
    e.call(slot("SetEvent"), &args![e.mem.u32(p + 8)]);
    e.call(slot("WaitForSingleObject"), &args![h, 0xffff_ffffu32]);
    assert_eq!(e.mem.u32(p + 12), 0, "the game thread");
    // A value set after the new allocation reads back.
    e.call(slot("TlsSetValue"), &args![index, 0x5678u32]);
    assert_eq!(e.call(slot("TlsGetValue"), &args![index]).eax, 0x5678);
}

/// With real threads the freed-block check still names who allocated and freed a block, and
/// on which game thread: a game thread frees a block main allocated.
#[test]
fn the_freed_block_check_names_the_thread_that_freed_a_block() {
    fn free_it(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.set_check_frame(0x0040_6000, 0);
        e.mem.note_path(&[0x0040_6100, 0x0040_6000]);
        e.mem.free(a[0]);
        Ret::default()
    }
    let (mut e, slot) = engine_with_imports();
    e.mem.enable_freed_check(false);
    start(&mut e).expect("real threads with the block check");
    e.register(0x0040_6000, free_it);
    e.mem.set_check_frame(0x0040_7000, 0);
    let block = e.mem.alloc(0x40);
    let h = e
        .call(
            slot("CreateThread"),
            &args![0u32, 0u32, 0x0040_6000u32, block, 0u32, 0u32],
        )
        .eax;
    e.call(slot("WaitForSingleObject"), &args![h, 0xffff_ffffu32]);
    let info = e
        .mem
        .freed_block_info(block)
        .expect("the block waits, freed");
    assert!(
        info.contains("allocated while 00407000 ran") && info.contains("freed while 00406000"),
        "{info}"
    );
    assert!(
        info.contains("allocated on game thread 1, freed on game thread 2"),
        "{info}"
    );
    // A pointer read from it leads to unmapped memory, named for the block.
    let stale = e.mem.u32(block);
    let stop = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| e.mem.u32(stale)));
    let text = stop
        .err()
        .and_then(|p| p.downcast_ref::<String>().cloned())
        .unwrap_or_default();
    assert!(
        text.contains(&format!("the freed block {block:08x}")),
        "{text}"
    );
}

/// `SuspendThread` parks a running game thread at its next platform call, wait or sleep, and
/// `ResumeThread` lets it go on (the game suspends its task threads to end them at quit).
#[test]
fn a_suspended_thread_parks_until_resumed() {
    /// Counts the word at +4 up, sleeping 0 ms each time, until the word at +8 is set.
    fn counter(e: &mut Engine, a: &[u32]) -> Ret {
        let p = a[0];
        let sleep = e.mem.u32(p);
        while e.mem.u32(p + 8) == 0 {
            let n = e.mem.u32(p + 4);
            e.mem.set_u32(p + 4, n + 1);
            e.call(sleep, &args![0u32]);
        }
        Ret::default()
    }
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    // As the host's first frame: the kernel lock the start took goes back.
    ctx(&e).frame_begins(false);
    e.register(0x0040_8000, counter);
    let p = e.mem.alloc(0x10);
    e.mem.set_u32(p, slot("Sleep"));
    let h = e
        .call(
            slot("CreateThread"),
            &args![0u32, 0u32, 0x0040_8000u32, p, 0u32, 0u32],
        )
        .eax;
    while e.mem.u32(p + 4) < 100 {
        std::thread::yield_now();
    }
    assert_eq!(e.call(slot("SuspendThread"), &args![h]).eax, 0);
    // It parks at its next sleep: wait for that, not for a time.
    let world = ctx(&e).world;
    let since = std::time::Instant::now();
    while world.parked.load(Ordering::SeqCst) == 0 {
        assert!(
            since.elapsed() < Duration::from_secs(10),
            "the thread never parked"
        );
        std::thread::yield_now();
    }
    let parked = e.mem.u32(p + 4);
    std::thread::sleep(Duration::from_millis(30));
    assert_eq!(
        e.mem.u32(p + 4),
        parked,
        "a suspended thread runs no game code"
    );
    assert_eq!(e.call(slot("ResumeThread"), &args![h]).eax, 1);
    while e.mem.u32(p + 4) <= parked {
        std::thread::yield_now();
    }
    e.mem.set_u32(p + 8, 1);
    let wait = slot("WaitForSingleObject");
    assert_eq!(e.call(wait, &args![h, 0xffff_ffffu32]).eax, 0);
}

/// A game thread that stops while it holds a critical section ends the main thread's wait for
/// that section with the stop, instead of leaving it waiting for good.
#[test]
fn a_stop_holding_a_section_ends_mains_wait_for_it() {
    /// Enters the section at +0x40, sets the word at +4, sleeps 30 ms, then calls an address
    /// nothing is registered at (a stop).
    fn holder(e: &mut Engine, a: &[u32]) -> Ret {
        let p = a[0];
        let (enter, sleep) = (e.mem.u32(p + 8), e.mem.u32(p + 12));
        e.call(enter, &args![p + 0x40]);
        e.mem.set_u32(p + 4, 1);
        e.call(sleep, &args![30u32]);
        e.call(0x0040_9990, &[]);
        Ret::default()
    }
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    e.register(0x0040_9000, holder);
    let p = e.mem.alloc(0x80);
    e.mem.set_u32(p + 8, slot("EnterCriticalSection"));
    e.mem.set_u32(p + 12, slot("Sleep"));
    e.call(
        slot("CreateThread"),
        &args![0u32, 0u32, 0x0040_9000u32, p, 0u32, 0u32],
    );
    while e.mem.u32(p + 4) == 0 {
        std::thread::yield_now();
    }
    let enter = slot("EnterCriticalSection");
    let stop = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        e.call(enter, &args![p + 0x40]);
    }));
    let text = stop
        .err()
        .and_then(|p| p.downcast_ref::<String>().cloned())
        .unwrap_or_default();
    assert!(
        text.contains("open function 00409990") && text.contains("in game thread 2"),
        "{text}"
    );
}

/// `NV_LOCK_STATS`' sums: time, count and longest since the last take, then a new start.
#[test]
fn wait_sums_add_up_and_start_again() {
    let s = WaitSum::default();
    s.add(Duration::from_micros(30));
    s.add(Duration::from_micros(500));
    assert_eq!(s.take(), (530, 2, 500));
    assert_eq!(s.take(), (0, 0, 0));
}

/// Fiber-local storage is per thread off the kernel lock, as TLS is: a game thread starts with
/// none of main's values, keeps its own, and an index freed and handed out again reads 0.
#[test]
fn fiber_local_values_are_per_thread() {
    use crate::units::platform::loader::KERNEL32_MODULE;
    /// Stores what the index (+0) reads at +4, sets 0x22, stores what it reads then at +8.
    fn own(e: &mut Engine, a: &[u32]) -> Ret {
        let p = a[0];
        let (index, get, set) = (e.mem.u32(p), e.mem.u32(p + 12), e.mem.u32(p + 16));
        let before = e.call(get, &args![index]).eax;
        e.mem.set_u32(p + 4, before);
        e.call(set, &args![index, 0x22u32]);
        let after = e.call(get, &args![index]).eax;
        e.mem.set_u32(p + 8, after);
        Ret::default()
    }
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    e.register(0x0040_b000, own);
    let names = e.mem.alloc(0x40);
    let proc = |e: &mut Engine, name: &str| {
        e.mem.write(names, name.as_bytes());
        e.mem.set_u8(names + name.len() as u32, 0);
        e.call(slot("GetProcAddress"), &args![KERNEL32_MODULE, names])
            .eax
    };
    let (alloc, get, set, free) = (
        proc(&mut e, "FlsAlloc"),
        proc(&mut e, "FlsGetValue"),
        proc(&mut e, "FlsSetValue"),
        proc(&mut e, "FlsFree"),
    );
    let index = e.call(alloc, &args![0u32]).eax;
    assert_eq!(e.call(set, &args![index, 0x11u32]).eax, 1);
    let p = e.mem.alloc(0x20);
    e.mem.set_u32(p, index);
    e.mem.set_u32(p + 12, get);
    e.mem.set_u32(p + 16, set);
    let h = e
        .call(
            slot("CreateThread"),
            &args![0u32, 0u32, 0x0040_b000u32, p, 0u32, 0u32],
        )
        .eax;
    e.call(slot("WaitForSingleObject"), &args![h, 0xffff_ffffu32]);
    assert_eq!(
        (e.mem.u32(p + 4), e.mem.u32(p + 8)),
        (0, 0x22),
        "the thread's own"
    );
    assert_eq!(e.call(get, &args![index]).eax, 0x11, "main's own");
    e.call(free, &args![index]);
    assert_eq!(
        e.call(set, &args![index, 5u32]).eax,
        0,
        "a freed index takes nothing"
    );
    assert_eq!(e.call(alloc, &args![0u32]).eax, index);
    assert_eq!(e.call(get, &args![index]).eax, 0, "handed out again: 0");
}

/// A thread blocked on one event wakes when that event is set, not when others change (as
/// Windows wakes it; every change woke every waiter before, a storm of wakes and kernel lock
/// takes with the game's task threads, about 12 cores busy in Goodsprings).
#[test]
fn a_waiter_wakes_only_for_its_own_object() {
    /// Waits on the event at +0, then stores 1 at +4.
    fn waits(e: &mut Engine, a: &[u32]) -> Ret {
        let p = a[0];
        let wait = e.mem.u32(p + 8);
        e.call(wait, &args![e.mem.u32(p), 0xffff_ffffu32]);
        e.mem.set_u32(p + 4, 1);
        Ret::default()
    }
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    ctx(&e).frame_begins(false);
    e.register(0x0040_c000, waits);
    let create = slot("CreateEventA");
    let (mine, other) = (
        e.call(create, &args![0u32, 0u32, 0u32, 0u32]).eax,
        e.call(create, &args![0u32, 0u32, 0u32, 0u32]).eax,
    );
    let p = e.mem.alloc(0x10);
    e.mem.set_u32(p, mine);
    e.mem.set_u32(p + 8, slot("WaitForSingleObject"));
    let h = e
        .call(
            slot("CreateThread"),
            &args![0u32, 0u32, 0x0040_c000u32, p, 0u32, 0u32],
        )
        .eax;
    let world = ctx(&e).world;
    let since = std::time::Instant::now();
    // Listed on the kernel lock's path, or queued on the event ([`sync`]).
    let waiting = |world: &World| {
        !guard(&world.waiters).is_empty() || world.sync_object(mine).is_some_and(|o| o.queued() > 0)
    };
    while !waiting(world) {
        assert!(
            since.elapsed() < Duration::from_secs(10),
            "the thread never waited"
        );
        std::thread::yield_now();
    }
    let before = world.wakes.load(Ordering::SeqCst);
    let (set, reset) = (slot("SetEvent"), slot("ResetEvent"));
    for _ in 0..1000 {
        e.call(set, &args![other]);
        e.call(reset, &args![other]);
    }
    std::thread::sleep(Duration::from_millis(20));
    assert_eq!(e.mem.u32(p + 4), 0, "still waiting");
    let woken = world.wakes.load(Ordering::SeqCst) - before;
    assert!(woken <= 2, "woke {woken} times for another event's changes");
    e.call(set, &args![mine]);
    assert_eq!(
        e.call(slot("WaitForSingleObject"), &args![h, 0xffff_ffffu32])
            .eax,
        0
    );
    assert_eq!(e.mem.u32(p + 4), 1);
}

/// The brief watch before a park: a flag set by another thread within it is seen, one never
/// set is not (after about the watch), and a zero timeout does not watch.
#[test]
fn a_wait_watches_briefly_before_it_parks() {
    let flag = std::sync::Arc::new(AtomicBool::new(false));
    let started = std::time::Instant::now();
    assert!(!watch_briefly(&flag, None));
    assert!(started.elapsed() >= wait_spin());
    assert!(!watch_briefly(&flag, Some(Duration::ZERO)));
    let setter = {
        let flag = std::sync::Arc::clone(&flag);
        std::thread::spawn(move || flag.store(true, Ordering::Release))
    };
    // Watched until set, however long the setter takes to start.
    while !watch_briefly(&flag, None) {}
    setter.join().unwrap();
    assert!(watch_briefly(&flag, None));
}

/// A wait that should have ended but timed out (a lost wake) shows as `WAIT_TIMEOUT` after
/// this long in the stress tests below, not as a hang.
const STRESS_TIMEOUT_MS: u32 = 10_000;

/// Lost wakes: 100,000 round trips of two auto-reset events between the main thread and a
/// game thread, every wait with a timeout. Each side sets the other's event and waits for its
/// own, so every round needs both wakes; one lost shows as a timed-out wait.
#[test]
fn event_ping_pong_loses_no_wake() {
    const ROUNDS: u32 = 100_000;
    /// The block at `a[0]`: +0 ping, +4 pong, +8 `WaitForSingleObject`, +0xc `SetEvent`;
    /// it writes +0x10 rounds done and +0x14 timed-out waits.
    fn pong(e: &mut Engine, a: &[u32]) -> Ret {
        let p = a[0];
        let (ping, pong) = (e.mem.u32(p), e.mem.u32(p + 4));
        let (wait, set) = (e.mem.u32(p + 8), e.mem.u32(p + 0xc));
        let mut done = 0;
        for _ in 0..ROUNDS {
            if e.call(wait, &args![ping, STRESS_TIMEOUT_MS]).eax != 0 {
                e.mem.set_u32(p + 0x14, 1);
                break;
            }
            done += 1;
            e.call(set, &args![pong]);
        }
        e.mem.set_u32(p + 0x10, done);
        Ret::default()
    }
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    ctx(&e).frame_begins(false);
    e.register(0x0040_d000, pong);
    let create = slot("CreateEventA");
    // Auto-reset, not set.
    let ping = e.call(create, &args![0u32, 0u32, 0u32, 0u32]).eax;
    let pong_event = e.call(create, &args![0u32, 0u32, 0u32, 0u32]).eax;
    let (wait, set) = (slot("WaitForSingleObject"), slot("SetEvent"));
    let p = e.mem.alloc(0x20);
    for (at, word) in [(0, ping), (4, pong_event), (8, wait), (0xc, set)] {
        e.mem.set_u32(p + at, word);
    }
    let h = e
        .call(
            slot("CreateThread"),
            &args![0u32, 0u32, 0x0040_d000u32, p, 0u32, 0u32],
        )
        .eax;
    let world = ctx(&e).world;
    let before = world.wakes.load(Ordering::SeqCst);
    for round in 0..ROUNDS {
        e.call(set, &args![ping]);
        let got = e.call(wait, &args![pong_event, STRESS_TIMEOUT_MS]).eax;
        assert_eq!(got, 0, "round {round}: no pong (a lost wake)");
    }
    assert_eq!(e.call(wait, &args![h, STRESS_TIMEOUT_MS]).eax, 0);
    assert_eq!(e.mem.u32(p + 0x14), 0, "the game thread's wait timed out");
    assert_eq!(e.mem.u32(p + 0x10), ROUNDS);
    // The waits blocked (parked and were woken), so the wakes were exercised.
    let blocked = world.wakes.load(Ordering::SeqCst) - before;
    eprintln!("event ping-pong: {blocked} waits blocked in {ROUNDS} rounds");
    assert!(
        blocked > u64::from(ROUNDS) / 10,
        "only {blocked} waits blocked"
    );
}

/// Four game threads taking units from one semaphore, each wait with the block's timeout
/// (`STRESS_TIMEOUT_MS` or a short one to retry). The block at `a[0]`: +0 the semaphore, +4
/// `WaitForSingleObject`, +8 `InterlockedIncrement`, +0xc the timeout, +0x10 the units it
/// takes, +0x14 the shared count of units taken; it writes +0x18 its long waits timed out
/// and +0x1c its short ones.
fn semaphore_taker(e: &mut Engine, a: &[u32]) -> Ret {
    let p = a[0];
    let (sem, wait, increment) = (e.mem.u32(p), e.mem.u32(p + 4), e.mem.u32(p + 8));
    let (timeout, quota, count) = (e.mem.u32(p + 0xc), e.mem.u32(p + 0x10), e.mem.u32(p + 0x14));
    let (mut taken, mut short) = (0, 0);
    while taken < quota {
        if e.call(wait, &args![sem, timeout]).eax == 0 {
            taken += 1;
            e.call(increment, &args![count]);
        } else if timeout < STRESS_TIMEOUT_MS {
            short += 1;
        } else {
            e.mem.set_u32(p + 0x18, 1);
            break;
        }
    }
    e.mem.set_u32(p + 0x1c, short);
    Ret::default()
}

/// Starts four [`semaphore_taker`]s on a new semaphore, `quota` units each, with `timeouts`;
/// answers the semaphore, the shared count's address, the threads' blocks and handles.
fn semaphore_takers(
    e: &mut Engine,
    slot: &impl Fn(&str) -> u32,
    quota: u32,
    timeouts: [u32; 4],
) -> (u32, u32, Vec<(u32, u32)>) {
    e.register(0x0040_e000, semaphore_taker);
    let sem = e
        .call(
            slot("CreateSemaphoreA"),
            &args![0u32, 0u32, 0x7fff_ffffu32, 0u32],
        )
        .eax;
    let count = e.mem.alloc(4);
    let threads = timeouts
        .iter()
        .map(|&timeout| {
            let p = e.mem.alloc(0x20);
            let words = [
                sem,
                slot("WaitForSingleObject"),
                slot("InterlockedIncrement"),
                timeout,
                quota,
                count,
            ];
            for (i, word) in words.into_iter().enumerate() {
                e.mem.set_u32(p + 4 * i as u32, word);
            }
            let h = e
                .call(
                    slot("CreateThread"),
                    &args![0u32, 0u32, 0x0040_e000u32, p, 0u32, 0u32],
                )
                .eax;
            (p, h)
        })
        .collect();
    (sem, count, threads)
}

/// The shared count at `a`, as the other threads left it.
fn shared_count(e: &Engine, a: u32) -> u32 {
    e.mem
        .atomic_u32(a)
        .expect("an aligned word")
        .load(Ordering::SeqCst)
}

/// Lost wakes with several waiters: the main thread releases one or two units at a time to
/// four game threads waiting on one semaphore, and each time waits until they are taken. A
/// release that wakes nobody leaves its unit untaken (and a waiter's long wait times out).
#[test]
fn a_semaphore_with_several_waiters_loses_no_wake() {
    const EACH: u32 = 5_000;
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    ctx(&e).frame_begins(false);
    let (sem, count, threads) = semaphore_takers(&mut e, &slot, EACH, [STRESS_TIMEOUT_MS; 4]);
    let release = slot("ReleaseSemaphore");
    let mut released = 0;
    while released < 4 * EACH {
        let units = (if released % 3 == 0 { 2 } else { 1 }).min(4 * EACH - released);
        e.call(release, &args![sem, units, 0u32]);
        released += units;
        let since = std::time::Instant::now();
        while shared_count(&e, count) < released {
            assert!(
                since.elapsed() < Duration::from_millis(STRESS_TIMEOUT_MS.into()),
                "unit {released} never taken (a lost wake)"
            );
            std::thread::yield_now();
        }
    }
    let wait = slot("WaitForSingleObject");
    for (p, h) in threads {
        assert_eq!(e.call(wait, &args![h, STRESS_TIMEOUT_MS]).eax, 0);
        assert_eq!(e.mem.u32(p + 0x18), 0, "a long wait timed out");
    }
    assert_eq!(shared_count(&e, count), 4 * EACH);
    assert_eq!(
        e.call(wait, &args![sem, 0u32]).eax,
        0x102,
        "a unit left over"
    );
}

/// Set by [`busy_under_the_lock`] once it runs (under the kernel lock).
static BUSY_STARTED: AtomicBool = AtomicBool::new(false);
/// The two holder tests one at a time (they share the flag above and the hitch log's holder slots).
static HOLDER_TESTS: Mutex<()> = Mutex::new(());

/// A platform function that works 250 ms under the kernel lock (the holder test's stand-in for a long call).
fn busy_under_the_lock(_: &mut Engine, _: &[u32]) -> Ret {
    BUSY_STARTED.store(true, Ordering::SeqCst);
    let t = std::time::Instant::now();
    let mut x = 0u64;
    while t.elapsed() < Duration::from_millis(250) {
        x = std::hint::black_box(x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1));
    }
    Ret::default()
}

/// Set by the holder tests once main's own locked call is done: until then their game thread takes the kernel
/// lock no more (its exit would take it while main still waits, a second hold) and stays alive (main reads its
/// processor clock after the wait).
static MAIN_DONE: AtomicBool = AtomicBool::new(false);

/// The holder test's game thread: calls the platform function whose slot is its parameter, then (without the
/// lock) waits for main to have had its turn before it ends.
fn calls_the_busy_function(e: &mut Engine, a: &[u32]) -> Ret {
    e.call(a[0], &args![0u32]);
    while !MAIN_DONE.load(Ordering::SeqCst) {
        std::thread::yield_now();
    }
    Ret::default()
}

/// Main's wait for the kernel lock names its holder: the game thread, the platform function it held the lock
/// in (by its import name), main's wait, and (where the system tells it) that the holder was working: its
/// processor time over the measured part of the wait is most of it.
#[test]
fn main_s_long_wait_for_the_kernel_lock_names_the_holder() {
    let _one = guard(&HOLDER_TESTS);
    let (mut e, slot) = engine_with_imports();
    let busy = slot("D3DPERF_SetOptions");
    e.register(busy, busy_under_the_lock);
    e.register(0x0040_f000, calls_the_busy_function);
    start(&mut e).expect("real threads on");
    ctx(&e).frame_begins(false);
    BUSY_STARTED.store(false, Ordering::SeqCst);
    MAIN_DONE.store(false, Ordering::SeqCst);
    let h = e
        .call(
            slot("CreateThread"),
            &args![0u32, 0u32, 0x0040_f000u32, busy, 0u32, 0u32],
        )
        .eax;
    while !BUSY_STARTED.load(Ordering::SeqCst) {
        std::thread::yield_now();
    }
    let _ = crate::hitch::take_lock_holder(e.kernel.id());
    // A plain locked call: it waits for the busy thread's hold.
    e.call(slot("GetDoubleClickTime"), &args![]);
    MAIN_DONE.store(true, Ordering::SeqCst);
    let held = crate::hitch::take_lock_holder(e.kernel.id()).expect("a named holder");
    assert_eq!(held.call_name, "D3DPERF_SetOptions");
    assert_eq!(held.handoffs, 0, "one long hold: {held:?}");
    assert!(held.site.is_empty(), "in a platform call: {held:?}");
    assert_eq!(held.call, busy);
    assert_eq!(held.start, 0x0040_f000);
    assert_ne!(held.thread, 0, "a game thread, not main or the host");
    assert!(held.wait_ns >= 100_000_000, "{held:?}");
    assert!(held.measured_ns <= held.wait_ns, "{held:?}");
    if cfg!(any(windows, target_os = "linux")) {
        let cpu = held.cpu_ns.expect("the holder's processor time");
        assert!(
            cpu * 2 >= held.measured_ns,
            "working, not off the processor: {held:?}"
        );
    }
    assert_eq!(
        e.call(slot("WaitForSingleObject"), &args![h, STRESS_TIMEOUT_MS])
            .eax,
        0
    );
}

/// A platform function that gives the kernel lock back part way (as a decode outside the lock does), then works
/// 250 ms under it again.
fn busy_after_a_give_back(e: &mut Engine, a: &[u32]) -> Ret {
    without_kernel_lock(e, || ());
    busy_under_the_lock(e, a)
}

/// A holder that gave the kernel lock back and took it again inside its platform call is still named by that
/// call (not "outside a platform call") when main waits for it afterwards.
#[test]
fn a_holder_that_gave_the_lock_back_part_way_is_named_by_its_call() {
    let _one = guard(&HOLDER_TESTS);
    let (mut e, slot) = engine_with_imports();
    let busy = slot("D3DPERF_SetOptions");
    e.register(busy, busy_after_a_give_back);
    e.register(0x0040_f000, calls_the_busy_function);
    start(&mut e).expect("real threads on");
    ctx(&e).frame_begins(false);
    BUSY_STARTED.store(false, Ordering::SeqCst);
    MAIN_DONE.store(false, Ordering::SeqCst);
    let h = e
        .call(
            slot("CreateThread"),
            &args![0u32, 0u32, 0x0040_f000u32, busy, 0u32, 0u32],
        )
        .eax;
    while !BUSY_STARTED.load(Ordering::SeqCst) {
        std::thread::yield_now();
    }
    let _ = crate::hitch::take_lock_holder(e.kernel.id());
    e.call(slot("GetDoubleClickTime"), &args![]);
    MAIN_DONE.store(true, Ordering::SeqCst);
    let held = crate::hitch::take_lock_holder(e.kernel.id()).expect("a named holder");
    assert_eq!(held.call_name, "D3DPERF_SetOptions", "{held:?}");
    assert_eq!(held.call, busy);
    assert!(held.site.is_empty(), "in a platform call: {held:?}");
    assert_eq!(held.start, 0x0040_f000);
    assert_eq!(
        e.call(slot("WaitForSingleObject"), &args![h, STRESS_TIMEOUT_MS])
            .eax,
        0
    );
}

/// How long the section test's owner keeps working once main waits for the section.
const SECTION_HOLD: Duration = Duration::from_millis(250);

/// The section test's busy platform function, called with the section: works under the kernel lock until main
/// is counted among the section's waiters (its word at +4, which main's wait raises only once it has started
/// timing and read this thread's processor clock), then works on for [`SECTION_HOLD`] and until at least three
/// quarters of that stretch was on the processor (where the system tells it; the clock the hitch log reads).
/// So main waits that long, with its owner working, however late main came to the section or how busy the
/// machine is: no race against a fixed stretch.
fn busy_until_main_waits(e: &mut Engine, a: &[u32]) -> Ret {
    BUSY_STARTED.store(true, Ordering::SeqCst);
    let (run, me) = (ctx(e).world.run, ctx(e).id);
    let waiters = e.mem.atomic_u32(a[0] + 4).expect("the section's own words");
    let limit = Duration::from_millis(STRESS_TIMEOUT_MS.into());
    let t = std::time::Instant::now();
    let mut x = 0u64;
    let mut work = || {
        for _ in 0..1000 {
            x = std::hint::black_box(x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1));
        }
    };
    while waiters.load(Ordering::SeqCst) == 0 {
        assert!(t.elapsed() < limit, "main never waited for the section");
        work();
    }
    let (from, cpu_from) = (
        std::time::Instant::now(),
        crate::thread_cpu::cpu_ns(run, me),
    );
    loop {
        work();
        let held = from.elapsed();
        let worked = cpu_from
            .zip(crate::thread_cpu::cpu_ns(run, me))
            .map(|(before, now)| now.saturating_sub(before));
        let working = worked.map_or(true, |cpu| u128::from(cpu) * 4 >= held.as_nanos() * 3);
        // Past the limit it stops anyway: the test's assertions then say what was missing.
        if (held >= SECTION_HOLD && working) || t.elapsed() >= limit {
            break;
        }
    }
    Ret::default()
}

/// The section test's game thread: enters the section at `p[0]` (`EnterCriticalSection` at `p[1]`), calls the
/// busy platform function at `p[2]` with it while holding it, and leaves (`LeaveCriticalSection` at `p[3]`);
/// then (without the lock) it waits for main to have had its turn before it ends: main reads the owner's
/// processor time after its wait, and an ended thread's clock is gone on Linux (its `/proc` task with it).
fn holds_a_section_in_the_busy_function(e: &mut Engine, a: &[u32]) -> Ret {
    let p = a[0];
    let (section, enter, busy, leave) = (
        e.mem.u32(p),
        e.mem.u32(p + 4),
        e.mem.u32(p + 8),
        e.mem.u32(p + 0xc),
    );
    e.call(enter, &args![section]);
    e.call(busy, &args![section]);
    e.call(leave, &args![section]);
    while !MAIN_DONE.load(Ordering::SeqCst) {
        std::thread::yield_now();
    }
    Ret::default()
}

/// Main's wait for a game critical section names its owner: the section, the game thread, the platform
/// function it was in while holding the section, and (where the system tells it) that it was working.
/// Handshakes, no race against a clock: the owner holds the section until main waits for it, and lives until
/// main has read its processor time.
#[test]
fn main_s_long_wait_for_a_section_names_its_owner() {
    let _one = guard(&HOLDER_TESTS);
    let (mut e, slot) = engine_with_imports();
    let busy = slot("D3DPERF_SetOptions");
    e.register(busy, busy_until_main_waits);
    e.register(0x0040_f100, holds_a_section_in_the_busy_function);
    start(&mut e).expect("real threads on");
    ctx(&e).frame_begins(false);
    let section = e.mem.alloc(0x18);
    e.call(slot("InitializeCriticalSection"), &args![section]);
    let p = e.mem.alloc(0x10);
    for (i, word) in [
        section,
        slot("EnterCriticalSection"),
        busy,
        slot("LeaveCriticalSection"),
    ]
    .into_iter()
    .enumerate()
    {
        e.mem.set_u32(p + 4 * i as u32, word);
    }
    BUSY_STARTED.store(false, Ordering::SeqCst);
    MAIN_DONE.store(false, Ordering::SeqCst);
    let h = e
        .call(
            slot("CreateThread"),
            &args![0u32, 0u32, 0x0040_f100u32, p, 0u32, 0u32],
        )
        .eax;
    while !BUSY_STARTED.load(Ordering::SeqCst) {
        std::thread::yield_now();
    }
    let _ = crate::hitch::take_section_holder(e.kernel.id());
    e.call(slot("EnterCriticalSection"), &args![section]);
    e.call(slot("LeaveCriticalSection"), &args![section]);
    MAIN_DONE.store(true, Ordering::SeqCst);
    let owned = crate::hitch::take_section_holder(e.kernel.id()).expect("a named owner");
    assert_eq!(owned.section, section);
    assert_eq!(owned.call_name, "D3DPERF_SetOptions");
    assert_eq!(owned.start, 0x0040_f100);
    assert_ne!(owned.thread, 0);
    assert!(owned.wait_ns >= 100_000_000, "{owned:?}");
    if cfg!(any(windows, target_os = "linux")) {
        let cpu = owned.cpu_ns.expect("the owner's processor time");
        assert!(cpu * 2 >= owned.wait_ns, "working: {owned:?}");
    }
    assert_eq!(
        e.call(slot("WaitForSingleObject"), &args![h, STRESS_TIMEOUT_MS])
            .eax,
        0
    );
}

/// What [`calls_back_game_code`] saw in its work: 1 the kernel lock still held, 2 given back.
static HELD_IN_CALLBACK: AtomicU32 = AtomicU32::new(0);
static OUTER_SLOT: AtomicU32 = AtomicU32::new(0);

/// A platform function that runs game code of its own through [`without_kernel_lock_mut_if_outermost`] (as
/// DirectShow's `Render` runs the game's stream reader).
fn calls_back_game_code(e: &mut Engine, _: &[u32]) -> Ret {
    let w = ctx(e).world;
    let held = without_kernel_lock_mut_if_outermost(e, |_| w.kernel.held_here());
    HELD_IN_CALLBACK.store(if held { 1 } else { 2 }, Ordering::SeqCst);
    assert!(w.kernel.held_here(), "taken back after the work");
    Ret::default()
}

/// A platform function that calls the one at `OUTER_SLOT` inside its own hold.
fn calls_the_callback_nested(e: &mut Engine, _: &[u32]) -> Ret {
    let slot = OUTER_SLOT.load(Ordering::SeqCst);
    e.call(slot, &args![0u32]);
    Ret::default()
}

/// The engine-taking form gives the kernel lock back for an outermost call's work and keeps it in a nested one.
#[test]
fn game_code_called_back_runs_without_the_kernel_lock_only_when_outermost() {
    let (mut e, slot) = engine_with_imports();
    let outer = slot("D3DPERF_SetOptions");
    let nested = slot("GetDoubleClickTime");
    OUTER_SLOT.store(outer, Ordering::SeqCst);
    e.register(outer, calls_back_game_code);
    e.register(nested, calls_the_callback_nested);
    start(&mut e).expect("real threads on");
    end_start_hold_for_tests(&e);
    e.call(outer, &args![0u32]);
    assert_eq!(
        HELD_IN_CALLBACK.load(Ordering::SeqCst),
        2,
        "given back when outermost"
    );
    e.call(nested, &args![]);
    assert_eq!(
        HELD_IN_CALLBACK.load(Ordering::SeqCst),
        1,
        "kept when nested"
    );
}

/// What [`records_the_hold`] saw inside its work: 1 the kernel lock still held, 2 given back.
static HELD_IN_WORK: AtomicU32 = AtomicU32::new(0);

/// A platform function whose work runs through [`without_kernel_lock_if_outermost`] (as `ReadFile`'s disk read).
fn records_the_hold(e: &mut Engine, _: &[u32]) -> Ret {
    let w = ctx(e).world;
    let held = without_kernel_lock_if_outermost(e, || w.kernel.held_here());
    HELD_IN_WORK.store(if held { 1 } else { 2 }, Ordering::SeqCst);
    assert!(w.kernel.held_here(), "taken back after the work");
    Ret::default()
}

/// A platform function that calls the one at `RECORDS_SLOT` inside its own hold.
fn calls_it_nested(e: &mut Engine, _: &[u32]) -> Ret {
    let slot = RECORDS_SLOT.load(Ordering::SeqCst);
    e.call(slot, &args![0u32]);
    Ret::default()
}

static RECORDS_SLOT: AtomicU32 = AtomicU32::new(0);

/// A platform function the game called directly gives the kernel lock back for its work (other threads'
/// platform calls go on meanwhile) and has it again after; one called inside another platform function's hold
/// keeps it, since the outer one may be part way through changing platform state.
#[test]
fn work_outside_the_kernel_lock_only_in_an_outermost_call() {
    let (mut e, slot) = engine_with_imports();
    let records = slot("D3DPERF_SetOptions");
    let nested = slot("GetDoubleClickTime");
    RECORDS_SLOT.store(records, Ordering::SeqCst);
    e.register(records, records_the_hold);
    e.register(nested, calls_it_nested);
    start(&mut e).expect("real threads on");
    end_start_hold_for_tests(&e);
    e.call(records, &args![0u32]);
    assert_eq!(
        HELD_IN_WORK.load(Ordering::SeqCst),
        2,
        "given back when outermost"
    );
    e.call(nested, &args![]);
    assert_eq!(HELD_IN_WORK.load(Ordering::SeqCst), 1, "kept when nested");
}

/// The next test's other thread and platform functions: the slots, and the steps the threads hand over.
static ERROR_99_SLOT: AtomicU32 = AtomicU32::new(0);
static GET_ERROR_SLOT: AtomicU32 = AtomicU32::new(0);
static OTHER_GO: AtomicU32 = AtomicU32::new(0);
static OTHER_DONE: AtomicU32 = AtomicU32::new(0);
static SEEN_IN_WINDOW: AtomicU32 = AtomicU32::new(0);

/// A platform function that leaves the last-error code 99 in the kernel table.
fn leaves_error_99(e: &mut Engine, _: &[u32]) -> Ret {
    e.kernel.last_error = 99;
    Ret::default()
}

/// The other game thread: once told, makes that platform call, then says so.
fn other_thread_errs(e: &mut Engine, _: &[u32]) -> Ret {
    while OTHER_GO.load(Ordering::SeqCst) == 0 {
        std::thread::yield_now();
    }
    e.call(ERROR_99_SLOT.load(Ordering::SeqCst), &args![]);
    OTHER_DONE.store(1, Ordering::SeqCst);
    Ret::default()
}

/// A platform function that sets its own last-error code (7), then runs game code with the kernel lock given
/// back: that code reads its thread's code (`GetLastError`), and lets the other thread leave 99 in the table.
fn errs_then_gives_back(e: &mut Engine, _: &[u32]) -> Ret {
    e.kernel.last_error = 7;
    without_kernel_lock_mut_if_outermost(e, |e| {
        let seen = e.call(GET_ERROR_SLOT.load(Ordering::SeqCst), &args![]).eax;
        SEEN_IN_WINDOW.store(seen, Ordering::SeqCst);
        OTHER_GO.store(1, Ordering::SeqCst);
        while OTHER_DONE.load(Ordering::SeqCst) == 0 {
            std::thread::yield_now();
        }
    });
    Ret::default()
}

/// While a platform function runs game code with the kernel lock given back, another thread's platform call
/// leaves its own last-error code in the kernel table; the first thread still reads its own afterwards (and its
/// game code in the window read it too), as on Windows, where the code is each thread's.
#[test]
fn a_thread_keeps_its_last_error_across_the_lock_given_back() {
    let (mut e, slot) = engine_with_imports();
    let outer = slot("D3DPERF_SetOptions");
    ERROR_99_SLOT.store(slot("GetDoubleClickTime"), Ordering::SeqCst);
    GET_ERROR_SLOT.store(slot("GetLastError"), Ordering::SeqCst);
    e.register(outer, errs_then_gives_back);
    e.register(slot("GetDoubleClickTime"), leaves_error_99);
    e.register(0x0040_2000, other_thread_errs);
    start(&mut e).expect("real threads on");
    end_start_hold_for_tests(&e);
    e.call(
        slot("CreateThread"),
        &args![0u32, 0u32, 0x0040_2000u32, 0u32, 0u32, 0u32],
    );
    e.call(outer, &args![0u32]);
    assert_eq!(OTHER_DONE.load(Ordering::SeqCst), 1, "the other thread ran");
    assert_eq!(
        SEEN_IN_WINDOW.load(Ordering::SeqCst),
        7,
        "read in the window"
    );
    assert_eq!(
        e.call(slot("GetLastError"), &args![]).eax,
        7,
        "its own code after"
    );
}

/// The next test's other thread, its platform call, and the steps the threads hand over.
static SLEEP_ERROR_SLOT: AtomicU32 = AtomicU32::new(0);
static SLEEP_GO: AtomicU32 = AtomicU32::new(0);
static SLEEP_DONE: AtomicU32 = AtomicU32::new(0);

/// The other game thread of the next test: once told, makes a platform call that leaves 99 in the table.
fn other_thread_errs_while_slept(e: &mut Engine, _: &[u32]) -> Ret {
    while SLEEP_GO.load(Ordering::SeqCst) == 0 {
        std::thread::yield_now();
    }
    e.call(SLEEP_ERROR_SLOT.load(Ordering::SeqCst), &args![]);
    SLEEP_DONE.store(1, Ordering::SeqCst);
    Ret::default()
}

/// A platform function that sets its own last-error code (7), then sleeps through the thread host (which gives
/// the kernel lock back, as `ov_read`'s game thread does while its decoder works) until the other thread has left
/// 99 in the table.
fn errs_then_sleeps(e: &mut Engine, _: &[u32]) -> Ret {
    e.kernel.last_error = 7;
    SLEEP_GO.store(1, Ordering::SeqCst);
    while SLEEP_DONE.load(Ordering::SeqCst) == 0 {
        crate::thread_host::host_for(e).sleep(e, 1, crate::units::platform::signalled);
    }
    Ret::default()
}

/// A sleep (and so a wait) inside a platform function gives the kernel lock back; the thread still reads its own
/// last-error code after it, whatever another thread's platform call left in the table meanwhile.
#[test]
fn a_thread_keeps_its_last_error_across_a_sleep_under_the_lock() {
    let (mut e, slot) = engine_with_imports();
    let outer = slot("D3DPERF_SetOptions");
    SLEEP_ERROR_SLOT.store(slot("GetDoubleClickTime"), Ordering::SeqCst);
    e.register(outer, errs_then_sleeps);
    e.register(slot("GetDoubleClickTime"), leaves_error_99);
    e.register(0x0040_2100, other_thread_errs_while_slept);
    start(&mut e).expect("real threads on");
    end_start_hold_for_tests(&e);
    e.call(
        slot("CreateThread"),
        &args![0u32, 0u32, 0x0040_2100u32, 0u32, 0u32, 0u32],
    );
    e.call(outer, &args![0u32]);
    assert_eq!(SLEEP_DONE.load(Ordering::SeqCst), 1, "the other thread ran");
    assert_eq!(
        e.call(slot("GetLastError"), &args![]).eax,
        7,
        "its own code after the sleep"
    );
}

/// The next test's platform call that leaves 99.
static OBJECT_ERROR_SLOT: AtomicU32 = AtomicU32::new(0);

/// The other game thread of the next test: once main is listed as waiting (on this thread's handle), makes a
/// platform call that leaves 99 in the table, then ends (which wakes main).
fn other_thread_errs_while_main_waits(e: &mut Engine, _: &[u32]) -> Ret {
    let w = ctx(e).world;
    while w.waiters_n.load(Ordering::SeqCst) == 0 {
        std::thread::yield_now();
    }
    e.call(OBJECT_ERROR_SLOT.load(Ordering::SeqCst), &args![]);
    Ret::default()
}

/// `WaitForSingleObject` on a kernel object (a thread's handle) gives the kernel lock back while it waits; the
/// caller still reads its own last-error code after, whatever another thread's platform call left in the table.
#[test]
fn a_thread_keeps_its_last_error_across_a_wait_on_an_object() {
    let (mut e, slot) = engine_with_imports();
    OBJECT_ERROR_SLOT.store(slot("GetDoubleClickTime"), Ordering::SeqCst);
    e.register(slot("GetDoubleClickTime"), leaves_error_99);
    e.register(0x0040_2200, other_thread_errs_while_main_waits);
    start(&mut e).expect("real threads on");
    end_start_hold_for_tests(&e);
    let thread = e
        .call(
            slot("CreateThread"),
            &args![0u32, 0u32, 0x0040_2200u32, 0u32, 0u32, 0u32],
        )
        .eax;
    e.call(slot("SetLastError"), &args![7u32]);
    let waited = e
        .call(slot("WaitForSingleObject"), &args![thread, 5000u32])
        .eax;
    assert_eq!(waited, 0, "the thread ended");
    assert_eq!(
        e.call(slot("GetLastError"), &args![]).eax,
        7,
        "its own code after the wait"
    );
}

/// The next test's slots and the steps the threads hand over.
static SECTION_ERROR_SLOT: AtomicU32 = AtomicU32::new(0);
static SECTION_ENTER_SLOT: AtomicU32 = AtomicU32::new(0);
static SECTION_LEAVE_SLOT: AtomicU32 = AtomicU32::new(0);
static SECTION_OWNED: AtomicU32 = AtomicU32::new(0);

/// The other game thread of the next test: takes the section (its address is the parameter), and once main
/// waits for it makes a platform call that leaves 99 in the table, then leaves the section.
fn other_thread_holds_the_section(e: &mut Engine, a: &[u32]) -> Ret {
    let section = a[0];
    e.call(SECTION_ENTER_SLOT.load(Ordering::SeqCst), &args![section]);
    SECTION_OWNED.store(1, Ordering::SeqCst);
    while e.mem.u32(section + 4) == 0 {
        std::thread::yield_now();
    }
    e.call(SECTION_ERROR_SLOT.load(Ordering::SeqCst), &args![]);
    e.call(SECTION_LEAVE_SLOT.load(Ordering::SeqCst), &args![section]);
    Ret::default()
}

/// A platform function that sets its own last-error code (7), then enters the section (another thread holds it:
/// the wait gives the kernel lock back) and leaves it.
fn errs_then_enters(e: &mut Engine, a: &[u32]) -> Ret {
    e.kernel.last_error = 7;
    e.call(SECTION_ENTER_SLOT.load(Ordering::SeqCst), &args![a[0]]);
    e.call(SECTION_LEAVE_SLOT.load(Ordering::SeqCst), &args![a[0]]);
    Ret::default()
}

/// `EnterCriticalSection` inside a platform function, on a section another thread holds, waits with the kernel
/// lock given back; the caller still reads its own last-error code after.
#[test]
fn a_thread_keeps_its_last_error_across_a_wait_for_a_section() {
    let (mut e, slot) = engine_with_imports();
    let outer = slot("D3DPERF_SetOptions");
    SECTION_ERROR_SLOT.store(slot("GetDoubleClickTime"), Ordering::SeqCst);
    SECTION_ENTER_SLOT.store(slot("EnterCriticalSection"), Ordering::SeqCst);
    SECTION_LEAVE_SLOT.store(slot("LeaveCriticalSection"), Ordering::SeqCst);
    e.register(outer, errs_then_enters);
    e.register(slot("GetDoubleClickTime"), leaves_error_99);
    e.register(0x0040_2300, other_thread_holds_the_section);
    start(&mut e).expect("real threads on");
    end_start_hold_for_tests(&e);
    let section = e.mem.alloc(0x18);
    e.call(slot("InitializeCriticalSection"), &args![section]);
    e.call(
        slot("CreateThread"),
        &args![0u32, 0u32, 0x0040_2300u32, section, 0u32, 0u32],
    );
    while SECTION_OWNED.load(Ordering::SeqCst) == 0 {
        std::thread::yield_now();
    }
    e.call(outer, &args![section]);
    assert_eq!(
        e.call(slot("GetLastError"), &args![]).eax,
        7,
        "its own code after the section wait"
    );
}

/// Timed waits racing releases: four game threads retry 1-3 ms waits on one semaphore while
/// the main thread releases 20,000 units one at a time without waiting. Each unit is taken
/// once: none lost to a wait timing out as it is released, none taken twice.
#[test]
fn timed_waits_racing_releases_take_each_unit_once() {
    const EACH: u32 = 5_000;
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    ctx(&e).frame_begins(false);
    let (sem, count, threads) = semaphore_takers(&mut e, &slot, EACH, [1, 1, 2, 3]);
    let release = slot("ReleaseSemaphore");
    for i in 0..4 * EACH {
        e.call(release, &args![sem, 1u32, 0u32]);
        if i % 64 == 0 {
            std::thread::yield_now();
        }
    }
    let wait = slot("WaitForSingleObject");
    let mut short = 0;
    for (p, h) in threads {
        assert_eq!(
            e.call(wait, &args![h, STRESS_TIMEOUT_MS]).eax,
            0,
            "a thread ended"
        );
        short += e.mem.u32(p + 0x1c);
    }
    assert_eq!(shared_count(&e, count), 4 * EACH);
    assert_eq!(
        e.call(wait, &args![sem, 0u32]).eax,
        0x102,
        "a unit left over"
    );
    eprintln!("timed waits racing releases: {short} short waits timed out");
}

/// Takes units of the semaphore at +0 with `WaitForSingleObject(.., 0)` (at +4) until the word
/// at +0xc is set, counting them at +8 (`InterlockedIncrement` at +0x10).
fn racing_taker(e: &mut Engine, a: &[u32]) -> Ret {
    let p = a[0];
    let (sem, wait, increment) = (e.mem.u32(p), e.mem.u32(p + 4), e.mem.u32(p + 0x10));
    while e.mem.u32(p + 0xc) == 0 {
        if e.call(wait, &args![sem, 0u32]).eax == 0 {
            e.call(increment, &args![p + 8]);
        }
    }
    Ret::default()
}

/// Waits on the event at +0 for good (a live thread's handle for the tests below).
fn waits_for_good(e: &mut Engine, a: &[u32]) -> Ret {
    let p = a[0];
    e.call(e.mem.u32(p + 4), &args![e.mem.u32(p), 0xffff_ffffu32]);
    Ret::default()
}

/// A live game thread (waiting on a new event): its handle and the event that ends it.
fn live_thread(e: &mut Engine, slot: &impl Fn(&str) -> u32) -> (u32, u32) {
    e.register(0x0041_1000, waits_for_good);
    let end = e
        .call(slot("CreateEventA"), &args![0u32, 0u32, 0u32, 0u32])
        .eax;
    let p = e.mem.alloc(8);
    e.mem.set_u32(p, end);
    e.mem.set_u32(p + 4, slot("WaitForSingleObject"));
    let h = e
        .call(
            slot("CreateThread"),
            &args![0u32, 0u32, 0x0041_1000u32, p, 0u32, 0u32],
        )
        .eax;
    (h, end)
}

/// A wait for any of a semaphore and a live thread's handle (the kernel lock's path) against
/// threads taking the semaphore off the kernel lock: each unit is taken once, by one of them
/// (a wait that answered for a unit another thread took would count it twice).
#[test]
fn a_mixed_wait_for_any_takes_only_units_it_got() {
    const UNITS: u32 = 20_000;
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    ctx(&e).frame_begins(false);
    e.register(0x0041_0000, racing_taker);
    let sem = e
        .call(
            slot("CreateSemaphoreA"),
            &args![0u32, 0u32, 0x7fff_ffffu32, 0u32],
        )
        .eax;
    let p = e.mem.alloc(0x14);
    for (at, word) in [
        (0, sem),
        (4, slot("WaitForSingleObject")),
        (0x10, slot("InterlockedIncrement")),
    ] {
        e.mem.set_u32(p + at, word);
    }
    let takers: Vec<u32> = (0..2)
        .map(|_| {
            e.call(
                slot("CreateThread"),
                &args![0u32, 0u32, 0x0041_0000u32, p, 0u32, 0u32],
            )
            .eax
        })
        .collect();
    let (thread, end) = live_thread(&mut e, &slot);
    let list = e.mem.alloc(8);
    e.mem.set_u32(list, sem);
    e.mem.set_u32(list + 4, thread);
    let (release, multiple) = (slot("ReleaseSemaphore"), slot("WaitForMultipleObjects"));
    let mut mine = 0;
    for _ in 0..UNITS {
        e.call(release, &args![sem, 1u32, 0u32]);
        if e.call(multiple, &args![2u32, list, 0u32, 0u32]).eax == 0 {
            mine += 1;
        }
    }
    e.mem.set_u32(p + 0xc, 1);
    let wait = slot("WaitForSingleObject");
    for h in takers {
        assert_eq!(e.call(wait, &args![h, STRESS_TIMEOUT_MS]).eax, 0);
    }
    let mut left = 0;
    while e.call(wait, &args![sem, 0u32]).eax == 0 {
        left += 1;
    }
    let theirs = shared_count(&e, p + 8);
    assert_eq!(
        mine + theirs + left,
        UNITS,
        "mine {mine}, theirs {theirs}, left {left}"
    );
    e.call(slot("SetEvent"), &args![end]);
}

/// The passes of blocked waits so far that a wake ended or that did not park at all, and the
/// passes whose park returned without a wake ([`World::unwoken`]: a timeout, or the system's
/// early return of a park). Those early returns are not this module's doing: other tests in
/// this process wake threads on many addresses, and then parks on Windows return early
/// (hundreds of times a second, 2026-11-11); a wait loop looks once and parks again.
fn woken_passes(world: &World) -> (u64, u64) {
    // Read first: a pass counts in `wakes` before `unwoken` ([`World::count_pass`]), so a pass
    // between the two loads is at most one too many here (a difference of two readings takes
    // it with `saturating_sub`).
    let unwoken = world.unwoken.load(Ordering::SeqCst);
    let all = world.wakes.load(Ordering::SeqCst);
    (all - unwoken, unwoken)
}

/// A wait for all of a semaphore with a unit and a live thread's handle waits (parked) for
/// its timeout, taking nothing, rather than looking again and again. Counted: the passes a
/// wake or no park ended ([`woken_passes`]); a spinning wait makes thousands.
#[test]
fn a_wait_for_all_with_one_object_free_does_not_spin() {
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    ctx(&e).frame_begins(false);
    let sem = e
        .call(slot("CreateSemaphoreA"), &args![0u32, 1u32, 1u32, 0u32])
        .eax;
    let (thread, end) = live_thread(&mut e, &slot);
    let list = e.mem.alloc(8);
    e.mem.set_u32(list, sem);
    e.mem.set_u32(list + 4, thread);
    let world = ctx(&e).world;
    let (before, unwoken_before) = woken_passes(world);
    let got = e
        .call(
            slot("WaitForMultipleObjects"),
            &args![2u32, list, 1u32, 200u32],
        )
        .eax;
    let (after, unwoken_after) = woken_passes(world);
    let (passes, unwoken) = (after.saturating_sub(before), unwoken_after - unwoken_before);
    eprintln!("a 200 ms wait for all: {passes} passes, {unwoken} parks returned unwoken");
    assert_eq!(got, 0x102);
    assert!(
        passes < 50,
        "{passes} passes in a 200 ms wait (and {unwoken} parks that returned without a wake)"
    );
    assert_eq!(
        e.call(slot("WaitForSingleObject"), &args![sem, 0u32]).eax,
        0,
        "the unit was taken"
    );
    e.call(slot("SetEvent"), &args![end]);
}

/// Two game threads waiting for all of a set manual-reset event and a reset auto-reset one
/// do not wake each other while the second stays reset; each goes on when it is set. Counted
/// once both wait: the passes a wake or no park ended ([`woken_passes`]); two waits that wake
/// each other make thousands.
#[test]
fn two_waits_for_all_do_not_wake_each_other() {
    /// `WaitForMultipleObjects(2, +0, all, INFINITE)` (at +8), then stores 1 at +0xc.
    fn waits_for_both(e: &mut Engine, a: &[u32]) -> Ret {
        let p = a[0];
        let multiple = e.mem.u32(p + 8);
        e.call(multiple, &args![2u32, p, 1u32, STRESS_TIMEOUT_MS]);
        e.mem.set_u32(p + 0xc, 1);
        Ret::default()
    }
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    ctx(&e).frame_begins(false);
    e.register(0x0041_2000, waits_for_both);
    let create = slot("CreateEventA");
    let manual = e.call(create, &args![0u32, 1u32, 1u32, 0u32]).eax;
    let auto = e.call(create, &args![0u32, 0u32, 0u32, 0u32]).eax;
    let blocks: Vec<u32> = (0..2)
        .map(|_| {
            let p = e.mem.alloc(0x10);
            e.mem.set_u32(p, manual);
            e.mem.set_u32(p + 4, auto);
            e.mem.set_u32(p + 8, slot("WaitForMultipleObjects"));
            e.call(
                slot("CreateThread"),
                &args![0u32, 0u32, 0x0041_2000u32, p, 0u32, 0u32],
            );
            p
        })
        .collect();
    let world = ctx(&e).world;
    // Both queued on both events before the count starts (a busy machine may start them late).
    let queued = |h: u32| world.sync_object(h).map_or(0, |o| o.queued());
    let since = std::time::Instant::now();
    while queued(manual) < 2 || queued(auto) < 2 {
        assert!(
            since.elapsed() < Duration::from_secs(10),
            "the waiters never waited"
        );
        std::thread::yield_now();
    }
    let (before, unwoken_before) = woken_passes(world);
    std::thread::sleep(Duration::from_millis(100));
    let (after, unwoken_after) = woken_passes(world);
    let (passes, unwoken) = (after.saturating_sub(before), unwoken_after - unwoken_before);
    eprintln!("two waits for all, 100 ms: {passes} passes, {unwoken} parks returned unwoken");
    assert!(
        passes < 20,
        "{passes} passes in 100 ms with nothing set (and {unwoken} parks that returned without a wake)"
    );
    let set = slot("SetEvent");
    for _ in 0..2 {
        e.call(set, &args![auto]);
        let since = std::time::Instant::now();
        while blocks.iter().filter(|&&p| e.mem.u32(p + 0xc) == 1).count() < 1 {
            assert!(since.elapsed() < Duration::from_secs(10), "nobody went on");
            std::thread::yield_now();
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let since = std::time::Instant::now();
    while blocks.iter().any(|&p| e.mem.u32(p + 0xc) == 0) {
        assert!(
            since.elapsed() < Duration::from_secs(10),
            "a waiter never went on"
        );
        std::thread::yield_now();
    }
}

/// A wait made while the kernel lock is held (inside a kernel-locked platform call, as a window
/// procedure the game runs from `DispatchMessageA`) gives the lock back while it waits: the
/// game thread that sets the event takes the kernel lock first (`CreateEventA`).
#[test]
fn a_wait_under_the_kernel_lock_gives_it_back() {
    /// Makes an event (the kernel lock), then sets the event at +0 (`SetEvent` at +8,
    /// `CreateEventA` at +4).
    fn setter(e: &mut Engine, a: &[u32]) -> Ret {
        let p = a[0];
        let (event, create, set) = (e.mem.u32(p), e.mem.u32(p + 4), e.mem.u32(p + 8));
        e.call(create, &args![0u32, 0u32, 0u32, 0u32]);
        e.call(set, &args![event]);
        Ret::default()
    }
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    ctx(&e).frame_begins(false);
    e.register(0x0040_f000, setter);
    let event = e
        .call(slot("CreateEventA"), &args![0u32, 0u32, 0u32, 0u32])
        .eax;
    let p = e.mem.alloc(0x10);
    for (at, word) in [(0, event), (4, slot("CreateEventA")), (8, slot("SetEvent"))] {
        e.mem.set_u32(p + at, word);
    }
    let world = ctx(&e).world;
    world.kernel.lock(world);
    e.call(
        slot("CreateThread"),
        &args![0u32, 0u32, 0x0040_f000u32, p, 0u32, 0u32],
    );
    let got = e
        .call(
            slot("WaitForSingleObject"),
            &args![event, STRESS_TIMEOUT_MS],
        )
        .eax;
    world.kernel.unlock();
    assert_eq!(got, 0, "the wait held the kernel lock the setter needed");
}

/// A tasklet pool as the exe's (`00b023f0`: workers waiting on one semaphore, a release of one
/// unit a job): four game threads with long waits take 50,000 single releases the main thread
/// makes without waiting. Every unit is taken once, none lost to a missed wake (a long wait
/// would time out) and none left over; the time it took is printed, a measure of the waits'
/// and releases' cost across threads.
#[test]
fn a_pool_of_workers_takes_every_single_release() {
    const EACH: u32 = 12_500;
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    ctx(&e).frame_begins(false);
    let (sem, count, threads) = semaphore_takers(&mut e, &slot, EACH, [STRESS_TIMEOUT_MS; 4]);
    let release = slot("ReleaseSemaphore");
    let started = std::time::Instant::now();
    for _ in 0..4 * EACH {
        assert_eq!(e.call(release, &args![sem, 1u32, 0u32]).eax, 1);
    }
    let wait = slot("WaitForSingleObject");
    for (p, h) in threads {
        assert_eq!(e.call(wait, &args![h, STRESS_TIMEOUT_MS]).eax, 0);
        assert_eq!(e.mem.u32(p + 0x18), 0, "a long wait timed out");
    }
    let took = started.elapsed();
    assert_eq!(shared_count(&e, count), 4 * EACH);
    assert_eq!(
        e.call(wait, &args![sem, 0u32]).eax,
        0x102,
        "a unit left over"
    );
    eprintln!(
        "a pool of four workers took {} single releases in {:.1} ms",
        4 * EACH,
        took.as_secs_f64() * 1000.0
    );
}

/// Turns a hang of the main thread into a failure: after `secs`, unless the answered flag is
/// set, the world is stopped as a game thread's stop stops it, which ends the main thread's
/// waits for a section or an object with that stop (a panic in the test).
fn watchdog(world: &'static World, secs: u64) -> std::sync::Arc<AtomicBool> {
    let done = std::sync::Arc::new(AtomicBool::new(false));
    let flag = std::sync::Arc::clone(&done);
    std::thread::spawn(move || {
        let until = std::time::Instant::now() + Duration::from_secs(secs);
        while std::time::Instant::now() < until {
            if flag.load(Ordering::SeqCst) {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        guard(&world.stopped)
            .get_or_insert_with(|| "watchdog: a wait that never ended (a lost wake)".into());
        world.any_stop.store(true, Ordering::SeqCst);
        world.wake_all_waiters();
    });
    done
}

/// Four game threads and the main thread enter and leave one section 20,000 times each,
/// adding 1 to a plain word inside it, the section made with `spin` (`None`: plain
/// `InitializeCriticalSection`, Windows' 2000): the sum is exact (one holder at a time), and
/// every thread gets through (a leave wakes one waiter, and none is left parked while the
/// section is free). The main thread left asleep fails the test through [`watchdog`].
fn contended_section(spin: Option<u32>) {
    const EACH: u32 = 20_000;
    /// The block at `a[0]`: +0 the section, +4 `EnterCriticalSection`, +8
    /// `LeaveCriticalSection`, +0xc the word it adds to.
    fn adder(e: &mut Engine, a: &[u32]) -> Ret {
        let p = a[0];
        let (section, enter) = (e.mem.u32(p), e.mem.u32(p + 4));
        let (leave, word) = (e.mem.u32(p + 8), e.mem.u32(p + 0xc));
        for _ in 0..EACH {
            e.call(enter, &args![section]);
            let v = e.mem.u32(word);
            std::hint::spin_loop();
            e.mem.set_u32(word, v + 1);
            e.call(leave, &args![section]);
        }
        Ret::default()
    }
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    ctx(&e).frame_begins(false);
    e.register(0x0040_f000, adder);
    let section = e.mem.alloc(0x20);
    match spin {
        Some(spin) => {
            let init = slot("InitializeCriticalSectionAndSpinCount");
            e.call(init, &args![section, spin]);
        }
        None => {
            e.call(slot("InitializeCriticalSection"), &args![section]);
        }
    }
    let word = e.mem.alloc(4);
    let p = e.mem.alloc(0x10);
    let words = [
        section,
        slot("EnterCriticalSection"),
        slot("LeaveCriticalSection"),
        word,
    ];
    for (i, w) in words.into_iter().enumerate() {
        e.mem.set_u32(p + 4 * i as u32, w);
    }
    let handles: Vec<u32> = (0..4)
        .map(|_| {
            e.call(
                slot("CreateThread"),
                &args![0u32, 0u32, 0x0040_f000u32, p, 0u32, 0u32],
            )
            .eax
        })
        .collect();
    let done = watchdog(ctx(&e).world, 30);
    adder(&mut e, &[p]);
    let wait = slot("WaitForSingleObject");
    for h in handles {
        assert_eq!(
            e.call(wait, &args![h, STRESS_TIMEOUT_MS]).eax,
            0,
            "a thread got stuck"
        );
    }
    done.store(true, Ordering::SeqCst);
    assert_eq!(e.mem.u32(word), 5 * EACH);
    assert_eq!(e.mem.u32(section + 0xc), 0, "the section is free");
}

/// [`contended_section`] with a spin count of 1: most waits park.
#[test]
fn a_contended_section_lets_one_in_at_a_time_and_loses_no_waiter() {
    contended_section(Some(1));
}

/// [`contended_section`] with Windows' default spin (2000 tries before parking).
#[test]
fn a_contended_section_with_the_default_spin_loses_no_waiter() {
    contended_section(None);
}

/// Rounds of the `WaitForMultipleObjects` stress tests. Their block: +0 and +4 two
/// auto-reset events (the handle array), +8 the acknowledgement event, +0xc
/// `WaitForMultipleObjects`, +0x10 `SetEvent`, +0x14 `WaitForSingleObject`, +0x18 wait-all
/// (1) or wait-any (0); the game thread writes +0x1c rounds done, +0x20 wrong answers, +0x24
/// 1 when a wait timed out.
const MULTI_ROUNDS: u32 = 20_000;

/// The game thread of the `WaitForMultipleObjects` stress tests ([`MULTI_ROUNDS`] waits): a
/// wait-any must answer the event the main thread set this round (alternately the first and
/// the second); a wait-all must have taken both (neither still set after it).
fn multi_waiter(e: &mut Engine, a: &[u32]) -> Ret {
    let p = a[0];
    let (first, second, ack) = (e.mem.u32(p), e.mem.u32(p + 4), e.mem.u32(p + 8));
    let (wait_many, set) = (e.mem.u32(p + 0xc), e.mem.u32(p + 0x10));
    let (wait, all) = (e.mem.u32(p + 0x14), e.mem.u32(p + 0x18));
    let (mut done, mut wrong) = (0, 0);
    for round in 0..MULTI_ROUNDS {
        let got = e
            .call(wait_many, &args![2u32, p, all, STRESS_TIMEOUT_MS])
            .eax;
        if got == 0x102 {
            e.mem.set_u32(p + 0x24, 1);
            break;
        }
        let right = if all != 0 {
            got == 0
                && e.call(wait, &args![first, 0u32]).eax == 0x102
                && e.call(wait, &args![second, 0u32]).eax == 0x102
        } else {
            got == round % 2
        };
        if !right {
            wrong += 1;
        }
        done += 1;
        e.call(set, &args![ack]);
    }
    e.mem.set_u32(p + 0x1c, done);
    e.mem.set_u32(p + 0x20, wrong);
    Ret::default()
}

/// Runs [`multi_waiter`] (`all`: wait-all) against the main thread's rounds: wait-any, one
/// event set a round; wait-all, the first set, then (the waiter must not have answered yet)
/// the second. Every main-thread wait has a timeout, so a lost wake fails.
fn wait_for_multiple(all: bool) {
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    ctx(&e).frame_begins(false);
    e.register(0x0040_a800, multi_waiter);
    let create = slot("CreateEventA");
    let p = e.mem.alloc(0x40);
    for at in [0, 4, 8] {
        let event = e.call(create, &args![0u32, 0u32, 0u32, 0u32]).eax;
        e.mem.set_u32(p + at, event);
    }
    let (set, wait) = (slot("SetEvent"), slot("WaitForSingleObject"));
    e.mem.set_u32(p + 0xc, slot("WaitForMultipleObjects"));
    e.mem.set_u32(p + 0x10, set);
    e.mem.set_u32(p + 0x14, wait);
    e.mem.set_u32(p + 0x18, u32::from(all));
    let h = e
        .call(
            slot("CreateThread"),
            &args![0u32, 0u32, 0x0040_a800u32, p, 0u32, 0u32],
        )
        .eax;
    let (first, second, ack) = (e.mem.u32(p), e.mem.u32(p + 4), e.mem.u32(p + 8));
    let mut early = 0;
    for round in 0..MULTI_ROUNDS {
        if all {
            e.call(set, &args![first]);
            std::thread::yield_now();
            if e.call(wait, &args![ack, 0u32]).eax == 0 {
                early += 1;
            }
            e.call(set, &args![second]);
        } else {
            let event = if round % 2 == 0 { first } else { second };
            e.call(set, &args![event]);
        }
        let got = e.call(wait, &args![ack, STRESS_TIMEOUT_MS]).eax;
        assert_eq!(got, 0, "round {round}: no answer (a lost wake)");
    }
    assert_eq!(e.call(wait, &args![h, STRESS_TIMEOUT_MS]).eax, 0);
    assert_eq!(e.mem.u32(p + 0x24), 0, "the game thread's wait timed out");
    assert_eq!(e.mem.u32(p + 0x1c), MULTI_ROUNDS);
    assert_eq!(e.mem.u32(p + 0x20), 0, "wrong answers");
    assert_eq!(early, 0, "a wait-all ended with one event set");
}

/// `WaitForMultipleObjects` for any of two events, 20,000 rounds: each wakes for the event
/// set and names it.
#[test]
fn waiting_for_any_of_two_events_wakes_for_each_and_names_it() {
    wait_for_multiple(false);
}

/// `WaitForMultipleObjects` for all of two events, 20,000 rounds: it ends only when both are
/// set, and takes both.
#[test]
fn waiting_for_all_of_two_events_takes_both_at_once() {
    wait_for_multiple(true);
}

/// Every game thread's engine context has the run's one kernel table (`KernelRef::id`), while
/// its engine and its memory view are its own: the key the host's fixes keep run-wide state by
/// (keyed by the memory view's address, the dialogue topic index answered 0 on other threads).
#[test]
fn every_thread_has_the_runs_kernel_table_and_a_memory_view_of_its_own() {
    /// Writes its kernel table's id and its memory view's address at `a[0]`.
    fn ids(e: &mut Engine, a: &[u32]) -> Ret {
        let kernel = e.kernel.id() as u64;
        let view = std::ptr::from_ref(&e.mem) as usize as u64;
        for (i, word) in [kernel, kernel >> 32, view, view >> 32]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(a[0] + 4 * i as u32, word as u32);
        }
        Ret::default()
    }
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    ctx(&e).frame_begins(false);
    e.register(0x0040_a000, ids);
    let p = e.mem.alloc(0x10);
    let h = e
        .call(
            slot("CreateThread"),
            &args![0u32, 0u32, 0x0040_a000u32, p, 0u32, 0u32],
        )
        .eax;
    let wait = slot("WaitForSingleObject");
    assert_eq!(e.call(wait, &args![h, STRESS_TIMEOUT_MS]).eax, 0);
    let word = |e: &Engine, at: u32| {
        u64::from(e.mem.u32(p + at)) | (u64::from(e.mem.u32(p + at + 4)) << 32)
    };
    assert_eq!(word(&e, 0), e.kernel.id() as u64, "the run's kernel table");
    assert_ne!(
        word(&e, 8),
        std::ptr::from_ref(&e.mem) as usize as u64,
        "a memory view of its own"
    );
}

/// A section given no spin count of its own gets the one Windows writes: 2000 tries, with the
/// dynamic-spin flag (measured, `DEFAULT_SECTION_SPIN`); a spin count given is kept.
#[test]
fn a_section_without_a_spin_count_gets_the_windows_default() {
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    ctx(&e).frame_begins(false);
    let section = e.mem.alloc(0x20);
    e.call(slot("InitializeCriticalSection"), &args![section]);
    assert_eq!(e.mem.u32(section + 0x14), 0x0200_07d0);
    let and_spin = slot("InitializeCriticalSectionAndSpinCount");
    e.call(and_spin, &args![section, 0u32]);
    assert_eq!(e.mem.u32(section + 0x14), 0x0200_07d0);
    e.call(and_spin, &args![section, 4000u32]);
    assert_eq!(e.mem.u32(section + 0x14), 4000);
}

/// A thread the game made before real threads started, not run yet, starts real with them.

#[test]
fn a_thread_made_before_the_start_runs_real() {
    fn mark(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.set_u32(a[0], 0x5a5a);
        Ret {
            eax: 9,
            ..Ret::default()
        }
    }
    let (mut e, slot) = engine_with_imports();
    e.register(0x0040_4000, mark);
    let p = e.mem.alloc(4);
    let h = e
        .call(
            slot("CreateThread"),
            &args![0u32, 0u32, 0x0040_4000u32, p, 0u32, 0u32],
        )
        .eax;
    assert_ne!(h, 0);
    start(&mut e).expect("real threads on");
    let waited = e
        .call(slot("WaitForSingleObject"), &args![h, 0xffff_ffffu32])
        .eax;
    assert_eq!(waited, 0, "the thread ended");
    assert_eq!(e.mem.u32(p), 0x5a5a);
}

/// A diagnostic keeps real threads off.
#[test]
fn a_diagnostic_keeps_threads_stepped() {
    let (mut e, _) = engine_with_imports();
    e.call_log = Some(Vec::new());
    assert!(start(&mut e).is_err());
    assert!(e.real.is_none());
}

/// The render helpers (`fork_join`, one pool per process, so one test makes it): each job runs
/// once on every helper and the caller; a helper's panic reaches the caller and the pool goes
/// on; no helpers is refused; and a barrier asked for from another thread while main forks over
/// and over never deadlocks (main is counted as running game code, as in a frame).
#[test]
fn fork_join_runs_helpers_and_survives_barriers() {
    let (mut e, _slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    let world = ctx(&e).world;
    world.enter_guest();
    assert!(!fork_join(&mut e, 0, &|_: &mut Engine, _: usize| {}));
    // Making the helpers and forking takes nothing from the heap: what it can still hand out
    // and the highest address it has reached stay as they were, and each helper's stack for
    // locals and TLS block lie in the helpers' own area. (Main's TLS block first: the game's
    // main thread has had one since its start, and a fork reads main's x87 word there.)
    let _ = crate::units::crt::x87_control_word(&mut e);
    let heap = (e.mem.heap_available(), e.mem.heap_top());
    let ran = AtomicUsize::new(0);
    let outside = AtomicUsize::new(0);
    assert!(fork_join(&mut e, 2, &|w: &mut Engine, n: usize| {
        ran.fetch_add(1, Ordering::SeqCst);
        if n != 0 {
            let local = w.with_stack(16, |_, local| local.addr());
            let stack = w.guest_stack_region().expect("a helper's stack");
            let area = crate::mem::HELPER_AREA;
            let inside = area.contains(&w.tls())
                && area.contains(&stack.0)
                && stack.1 <= area.end
                && (stack.0..stack.1).contains(&local);
            if !inside {
                outside.fetch_add(1, Ordering::SeqCst);
            }
        }
    }));
    assert_eq!(ran.load(Ordering::SeqCst), 3);
    assert_eq!(outside.load(Ordering::SeqCst), 0);
    assert_eq!((e.mem.heap_available(), e.mem.heap_top()), heap);
    // Each helper runs with the caller's x87 control word, the engine's copy too: the CRT's
    // `fabs` saves and restores it through `_ctrlfp` (00ec6cde), so the culling walkers keep
    // main's precision (single, 24 bits) past their first `fabs`.
    let main_word = crate::units::crt::x87_control_word(&mut e);
    crate::units::crt::set_x87_control_word(&mut e, 0x007f);
    let wrong = AtomicUsize::new(0);
    assert!(fork_join(&mut e, 2, &|w: &mut Engine, n: usize| {
        if n != 0 {
            let fstcw = crate::units::crt::x87_control_word(w);
            let old = crate::units::crt::ctrlfp(w, 0x133f, 0xffff);
            crate::units::crt::ctrlfp(w, old as u32, 0xffff);
            if fstcw != 0x007f || crate::x87::control_word() != 0x007f {
                wrong.fetch_add(1, Ordering::SeqCst);
            }
        }
    }));
    crate::units::crt::set_x87_control_word(&mut e, main_word);
    assert_eq!(
        wrong.load(Ordering::SeqCst),
        0,
        "a helper without main's word"
    );
    // While a per-call diagnostic is on, the caller does the work alone.
    e.call_log = Some(Vec::new());
    assert!(!fork_join(&mut e, 2, &|_: &mut Engine, _: usize| {}));
    e.call_log = None;
    assert!(!fork_join(
        &mut e,
        MOST_HELPERS + 1,
        &|_: &mut Engine, _: usize| {}
    ));
    // A job for fewer helpers than the pool has runs on those alone (the other is not counted).
    let numbers = Mutex::new(Vec::new());
    assert!(fork_join(&mut e, 1, &|_: &mut Engine, n: usize| {
        numbers.lock().unwrap().push(n);
    }));
    let mut numbers = numbers.into_inner().unwrap();
    numbers.sort_unstable();
    assert_eq!(numbers, vec![0, 1]);
    assert!(!fork_join(&mut e, 3, &|_: &mut Engine, _: usize| {}));
    // `fork_join_first`: the caller does not wait for a helper that has not started, and no
    // helper is in the job once it returns (the job borrows the caller's locals). With the
    // caller's part waiting for a helper, that helper is waited for.
    let inside = AtomicUsize::new(0);
    for _ in 0..2000 {
        let runs = AtomicUsize::new(0);
        assert!(fork_join_first(&mut e, 2, &|_: &mut Engine, _: usize| {
            inside.fetch_add(1, Ordering::SeqCst);
            runs.fetch_add(1, Ordering::SeqCst);
            inside.fetch_sub(1, Ordering::SeqCst);
        }));
        assert_eq!(
            inside.load(Ordering::SeqCst),
            0,
            "a helper is still in the job"
        );
        let runs = runs.load(Ordering::SeqCst);
        assert!((1..=3).contains(&runs), "the job ran {runs} times");
    }
    let helped = AtomicBool::new(false);
    assert!(fork_join_first(&mut e, 2, &|_: &mut Engine, n: usize| {
        if n == 0 {
            while !helped.load(Ordering::SeqCst) {
                std::thread::yield_now();
            }
        } else {
            helped.store(true, Ordering::SeqCst);
        }
    }));
    assert!(helped.load(Ordering::SeqCst));
    // And the pool takes whole jobs again after jobs that were withdrawn.
    let ran = AtomicUsize::new(0);
    assert!(fork_join(&mut e, 2, &|_: &mut Engine, _: usize| {
        ran.fetch_add(1, Ordering::SeqCst);
    }));
    assert_eq!(ran.load(Ordering::SeqCst), 3);
    // A second call while one runs stops (here from inside the caller's own part of the job),
    // and the pool goes on after.
    let nested = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        fork_join(&mut e, 2, &|w: &mut Engine, n: usize| {
            if n == 0 {
                fork_join(w, 1, &|_: &mut Engine, _: usize| {});
            }
        })
    }));
    assert!(nested.is_err(), "a call inside a running fork_join stops");
    assert!(fork_join(&mut e, 2, &|_: &mut Engine, _: usize| {}));
    // Another run's engine may not use the pool: its helpers view this run's memory.
    let (mut other, _) = engine_with_imports();
    let foreign = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        fork_join(&mut other, 1, &|_: &mut Engine, _: usize| {})
    }));
    assert!(foreign.is_err(), "another run's fork stops");
    assert!(!other.mem.is_shared(), "and changes nothing first");
    // The same check runs again once the pool is in hand (two runs that both found no pool:
    // the one that didn't make it stops there). It takes this run and refuses any other.
    let pool = *POOL.get().expect("the pool");
    pool.assert_same_run(e.kernel.id(), Some(world as *const World as usize));
    for (kernel, world_id) in [
        (other.kernel.id(), Some(world as *const World as usize)),
        (e.kernel.id(), None),
    ] {
        let late = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            pool.assert_same_run(kernel, world_id);
        }));
        assert!(late.is_err(), "another kernel or world is another run");
    }
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        fork_join(&mut e, 2, &|_: &mut Engine, n: usize| {
            assert!(n != 1, "helper 1 stops");
        })
    }));
    assert!(caught.is_err(), "a helper's panic reaches the caller");
    // 300 barriers a few hundred microseconds apart (the host asks for one between frames; back to
    // back with no gap, a thread in `enter_guest` can be starved by the next one) while main forks.
    let done = std::sync::Arc::new(AtomicBool::new(false));
    let barriers = {
        let done = std::sync::Arc::clone(&done);
        std::thread::spawn(move || {
            for _ in 0..300 {
                world.barrier(|| ());
                std::thread::sleep(Duration::from_micros(300));
            }
            done.store(true, Ordering::SeqCst);
        })
    };
    let mut forks = 0u32;
    while !done.load(Ordering::SeqCst) {
        forks += 1;
        let count = AtomicUsize::new(0);
        assert!(fork_join(&mut e, 2, &|w: &mut Engine, _: usize| {
            w.with_stack(16, |_, _| ());
            count.fetch_add(1, Ordering::SeqCst);
        }));
        assert_eq!(count.load(Ordering::SeqCst), 3);
    }
    barriers.join().expect("the barrier thread");
    assert!(forks > 0);
    world.leave_guest();
}

/// A pool fits the helper area beside the drawing helper's slot: one helper at least, and no
/// more than the slots before the last.
#[test]
fn a_pool_fits_beside_the_drawing_helper() {
    assert!(pool_fits(1) && pool_fits(MOST_HELPERS));
    assert!(!pool_fits(0) && !pool_fits(MOST_HELPERS + 1));
    let draw = (crate::mem::HELPER_AREA.end - crate::mem::HELPER_SLOT)..crate::mem::HELPER_AREA.end;
    assert!(
        crate::mem::HELPER_AREA.start + MOST_HELPERS as u32 * crate::mem::HELPER_SLOT <= draw.start,
        "the pool's highest slot ends below the drawing helper's"
    );
}

/// The drawing helper (one per process, so one test makes it), with real threads: a posted job
/// runs beside its poster (it waits for a signal the poster gives after `post_draw` returns),
/// on the helper's own engine with the poster's x87 control word (the engine's copy too, so the
/// CRT's save and restore through `_ctrlfp` keeps it), its TLS block and stack in the helper
/// area's last slot, taking nothing from the heap, and TLS values of its own; one job at a
/// time; a post is refused while a per-call diagnostic is on; `wait_draw` waits without joining
/// and gives the poster's kernel and device locks to the job meanwhile; a job's stop holding a
/// critical section stops the poster waiting for it with the job's message, comes back at the
/// join, and the next job starts at the same stack top; a post from inside the job is refused.
#[test]
fn the_drawing_helper_runs_beside_its_poster_and_joins() {
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    let world = ctx(&e).world;
    world.enter_guest();
    assert!(!wait_draw(&e) && !join_draw(&e), "nothing posted");
    // Main's TLS block first (the game's main thread has had one since its start).
    let main_word = crate::units::crt::x87_control_word(&mut e);
    let heap = (e.mem.heap_available(), e.mem.heap_top());
    // Single precision, rounding to nearest: not the helper thread's own default.
    crate::units::crt::set_x87_control_word(&mut e, 0x007f);
    // A TLS value of main's: the job's thread has values of its own.
    let index = e.call(slot("TlsAlloc"), &[]).eax;
    e.call(slot("TlsSetValue"), &args![index, 0x1234u32]);
    let tls_get = slot("TlsGetValue");
    let go = std::sync::Arc::new(AtomicBool::new(false));
    type Seen = (bool, [u16; 3], u32, (u32, u32), u32, u32);
    let seen: std::sync::Arc<Mutex<Option<Seen>>> = std::sync::Arc::default();
    let (job_go, job_seen) = (go.clone(), seen.clone());
    assert!(post_draw(
        &mut e,
        Box::new(move |w: &mut Engine| {
            while !job_go.load(Ordering::SeqCst) {
                std::thread::yield_now();
            }
            let local = w.with_stack(16, |_, local| local.addr());
            let stack = w.guest_stack_region().expect("the helper's stack");
            let tls = w.tls();
            // `fabs`'s save and restore of the control word (00ec6cde through `_ctrlfp`).
            let fstcw = crate::units::crt::x87_control_word(w);
            let old = crate::units::crt::ctrlfp(w, 0x133f, 0xffff);
            crate::units::crt::ctrlfp(w, old as u32, 0xffff);
            let words = [
                crate::x87::control_word(),
                fstcw,
                crate::x87::control_word(),
            ];
            let value = w.call(tls_get, &args![index]).eax;
            *job_seen.lock().unwrap() = Some((on_draw_helper(), words, tls, stack, local, value));
        })
    ));
    crate::units::crt::set_x87_control_word(&mut e, main_word);
    assert!(draw_posted());
    assert!(!post_draw(&mut e, Box::new(|_| {})), "one job at a time");
    assert!(!on_draw_helper());
    // The job can only finish after this: it runs beside main.
    go.store(true, Ordering::SeqCst);
    assert!(join_draw(&e));
    assert!(!draw_posted());
    let (helper, words, tls, stack, local, value) =
        seen.lock().unwrap().take().expect("the job ran");
    assert!(helper, "on_draw_helper on the helper");
    assert_eq!(
        words, [0x007f; 3],
        "the poster's control word: the register, FSTCW, and the register after fabs's ctrlfp"
    );
    assert_eq!(value, 0, "TLS values of its own");
    let own = (crate::mem::HELPER_AREA.end - crate::mem::HELPER_SLOT)..crate::mem::HELPER_AREA.end;
    assert!(
        own.contains(&tls)
            && own.contains(&stack.0)
            && stack.1 <= own.end
            && (stack.0..stack.1).contains(&local),
        "TLS {tls:08x}, stack {:08x}..{:08x}, local {local:08x}: not in {:08x}..{:08x}",
        stack.0,
        stack.1,
        own.start,
        own.end
    );
    assert_eq!((e.mem.heap_available(), e.mem.heap_top()), heap);
    // While a per-call diagnostic is on, the poster draws itself.
    e.call_log = Some(Vec::new());
    assert!(!post_draw(&mut e, Box::new(|_| {})), "a call log is on");
    e.call_log = None;
    // `wait_draw` gives the poster's kernel and device locks to the job while it waits.
    world.device.lock(world);
    world.kernel.lock(world);
    assert!(post_draw(
        &mut e,
        Box::new(|w: &mut Engine| {
            let world = ctx(w).world;
            world.device.lock(world);
            world.kernel.lock(world);
            world.kernel.unlock();
            world.device.unlock();
        })
    ));
    assert!(wait_draw(&e));
    assert!(draw_posted(), "waited for, not joined");
    assert!(wait_draw(&e), "a second wait answers at once");
    assert!(
        world.kernel.held_here() && world.device.held_here(),
        "taken again"
    );
    world.kernel.unlock();
    world.device.unlock();
    assert!(join_draw(&e));
    // From inside the drawing job, a post is refused.
    let inner = std::sync::Arc::new(AtomicBool::new(true));
    let job_inner = inner.clone();
    assert!(post_draw(
        &mut e,
        Box::new(move |w: &mut Engine| {
            job_inner.store(post_draw(w, Box::new(|_| {})), Ordering::SeqCst);
        })
    ));
    assert!(join_draw(&e));
    assert!(!inner.load(Ordering::SeqCst));
    // A job that stops while it holds a critical section main waits for: main stops with the
    // job's message instead of waiting for ever; the payload comes back at the join.
    let section = e.mem.alloc(0x18);
    let enter = slot("EnterCriticalSection");
    let holds = std::sync::Arc::new(AtomicBool::new(false));
    let job_holds = holds.clone();
    assert!(post_draw(
        &mut e,
        Box::new(move |w: &mut Engine| {
            w.call(enter, &args![section]);
            job_holds.store(true, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(50));
            w.with_stack(16, |_, _| panic!("the job's stop"));
        })
    ));
    while !holds.load(Ordering::SeqCst) {
        std::thread::yield_now();
    }
    let waited = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        e.call(enter, &args![section]);
    }));
    let payload = waited.expect_err("main stops");
    let why = payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_default();
    assert!(
        why.contains("the job's stop") && why.contains("nv-draw"),
        "main's stop: {why}"
    );
    let joined = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| join_draw(&e)));
    assert!(joined.is_err(), "the job's panic is resumed at the join");
    assert!(!draw_posted());
    // The helper takes jobs after it, at the stack top it had.
    let next = std::sync::Arc::new(AtomicU32::new(0));
    let job_next = next.clone();
    assert!(post_draw(
        &mut e,
        Box::new(move |w: &mut Engine| {
            job_next.store(w.with_stack(16, |_, l| l.addr()), Ordering::SeqCst);
        })
    ));
    assert!(join_draw(&e));
    assert_eq!(next.load(Ordering::SeqCst), local, "the same first local");
    world.leave_guest();
}

#[test]
fn section_slots_count_holds_exclude_other_threads_and_reset() {
    let (mut e, slot) = engine_with_imports();
    start(&mut e).unwrap();
    let w = ctx(&e).world;
    let mut other = w.context(ctx(&e).id + 1, 1);
    let enter = slot("EnterCriticalSection");
    let leave = slot("LeaveCriticalSection");
    let try_enter = slot("TryEnterCriticalSection");
    let delete = slot("DeleteCriticalSection");
    for offset in [0, 1] {
        let base = e.mem.alloc(32);
        for i in 0..32 {
            e.mem.set_u8(base + i, 0xa5);
        }
        let a = base + offset;
        let check = |e: &Engine, owner: u32, count: u32, spin: u32| {
            let mut expected = [0xa5; 32];
            if offset == 0 {
                for (i, word) in [(4, 0), (8, count), (12, owner), (20, spin)] {
                    expected[i..i + 4].copy_from_slice(&word.to_le_bytes());
                }
            } else {
                let table = guard(&w.sections);
                let state = table.get(&a).map(|s| (s.owner, s.count));
                assert_eq!(state.unwrap_or_default(), (owner, count));
            }
            assert_eq!(e.mem.bytes(base, 32), expected);
        };
        let spin = 0x0200_ffff;
        let init = slot("InitializeCriticalSectionAndSpinCount");
        assert_eq!(e.call(init, &[a, spin]).eax, 1);
        check(&e, 0, 0, spin);
        e.call(enter, &[a]);
        check(&e, ctx(&e).id, 1, spin);
        assert_eq!(e.call(try_enter, &[a]).eax, 1);
        check(&e, ctx(&e).id, 2, spin);
        assert_eq!(other.call(try_enter, &[a]).eax, 0);
        e.call(leave, &[a]);
        check(&e, ctx(&e).id, 1, spin);
        assert_eq!(other.call(try_enter, &[a]).eax, 0);
        e.call(leave, &[a]);
        check(&e, 0, 0, spin);
        e.call(leave, &[a]);
        check(&e, 0, 0, spin);
        e.call(enter, &[a]);
        e.call(delete, &[a]);
        check(&e, 0, 0, 0);
        assert!(!guard(&w.sections).contains_key(&a));
        assert_eq!(other.call(try_enter, &[a]).eax, 1);
        check(&e, ctx(&other).id, 1, 0);
        other.call(leave, &[a]);
    }
}

#[test]
fn warmed_direct_section_calls_follow_replaced_slots() {
    use crate::sync_direct::{self, ENTER_CRITICAL_SECTION, LEAVE_CRITICAL_SECTION};

    let mut e = Engine::new();
    e.mem.map(0x00fd_f000, 0x1000);
    let imports = [
        ("EnterCriticalSection", ENTER_CRITICAL_SECTION),
        ("LeaveCriticalSection", LEAVE_CRITICAL_SECTION),
    ]
    .map(|(name, slot)| crate::exe::Import {
        name: name.into(),
        dll: "KERNEL32.DLL".into(),
        slot,
    });
    e.register_imports(&imports);
    e.start_real_clock();
    start(&mut e).unwrap();
    let a = e.mem.alloc(24);
    for _ in 0..2 {
        sync_direct::enter_critical_section(&mut e, a);
        assert_eq!(e.mem.u32(a + 8), 1);
        sync_direct::leave_critical_section(&mut e, a);
        assert_eq!(e.mem.u32(a + 8), 0);
    }
    e.register(ENTER_CRITICAL_SECTION, |e, args| {
        e.mem.set_u32(args[0], e.mem.u32(args[0]) + 1);
        Ret::default()
    });
    e.register(LEAVE_CRITICAL_SECTION, |e, args| {
        e.mem.set_u32(args[0], e.mem.u32(args[0]) + 10);
        Ret::default()
    });
    for i in 0..2 {
        sync_direct::enter_critical_section(&mut e, a);
        assert_eq!(e.mem.u32(a), 11 * i + 1);
        sync_direct::leave_critical_section(&mut e, a);
        assert_eq!(e.mem.u32(a), 11 * i + 11);
        assert_eq!(e.mem.u32(a + 8), 0);
    }
}
