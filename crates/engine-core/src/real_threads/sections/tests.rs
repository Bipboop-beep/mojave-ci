use super::*;
use crate::args;
use crate::real_threads::tests::{engine_with_imports, STRESS_TIMEOUT_MS};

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
