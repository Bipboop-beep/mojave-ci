use super::*;
use crate::args;
use crate::real_threads::tests::engine_with_imports;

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
    local_registrations(&mut e);
    caller_panic_waits_for_a_running_helper(&mut e);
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
    assert!(draw_post_ready(&e));
    assert!(post_draw(
        &mut e,
        Box::new(move |w: &mut Engine| {
            assert_eq!(
                finish_draw_at_exit(Duration::ZERO),
                DrawAtExit::StillRunning
            );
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
    assert!(!draw_post_ready(&e));
    assert!(!post_draw(&mut e, Box::new(|_| {})), "one job at a time");
    assert!(!on_draw_helper());
    // The job can only finish after this: it runs beside main.
    go.store(true, Ordering::SeqCst);
    assert!(join_draw(&e));
    assert!(!draw_posted());
    assert!(draw_post_ready(&e));
    let (mut foreign, _) = engine_with_imports();
    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        post_draw(&mut foreign, Box::new(|_| {}))
    }));
    assert!(refused.is_err());
    assert!(!foreign.mem.is_shared());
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
    assert!(!draw_post_ready(&e));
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

fn local_registrations(e: &mut Engine) {
    const SLOT: u32 = 0x0040_7000;
    fn answer<const N: u32>(_: &mut Engine, _: &[u32]) -> Ret {
        Ret {
            eax: N,
            ..Ret::default()
        }
    }
    e.register(SLOT, answer::<11>);
    let late = late_registrations_for_tests(e);
    assert_eq!(e.call(SLOT, &[]).eax, 11);
    let old = caller_swap(e, SLOT, answer::<22>).unwrap();
    assert!(crate::abi::same_fn(old, answer::<11>));
    assert_eq!(e.call(SLOT, &[]).eax, 22);
    assert!(crate::abi::same_fn(
        caller_swap(e, SLOT, old).unwrap(),
        answer::<22>
    ));
    assert!(!helper_register(e, SLOT, answer::<33>));
    assert_eq!(e.call(SLOT, &[]).eax, 11);
    assert!(caller_swap(e, SLOT + 4, answer::<22>).is_none());
    assert!(e.registered_fn(SLOT + 4).is_none());
    assert!(fork_join(e, 2, &|w, n| {
        assert_eq!(w.call(SLOT, &[]).eax, 11);
        if n == 1 {
            assert!(caller_swap(w, SLOT, answer::<22>).is_none());
            assert_eq!(w.call(SLOT, &[]).eax, 11);
            assert!(helper_register(w, SLOT, answer::<33>));
        }
    }));
    assert!(fork_join(e, 2, &|w, n| {
        assert_eq!(w.call(SLOT, &[]).eax, if n == 1 { 33 } else { 11 });
    }));
    assert_eq!(late_registrations_for_tests(e), late);
    e.register(SLOT, answer::<44>);
    assert!(fork_join(e, 2, &|w, _| {
        assert_eq!(w.call(SLOT, &[]).eax, 44);
    }));

    let family = crate::typed::Family {
        name: "local",
        id: crate::typed::FamilyId::new(27),
        past_gate: true,
        threads: crate::typed::Threads::Both,
        stage2: false,
        funcs: || vec![(SLOT, answer::<11>)],
    };
    let mut typed = Engine::new_untyped();
    typed.typed_apply_for_test(&[&family], "local");
    assert!(typed.typed_family_direct(family.id));
    assert!(caller_swap(&mut typed, SLOT, answer::<22>).is_none());
    assert!(typed.typed_family_direct(family.id));
    assert_eq!(typed.call(SLOT, &[]).eax, 11);
}

fn caller_panic_waits_for_a_running_helper(e: &mut Engine) {
    let entered = AtomicBool::new(false);
    let finished = AtomicBool::new(false);
    let pool = *POOL.get().unwrap();
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        fork_join_first(e, 1, &|_, n| {
            let until = std::time::Instant::now() + Duration::from_secs(5);
            if n == 0 {
                while !entered.load(Ordering::SeqCst) {
                    assert!(std::time::Instant::now() < until);
                    std::thread::yield_now();
                }
                panic!("caller stopped");
            }
            entered.store(true, Ordering::SeqCst);
            // Join withdraws the job when the caller unwinds.
            while guard(&pool.state).job.is_some() {
                assert!(std::time::Instant::now() < until);
                std::thread::yield_now();
            }
            finished.store(true, Ordering::SeqCst);
        })
    }));
    assert!(finished.load(Ordering::SeqCst));
    assert_eq!(guard(&pool.state).running, 0);
    assert_eq!(
        caught.unwrap_err().downcast_ref::<&str>(),
        Some(&"caller stopped")
    );
    assert!(fork_join(e, 2, &|_, _| {}));
}
