#[cfg(test)]
mod cases {
    use super::super::*;
    use crate::units::platform::tests::{
        call, kernel_engine, log, thread_engine, CLOSE_HANDLE, CREATE_EVENT_A, CREATE_SEMAPHORE_A,
        CREATE_THREAD, GET_CURRENT_THREAD, GET_EXIT_CODE_THREAD, RELEASE_SEMAPHORE, RESET_EVENT,
        RESUME_THREAD, SET_EVENT, SET_THREAD_IDEAL_PROCESSOR, SET_THREAD_PRIORITY, SLEEP,
        WAIT_FOR_MULTIPLE_OBJECTS, WAIT_FOR_SINGLE_OBJECT,
    };
    use crate::units::platform::*;

    #[test]
    fn thread_local_storage_allocates_stores_and_frees() {
        let mut e = Engine::new();
        let a = tls_alloc(&mut e);
        let b = tls_alloc(&mut e);
        assert_eq!((a, b), (0, 1));
        assert_eq!(tls_get_value(&mut e, b), 0, "unset reads 0");
        assert_eq!(tls_set_value(&mut e, b, 0x1234), 1);
        assert_eq!(tls_get_value(&mut e, b), 0x1234);
        assert_eq!(tls_set_value(&mut e, 2000, 1), 0, "past the last index");
        assert_eq!(tls_free(&mut e, a), 1);
        assert_eq!(tls_free(&mut e, a), 0, "already free");
        // The freed index is handed out again, its value gone.
        assert_eq!(tls_alloc(&mut e), 0);
        assert_eq!(tls_get_value(&mut e, 0), 0);
        assert_eq!(tls_get_value(&mut e, b), 0x1234);
    }

    #[test]
    fn handles_are_small_distinct_and_closed_once() {
        let mut e = kernel_engine();
        let a = call(&mut e, CREATE_EVENT_A, &[0, 1, 0, 0]);
        let b = call(&mut e, CREATE_SEMAPHORE_A, &[0, 0, 1, 0]);
        assert_eq!((a, b), (4, 8));
        assert_eq!(
            e.kernel.object(b),
            Some(&KernelObject::Semaphore {
                count: 0,
                maximum: 1
            })
        );
        assert_eq!(call(&mut e, CLOSE_HANDLE, &[a]), 1);
        assert_eq!(e.kernel.object(a), None);
        assert_eq!(call(&mut e, CLOSE_HANDLE, &[a]), 0, "already closed");
        assert_eq!(call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[a, 0]), WAIT_FAILED);
        assert_eq!(call(&mut e, SET_EVENT, &[a]), 0);
        // Handles are not reused.
        assert_eq!(call(&mut e, CREATE_EVENT_A, &[0, 0, 0, 0]), 12);
    }

    #[test]
    fn auto_reset_event_is_consumed_by_a_wait_manual_reset_is_not() {
        let mut e = kernel_engine();
        let auto = call(&mut e, CREATE_EVENT_A, &[0, 0, 1, 0]);
        assert_eq!(call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[auto, INFINITE]), 0);
        assert_eq!(
            call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[auto, 100]),
            WAIT_TIMEOUT
        );
        assert_eq!(call(&mut e, SET_EVENT, &[auto]), 1);
        assert_eq!(call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[auto, 0]), 0);

        let manual = call(&mut e, CREATE_EVENT_A, &[0, 1, 0, 0]);
        assert_eq!(
            call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[manual, 0]),
            WAIT_TIMEOUT
        );
        assert_eq!(call(&mut e, SET_EVENT, &[manual]), 1);
        assert_eq!(call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[manual, INFINITE]), 0);
        assert_eq!(call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[manual, INFINITE]), 0);
        assert_eq!(call(&mut e, RESET_EVENT, &[manual]), 1);
        assert_eq!(
            call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[manual, 0]),
            WAIT_TIMEOUT
        );
        // Not an event.
        let s = call(&mut e, CREATE_SEMAPHORE_A, &[0, 1, 1, 0]);
        assert_eq!(call(&mut e, RESET_EVENT, &[s]), 0);
    }

    #[test]
    fn semaphore_counts_waits_and_releases() {
        let mut e = kernel_engine();
        e.mem.map(0x1000, 0x1000);
        let s = call(&mut e, CREATE_SEMAPHORE_A, &[0, 1, 2, 0]);
        assert_eq!(call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[s, INFINITE]), 0);
        assert_eq!(call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[s, 0]), WAIT_TIMEOUT);
        e.mem.set_i32(0x1000, -5);
        assert_eq!(call(&mut e, RELEASE_SEMAPHORE, &[s, 2, 0x1000]), 1);
        assert_eq!(e.mem.i32(0x1000), 0, "previous count");
        // Past the maximum, or a count that is not positive: no change.
        assert_eq!(call(&mut e, RELEASE_SEMAPHORE, &[s, 1, 0]), 0);
        assert_eq!(call(&mut e, RELEASE_SEMAPHORE, &[s, 0, 0]), 0);
        assert_eq!(
            e.kernel.object(s),
            Some(&KernelObject::Semaphore {
                count: 2,
                maximum: 2
            })
        );
        assert_eq!(call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[s, 0]), 0);
        assert_eq!(call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[s, 0]), 0);
        assert_eq!(call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[s, 0]), WAIT_TIMEOUT);
        // Counts Windows rejects.
        assert_eq!(call(&mut e, CREATE_SEMAPHORE_A, &[0, 3, 2, 0]), 0);
        assert_eq!(call(&mut e, CREATE_SEMAPHORE_A, &[0, 0, 0, 0]), 0);
        // Not a semaphore.
        let ev = call(&mut e, CREATE_EVENT_A, &[0, 0, 0, 0]);
        assert_eq!(call(&mut e, RELEASE_SEMAPHORE, &[ev, 1, 0]), 0);
    }

    #[test]
    #[should_panic(
        expected = "WaitForSingleObject(handle 0x4, INFINITE) would block forever on a semaphore count 0 (maximum 1)"
    )]
    fn infinite_wait_on_an_empty_semaphore_stops() {
        let mut e = kernel_engine();
        let s = call(&mut e, CREATE_SEMAPHORE_A, &[0, 0, 1, 0]);
        call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[s, INFINITE]);
    }

    #[test]
    #[should_panic(
        expected = "WaitForSingleObject(handle 0x4, INFINITE) would block forever on a manual-reset event not signalled"
    )]
    fn infinite_wait_on_an_unsignalled_event_stops() {
        let mut e = kernel_engine();
        let ev = call(&mut e, CREATE_EVENT_A, &[0, 1, 0, 0]);
        call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[ev, INFINITE]);
    }

    #[test]
    #[should_panic(expected = "named kernel objects are not provided")]
    fn named_events_stop() {
        let mut e = kernel_engine();
        call(&mut e, CREATE_EVENT_A, &[0, 0, 0, 0x0100_0000]);
    }

    /// The main window's handle is an open object that nothing waits on.
    #[test]
    fn the_main_window_is_a_handle() {
        let mut e = kernel_engine();
        let window = create_window(&mut e);
        assert_ne!(window, 0);
        assert_eq!(e.kernel.object(window), Some(&KernelObject::Window));
        assert!(!signalled(&e, window));
        assert_eq!(
            call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[window, 0]),
            WAIT_TIMEOUT
        );
        assert_eq!(call(&mut e, CLOSE_HANDLE, &[window]), 1);
    }

    #[test]
    fn suspended_thread_is_recorded_prioritized_and_closed() {
        let mut e = kernel_engine();
        e.mem.map(0x1000, 0x1000);
        assert_eq!(call(&mut e, GET_CURRENT_THREAD, &[]), CURRENT_THREAD);
        let t = call(
            &mut e,
            CREATE_THREAD,
            &[0, 0x1_0000, 0x00aa_64d0, 0x4444, CREATE_SUSPENDED, 0x1000],
        );
        assert_eq!(t, 4);
        assert_eq!(e.mem.u32(0x1000), MAIN_THREAD_ID + 1);
        assert_eq!(
            e.kernel.object(t),
            Some(&KernelObject::Thread {
                start: 0x00aa_64d0,
                parameter: 0x4444,
                id: MAIN_THREAD_ID + 1,
                suspend_count: 1,
                x87_control_word: 0x027f,
            })
        );
        assert_eq!(call(&mut e, SET_THREAD_PRIORITY, &[t, -1i32 as u32]), 1);
        assert_eq!(call(&mut e, SET_THREAD_PRIORITY, &[CURRENT_THREAD, 2]), 1);
        assert_eq!(call(&mut e, SET_THREAD_PRIORITY, &[0x99, 0]), 0);
        assert_eq!(call(&mut e, SET_THREAD_IDEAL_PROCESSOR, &[t, 3]), 0);
        assert_eq!(
            call(&mut e, SET_THREAD_IDEAL_PROCESSOR, &[CURRENT_THREAD, 1]),
            0
        );
        e.kernel.last_error = 0;
        assert_eq!(
            call(&mut e, SET_THREAD_IDEAL_PROCESSOR, &[0x99, 0]),
            u32::MAX
        );
        assert_eq!(e.kernel.last_error, ERROR_INVALID_HANDLE);
        assert_eq!(call(&mut e, RESUME_THREAD, &[CURRENT_THREAD]), 0);
        assert_eq!(call(&mut e, RESUME_THREAD, &[0x99]), 0xffff_ffff);
        // A suspended thread does not run, so it is not signalled.
        assert_eq!(call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[t, 10]), WAIT_TIMEOUT);
        assert_eq!(call(&mut e, CLOSE_HANDLE, &[t]), 1);
    }

    #[test]
    fn a_thread_runs_with_its_own_control_word() {
        let mut e = kernel_engine();
        let t = call(
            &mut e,
            CREATE_THREAD,
            &[0, 0, 0x00aa_64d0, 0x4444, CREATE_SUSPENDED, 0],
        );
        // The main thread at 24-bit precision, the new thread at its default.
        crate::units::crt::set_x87_control_word(&mut e, 0x007f);
        let one_third = |_: &mut Engine| crate::x87::x87_div(1.0, 3.0);
        assert_eq!(one_third(&mut e), f64::from(1.0f32 / 3.0));
        let (word, value) = run_as_thread(&mut e, t, |e| {
            let word = crate::units::crt::x87_control_word(e);
            let value = one_third(e);
            // The thread changes its own word (round down).
            crate::units::crt::ctrlfp(e, 0x0400, 0x0c00);
            (word, value)
        });
        assert_eq!(word, 0x027f);
        assert_eq!(value, 1.0 / 3.0);
        assert_eq!(crate::units::crt::x87_control_word(&mut e), 0x007f);
        assert_eq!(crate::x87::control_word(), 0x007f);
        assert!(matches!(
            e.kernel.object(t),
            Some(KernelObject::Thread {
                x87_control_word: 0x067f,
                ..
            })
        ));
    }

    fn logged(e: &Engine) -> Vec<(u32, u32)> {
        let n = e.mem.u32(0x2ff0);
        (0..n)
            .map(|i| (e.mem.u32(0x2000 + 4 * i), e.mem.u32(0x2800 + 4 * i)))
            .collect()
    }

    /// A worker for [`allocations_per_operation_of_a_thread_switch`]: for ever, waits on the
    /// semaphore in 0x2f20, keeps its OS thread's allocation count in 0x2f28, sets the event in
    /// 0x2f24.
    fn ping_thread(e: &mut Engine, _: &[u32]) -> Ret {
        loop {
            let start = e.mem.u32(0x2f20);
            assert_eq!(wait_for_single_object(e, start, INFINITE), WAIT_OBJECT_0);
            e.mem.set_u64(0x2f28, crate::alloc_count::made());
            let done = e.mem.u32(0x2f24);
            set_event(e, done);
        }
    }

    /// Not a check: the host heap allocations of one round of a worker thread kicked by the main
    /// thread and waited for (two switches), on each side, for the frame-rate work (`cargo test
    /// --release -p engine-core --lib allocations_per -- --ignored --nocapture`).
    #[test]
    #[ignore]
    fn allocations_per_operation_of_a_thread_switch() {
        use crate::alloc_count::{per_run, row, Per};
        let mut e = thread_engine();
        e.register(0x00ab_0900, ping_thread);
        let start = call(&mut e, CREATE_SEMAPHORE_A, &[0, 0, 1, 0]);
        let done = call(&mut e, CREATE_EVENT_A, &[0, 0, 0, 0]);
        e.mem.set_u32(0x2f20, start);
        e.mem.set_u32(0x2f24, done);
        call(&mut e, CREATE_THREAD, &[0, 0, 0x00ab_0900, 0, 0, 0]);
        let round = |e: &mut Engine| {
            assert_eq!(call(e, RELEASE_SEMAPHORE, &[start, 1, 0]), 1);
            assert_eq!(
                call(e, WAIT_FOR_SINGLE_OBJECT, &[done, INFINITE]),
                WAIT_OBJECT_0
            );
        };
        for _ in 0..100 {
            round(&mut e);
        }
        let before = e.mem.u64(0x2f28);
        let main = per_run(1000, || round(&mut e));
        let worker = Per {
            allocations: (e.mem.u64(0x2f28) - before) as f64 / 1001.0,
            ns: main.ns,
        };
        row("thread switch round, main thread's side", main);
        row(
            "thread switch round, worker thread's side (same round)",
            worker,
        );
    }

    /// A thread that takes the critical section at 0x2e00, gives up its turn while it holds
    /// it, then leaves it.
    fn locking_thread(e: &mut Engine, a: &[u32]) -> Ret {
        enter_critical_section(e, Ptr::new(0x2e00));
        log(e, a[0]);
        sleep(e, 0);
        log(e, a[0] + 1);
        leave_critical_section(e, Ptr::new(0x2e00));
        Ret::default()
    }

    #[test]
    fn a_critical_section_held_by_another_thread_makes_the_main_thread_wait() {
        let mut e = thread_engine();
        e.register(0x00ab_0600, locking_thread);
        let t = call(&mut e, CREATE_THREAD, &[0, 0, 0x00ab_0600, 20, 0, 0]);
        // A switch point lets the thread take the section and give up its turn.
        sleep(&mut e, 0);
        assert_eq!(logged(&e), [(20, 2)]);
        // The main thread waits for it to leave before it gets the section.
        enter_critical_section(&mut e, Ptr::new(0x2e00));
        log(&mut e, 30);
        assert_eq!(logged(&e), [(20, 2), (21, 2), (30, MAIN_THREAD_ID)]);
        // The owner may enter again; it leaves as many times.
        enter_critical_section(&mut e, Ptr::new(0x2e00));
        assert_eq!(try_enter_critical_section(&mut e, Ptr::new(0x2e00)), 1);
        for _ in 0..3 {
            leave_critical_section(&mut e, Ptr::new(0x2e00));
        }
        assert_eq!(
            call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[t, INFINITE]),
            WAIT_OBJECT_0
        );
    }

    #[test]
    fn a_created_thread_runs_at_the_next_switch_point_and_waits_its_turn() {
        let mut e = thread_engine();
        // The scheme before: a signal switches nothing.
        e.kernel.threads.scheme = crate::thread_host::Scheme::SLICE;
        let ev = call(&mut e, CREATE_EVENT_A, &[0, 0, 0, 0]);
        e.mem.set_u32(0x2f00, ev);
        let done = call(&mut e, CREATE_EVENT_A, &[0, 1, 0, 0]);
        let t = call(&mut e, CREATE_THREAD, &[0, 0, 0x00ab_0000, 10, 0, 0]);
        // Created running, but it runs only at a switch point.
        assert!(logged(&e).is_empty());
        // The main thread's wait with a timeout is a switch point: the thread
        // runs up to its own wait, and the main thread's wait times out.
        assert_eq!(
            call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[done, 0]),
            WAIT_TIMEOUT
        );
        assert_eq!(logged(&e), [(10, 2)]);
        // SetEvent wakes it at the next switch point: waiting on its handle.
        assert_eq!(call(&mut e, SET_EVENT, &[ev]), 1);
        assert_eq!(logged(&e).len(), 1);
        assert_eq!(
            call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[t, INFINITE]),
            WAIT_OBJECT_0
        );
        assert_eq!(logged(&e), [(10, 2), (11, 2)]);
        // The main thread is itself again.
        assert_eq!(get_current_thread_id(&mut e), MAIN_THREAD_ID);
        assert!(matches!(
            crate::thread_host::by_handle(&mut e, t).unwrap().state,
            crate::thread_host::RunState::Finished { code: 0x77 }
        ));
    }

    /// A worker kicked as the AI linear task threads are (`008c78c0` releases each one's start
    /// semaphore): waits on the semaphore in 0x2f04, logs `parameter`, then sets the event in
    /// 0x2f08 (as `008c79e0` does for the other worker).
    fn kicked_thread(e: &mut Engine, a: &[u32]) -> Ret {
        let start = e.mem.u32(0x2f04);
        assert_eq!(wait_for_single_object(e, start, INFINITE), WAIT_OBJECT_0);
        log(e, a[0]);
        let next = e.mem.u32(0x2f08);
        set_event(e, next);
        Ret::default()
    }

    /// A worker that waits on the event in 0x2f08, then logs `parameter`.
    fn chained_thread(e: &mut Engine, a: &[u32]) -> Ret {
        let ev = e.mem.u32(0x2f08);
        assert_eq!(wait_for_single_object(e, ev, INFINITE), WAIT_OBJECT_0);
        log(e, a[0]);
        Ret::default()
    }

    /// Two workers waiting (the chained one made first), the kick from the main thread, then
    /// the main thread logs 50: what was logged. The engine stays where it is (the
    /// coroutines hold its address).
    fn kick(e: &mut Engine, scheme: crate::thread_host::Scheme, delay: u64) -> Vec<(u32, u32)> {
        e.kernel.threads.scheme = scheme;
        e.kernel.threads.wake_delay = delay;
        e.register(0x00ab_0700, kicked_thread);
        e.register(0x00ab_0710, chained_thread);
        let start = call(e, CREATE_SEMAPHORE_A, &[0, 0, 1, 0]);
        let next = call(e, CREATE_EVENT_A, &[0, 1, 0, 0]);
        e.mem.set_u32(0x2f04, start);
        e.mem.set_u32(0x2f08, next);
        call(e, CREATE_THREAD, &[0, 0, 0x00ab_0710, 40, 0, 0]);
        call(e, CREATE_THREAD, &[0, 0, 0x00ab_0700, 30, 0, 0]);
        // A switch point: both run up to their waits.
        call(e, SLEEP, &[0]);
        assert!(logged(e).is_empty());
        assert_eq!(call(e, RELEASE_SEMAPHORE, &[start, 1, 0]), 1);
        log(e, 50);
        logged(e)
    }

    #[test]
    fn a_signal_from_the_main_thread_runs_the_threads_it_wakes_first() {
        use crate::thread_host::Scheme;
        // `WAKE` with no delay: the kicked worker runs inside the signalling call, and the
        // worker it woke in the next round (made earlier, so not in the first).
        let mut e = thread_engine();
        let seen = kick(&mut e, Scheme::WAKE, 0);
        assert_eq!(seen, [(30, 3), (40, 2), (50, MAIN_THREAD_ID)]);
        // With a delay of 2 calls: main's next steps come first; the workers run at its first
        // platform call after the delay (the third `GetCurrentThread`).
        let mut e = thread_engine();
        let seen = kick(&mut e, Scheme::WAKE, 2);
        assert_eq!(seen, [(50, MAIN_THREAD_ID)]);
        call(&mut e, GET_CURRENT_THREAD, &[]);
        call(&mut e, GET_CURRENT_THREAD, &[]);
        assert_eq!(logged(&e), [(50, MAIN_THREAD_ID)]);
        call(&mut e, GET_CURRENT_THREAD, &[]);
        assert_eq!(logged(&e), [(50, MAIN_THREAD_ID), (30, 3), (40, 2)]);
        assert!(!e.kernel.threads.wake_pending);
        // `SLICE`: main goes on first; the workers run at its next switch point.
        let mut e = thread_engine();
        let seen = kick(&mut e, Scheme::SLICE, 0);
        assert_eq!(seen, [(50, MAIN_THREAD_ID)]);
        // One pass in creation order: the chained worker comes before the one that wakes it,
        // so it waits for the pass after.
        call(&mut e, SLEEP, &[0]);
        assert_eq!(logged(&e), [(50, MAIN_THREAD_ID), (30, 3)]);
        call(&mut e, SLEEP, &[0]);
        assert_eq!(logged(&e), [(50, MAIN_THREAD_ID), (30, 3), (40, 2)]);
    }

    /// A plain (non-platform) function: counts its calls in 0x2f10.
    const PLAIN: u32 = 0x00ab_0800;

    /// Ten rounds of ten plain calls and one platform call (`GetCurrentThread`), with a wait
    /// on the (signalled) event in 0x2f14 after the fourth round: a blocking call that does
    /// not block.
    fn counting_thread(e: &mut Engine, _: &[u32]) -> Ret {
        for round in 0..10 {
            for _ in 0..10 {
                e.call(PLAIN, &[]);
            }
            e.call(GET_CURRENT_THREAD, &[]);
            if round == 3 {
                let ev = e.mem.u32(0x2f14);
                e.call(WAIT_FOR_SINGLE_OBJECT, &[ev, INFINITE]);
            }
        }
        Ret::default()
    }

    /// Only plain calls, 300 of them.
    fn plain_thread(e: &mut Engine, _: &[u32]) -> Ret {
        for _ in 0..300 {
            e.call(PLAIN, &[]);
        }
        Ret::default()
    }

    /// The plain calls the thread at `start` had made when its first turn (slices of `slice`
    /// calls) ended; it then runs to its end with `total` plain calls.
    fn first_turn_end(
        switch_at: crate::thread_host::SwitchAt,
        slice: u64,
        start: u32,
        total: u32,
    ) -> u32 {
        let mut e = thread_engine();
        e.kernel.threads.scheme.switch_at = switch_at;
        e.register(PLAIN, |e, _| {
            let n = e.mem.u32(0x2f10);
            e.mem.set_u32(0x2f10, n + 1);
            Ret::default()
        });
        e.register(0x00ab_0810, counting_thread);
        e.register(0x00ab_0820, plain_thread);
        let ev = call(&mut e, CREATE_EVENT_A, &[0, 1, 1, 0]);
        e.mem.set_u32(0x2f14, ev);
        crate::thread_host::start_slicing(&mut e, slice);
        let t = call(&mut e, CREATE_THREAD, &[0, 0, start, 0, 0, 0]);
        call(&mut e, SLEEP, &[0]);
        let at = e.mem.u32(0x2f10);
        assert!(matches!(
            crate::thread_host::by_handle(&mut e, t).unwrap().state,
            crate::thread_host::RunState::Sleeping { .. }
        ));
        assert_eq!(e.kernel.threads.preempted, 1);
        assert_eq!(
            call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[t, INFINITE]),
            WAIT_OBJECT_0
        );
        assert_eq!(e.mem.u32(0x2f10), total);
        at
    }

    #[test]
    fn after_its_slice_a_thread_gives_up_its_turn_where_the_scheme_says() {
        use crate::thread_host::SwitchAt;
        // Calls of the turn: 1 the start function, 2-11 plain, 12 the platform call, 13-22
        // plain, 23 platform, 24-33 plain, 34 platform, 35-44 plain, 45 platform, 46 the wait.
        // The 26th call finds the slice of 25 used up.
        // `Blocking` (the default): the turn ends before the wait, after 40 plain calls.
        assert_eq!(first_turn_end(SwitchAt::Blocking, 25, 0x00ab_0810, 100), 40);
        // `Platform`: before the next platform call (the 34th), after 30 plain calls.
        assert_eq!(first_turn_end(SwitchAt::Platform, 25, 0x00ab_0810, 100), 30);
        // `Any`: at the 26th call itself, in the middle of a round.
        assert_eq!(first_turn_end(SwitchAt::Any, 25, 0x00ab_0810, 100), 22);
    }

    #[test]
    fn a_turn_without_a_blocking_call_ends_at_the_hard_cap() {
        use crate::thread_host::{SwitchAt, HARD_CAP_SLICES};
        // Slices of 2: the start function and one plain call use the first; the turn goes on
        // to 50 slices in all, so it ends after 100 plain calls.
        assert_eq!(
            first_turn_end(SwitchAt::Blocking, 2, 0x00ab_0820, 300),
            (2 * HARD_CAP_SLICES) as u32
        );
    }

    /// A thread that waits 100 ms on the event in 0x2f00, then logs the answer and the clock.
    fn timed_thread(e: &mut Engine, _: &[u32]) -> Ret {
        let ev = e.mem.u32(0x2f00);
        let answer = wait_for_single_object(e, ev, 100);
        log(e, answer);
        let now = tick_count(e);
        log(e, now);
        Ret::default()
    }

    #[test]
    fn a_game_threads_timed_wait_times_out_at_its_deadline() {
        let mut e = thread_engine();
        e.register(0x00ab_0900, timed_thread);
        let ev = call(&mut e, CREATE_EVENT_A, &[0, 1, 0, 0]);
        e.mem.set_u32(0x2f00, ev);
        e.clock_ms = 1000;
        call(&mut e, CREATE_THREAD, &[0, 0, 0x00ab_0900, 0, 0, 0]);
        call(&mut e, SLEEP, &[0]);
        // Before its deadline it still waits.
        e.clock_ms = 1099;
        call(&mut e, SLEEP, &[0]);
        assert!(logged(&e).is_empty());
        // At it, it times out.
        e.clock_ms = 1100;
        call(&mut e, SLEEP, &[0]);
        assert_eq!(logged(&e), [(WAIT_TIMEOUT, 2), (1100, 2)]);
        // With main waiting and nothing else able to run, the clock jumps to the deadline.
        let t = call(&mut e, CREATE_THREAD, &[0, 0, 0x00ab_0900, 0, 0, 0]);
        assert_eq!(
            call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[t, INFINITE]),
            WAIT_OBJECT_0
        );
        assert_eq!(logged(&e)[2..], [(WAIT_TIMEOUT, 3), (1200, 3)]);
    }

    #[test]
    fn under_the_slice_scheme_a_game_threads_timed_wait_goes_on_only_when_signalled() {
        let mut e = thread_engine();
        e.kernel.threads.scheme = crate::thread_host::Scheme::SLICE;
        e.register(0x00ab_0900, timed_thread);
        let ev = call(&mut e, CREATE_EVENT_A, &[0, 1, 0, 0]);
        e.mem.set_u32(0x2f00, ev);
        e.clock_ms = 1000;
        call(&mut e, CREATE_THREAD, &[0, 0, 0x00ab_0900, 0, 0, 0]);
        call(&mut e, SLEEP, &[0]);
        e.clock_ms = 5000;
        call(&mut e, SLEEP, &[0]);
        assert!(logged(&e).is_empty());
        call(&mut e, SET_EVENT, &[ev]);
        assert!(logged(&e).is_empty());
        call(&mut e, SLEEP, &[0]);
        assert_eq!(logged(&e), [(WAIT_OBJECT_0, 2), (5000, 2)]);
    }

    /// A thread that stores its id + 0x100 in TLS slot 0 and its TLS block at 0x2f20 + 4 *
    /// `parameter`, waits on the event at 0x2f00 + 4 * `parameter`, then logs its TLS slot 0,
    /// whether its TLS block is still its own, and whether the x87 control register holds its
    /// own word (each with its thread id).
    fn tls_thread(e: &mut Engine, a: &[u32]) -> Ret {
        let id = get_current_thread_id(e);
        tls_set_value(e, 0, id + 0x100);
        let block = e.tls();
        e.mem.set_u32(0x2f20 + 4 * a[0], block);
        let ev = e.mem.u32(0x2f00 + 4 * a[0]);
        assert_eq!(wait_for_single_object(e, ev, INFINITE), WAIT_OBJECT_0);
        let value = tls_get_value(e, 0);
        log(e, value);
        let own = e.tls() == e.mem.u32(0x2f20 + 4 * a[0]);
        log(e, u32::from(own));
        let word = crate::x87::control_word() == crate::units::crt::x87_control_word(e);
        log(e, u32::from(word));
        Ret::default()
    }

    /// A thread run because the main thread woke it ([`crate::thread_host::request_wake`]),
    /// inside the signalling call or after the delay, sees its own TLS slot values, TLS block,
    /// thread id and control word, as at any switch; the main thread keeps its own.
    #[test]
    fn a_thread_run_on_wake_sees_its_own_tls_id_and_control_word() {
        for delay in [0u64, 3] {
            let mut e = thread_engine();
            e.kernel.threads.wake_delay = delay;
            e.register(0x00ab_0a00, tls_thread);
            assert_eq!(tls_alloc(&mut e), 0);
            tls_set_value(&mut e, 0, 0x1111);
            let main_block = e.tls();
            direct3d_device_created(&mut e, 0);
            for slot in 0..2 {
                let ev = call(&mut e, CREATE_EVENT_A, &[0, 1, 0, 0]);
                e.mem.set_u32(0x2f00 + 4 * slot, ev);
                call(&mut e, CREATE_THREAD, &[0, 0, 0x00ab_0a00, slot, 0, 0]);
            }
            call(&mut e, SLEEP, &[0]);
            assert!(logged(&e).is_empty());
            // Wake the second thread (id 3) only.
            let ev = e.mem.u32(0x2f04);
            call(&mut e, SET_EVENT, &[ev]);
            if delay != 0 {
                for _ in 0..delay {
                    call(&mut e, GET_CURRENT_THREAD, &[]);
                }
                assert!(logged(&e).is_empty(), "not before the delay is over");
                call(&mut e, GET_CURRENT_THREAD, &[]);
            }
            assert_eq!(logged(&e), [(0x103, 3), (1, 3), (1, 3)], "delay {delay}");
            // The main thread is itself again.
            assert_eq!(get_current_thread_id(&mut e), MAIN_THREAD_ID);
            assert_eq!(tls_get_value(&mut e, 0), 0x1111);
            assert_eq!(e.tls(), main_block);
            assert_eq!(crate::x87::control_word(), 0x007f);
            // The other thread still waits.
            let other = e.mem.u32(0x2f00);
            call(&mut e, SET_EVENT, &[other]);
            call(&mut e, SLEEP, &[0]);
            assert_eq!(logged(&e)[3..], [(0x102, 2), (1, 2), (1, 2)]);
        }
    }

    /// A thread that logs `parameter`, gives up its turn (`Sleep(0)`, as a spin lock's backoff
    /// does), then logs `parameter + 1`.
    fn yielding_thread(e: &mut Engine, a: &[u32]) -> Ret {
        log(e, a[0]);
        sleep(e, 0);
        log(e, a[0] + 1);
        Ret::default()
    }

    /// Main gives the thread a turn (it logs 60 and `Sleep(0)`s), then makes `GetCurrentThread`
    /// calls; answers what was logged after 2 and after 3 of them.
    fn parked(scheme: crate::thread_host::Scheme) -> (Vec<(u32, u32)>, Vec<(u32, u32)>) {
        let mut e = thread_engine();
        e.kernel.threads.scheme = scheme;
        e.kernel.threads.wake_delay = 2;
        e.register(0x00ab_0b00, yielding_thread);
        let t = call(&mut e, CREATE_THREAD, &[0, 0, 0x00ab_0b00, 60, 0, 0]);
        call(&mut e, SLEEP, &[0]);
        assert_eq!(logged(&e), [(60, 2)]);
        call(&mut e, GET_CURRENT_THREAD, &[]);
        call(&mut e, GET_CURRENT_THREAD, &[]);
        let after_two = logged(&e);
        call(&mut e, GET_CURRENT_THREAD, &[]);
        let after_three = logged(&e);
        assert_eq!(
            call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[t, INFINITE]),
            WAIT_OBJECT_0
        );
        (after_two, after_three)
    }

    /// A thread left runnable while main runs on (here after its `Sleep(0)`) gets its turn
    /// after main's wake delay, at main's next platform call, not only at main's next
    /// blocking call (p187).
    #[test]
    fn a_thread_parked_runnable_runs_after_the_wake_delay() {
        use crate::thread_host::Scheme;
        let (two, three) = parked(Scheme::WAKE);
        assert_eq!(two, [(60, 2)]);
        assert_eq!(three, [(60, 2), (61, 2)]);
        // `SLICE`: it waits for main's next switch point.
        let (two, three) = parked(Scheme::SLICE);
        assert_eq!(two, [(60, 2)]);
        assert_eq!(three, [(60, 2)]);
    }

    /// Each switch is in the trace: main to the thread and back, with both ids.
    #[test]
    fn the_trace_marks_thread_switches() {
        use crate::thread_host::TRACE_SWITCH;
        let mut e = thread_engine();
        e.register(0x00ab_0b00, yielding_thread);
        e.set_trace(Some(Default::default()));
        call(&mut e, CREATE_THREAD, &[0, 0, 0x00ab_0b00, 60, 0, 0]);
        call(&mut e, SLEEP, &[0]);
        let switches: Vec<(Vec<u32>, u32)> = e
            .trace()
            .unwrap()
            .iter()
            .filter(|(addr, _, _)| *addr == TRACE_SWITCH)
            .map(|(_, words, eax)| (words.clone(), *eax))
            .collect();
        assert_eq!(
            switches,
            [
                (vec![MAIN_THREAD_ID, 2], 2),
                (vec![2, MAIN_THREAD_ID], MAIN_THREAD_ID)
            ]
        );
    }

    /// A game thread's start function that records its control word (0x2100)
    /// and its 1/3 (0x2108, `x87_div`), sets round down on itself, waits on
    /// the event in `0x2f00`, then records its word again (0x2104).
    fn precision_thread(e: &mut Engine, _: &[u32]) -> Ret {
        let word = crate::units::crt::x87_control_word(e);
        e.mem.set_u32(0x2100, u32::from(word));
        let third = crate::x87::x87_div(1.0, 3.0);
        e.mem.set_u64(0x2108, third.to_bits());
        crate::units::crt::ctrlfp(e, 0x0400, 0x0c00);
        let ev = e.mem.u32(0x2f00);
        assert_eq!(wait_for_single_object(e, ev, INFINITE), WAIT_OBJECT_0);
        e.mem.set_u32(0x2104, u32::from(crate::x87::control_word()));
        Ret::default()
    }

    /// The thread host's game threads keep their own x87 precision: the AI
    /// linear task threads at 0x027F (53-bit) while the main thread is at
    /// 0x007F once the device exists, each word loaded again when it runs.
    #[test]
    fn a_stepped_game_thread_keeps_its_own_precision() {
        let mut e = thread_engine();
        e.register(0x00ab_0100, precision_thread);
        direct3d_device_created(&mut e, 0);
        let ev = call(&mut e, CREATE_EVENT_A, &[0, 0, 0, 0]);
        e.mem.set_u32(0x2f00, ev);
        let t = call(&mut e, CREATE_THREAD, &[0, 0, 0x00ab_0100, 0, 0, 0]);
        let done = call(&mut e, CREATE_EVENT_A, &[0, 1, 0, 0]);
        assert_eq!(
            call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[done, 0]),
            WAIT_TIMEOUT
        );
        assert_eq!(e.mem.u32(0x2100), 0x027f);
        assert_eq!(f64::from_bits(e.mem.u64(0x2108)), 1.0 / 3.0);
        // Back on the main thread: 24-bit.
        assert_eq!(crate::x87::control_word(), 0x007f);
        assert_eq!(crate::x87::x87_div(1.0, 3.0), f64::from(1.0f32 / 3.0));
        call(&mut e, SET_EVENT, &[ev]);
        assert_eq!(
            call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[t, INFINITE]),
            WAIT_OBJECT_0
        );
        // The thread's own change (round down) came back with it.
        assert_eq!(e.mem.u32(0x2104), 0x067f);
        assert_eq!(crate::units::crt::x87_control_word(&mut e), 0x007f);
    }

    #[test]
    fn two_threads_take_turns_in_creation_order() {
        let mut e = thread_engine();
        let ev = call(&mut e, CREATE_EVENT_A, &[0, 1, 0, 0]);
        e.mem.set_u32(0x2f00, ev);
        let a = call(&mut e, CREATE_THREAD, &[0, 0, 0x00ab_0000, 10, 0, 0]);
        let b = call(
            &mut e,
            CREATE_THREAD,
            &[0, 0, 0x00ab_0000, 20, CREATE_SUSPENDED, 0],
        );
        assert_eq!(call(&mut e, RESUME_THREAD, &[b]), 1);
        call(&mut e, SLEEP, &[0]);
        assert_eq!(logged(&e), [(10, 2), (20, 3)]);
        // A manual-reset event lets both go on, in creation order.
        call(&mut e, SET_EVENT, &[ev]);
        e.mem.set_u32(0x2e00, a);
        e.mem.set_u32(0x2e04, b);
        assert_eq!(
            call(&mut e, WAIT_FOR_MULTIPLE_OBJECTS, &[2, 0x2e00, 1, INFINITE]),
            WAIT_OBJECT_0
        );
        assert_eq!(logged(&e), [(10, 2), (20, 3), (11, 2), (21, 3)]);
    }

    #[test]
    fn each_thread_has_its_own_tls_block_and_slot_values() {
        let mut e = thread_engine();
        let index = tls_alloc(&mut e);
        tls_set_value(&mut e, index, 0x1111);
        let main_block = e.tls();
        e.register(0x00ab_0100, |e, _| {
            let block = e.tls();
            Ret {
                eax: block,
                edx: tls_get_value(e, 0),
                ..Ret::default()
            }
        });
        let t = call(&mut e, CREATE_THREAD, &[0, 0, 0x00ab_0100, 0, 0, 0]);
        call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[t, INFINITE]);
        let crate::thread_host::RunState::Finished { code } =
            crate::thread_host::by_handle(&mut e, t).unwrap().state
        else {
            panic!("not finished")
        };
        assert_ne!(code, main_block, "its own block");
        assert_eq!(e.tls(), main_block);
        assert_eq!(tls_get_value(&mut e, index), 0x1111);
    }

    #[test]
    fn a_throw_on_another_game_thread_is_not_caught_by_a_region_open_on_main() {
        use crate::cxx_exception::{self, try_catch, Thrown};
        let mut e = thread_engine();
        // The thread's parameter: the object and its `ThrowInfo`.
        e.register(0x00ab_0300, |e, a| {
            let (object, info) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
            cxx_exception::throw(e, object, info)
        });
        let info = e.mem.alloc(0x10);
        cxx_exception::write_throw_info(&mut e, info, 0, &[cxx_exception::STD_EXCEPTION_NAME]);
        let object = e.mem.alloc(0xc);
        let parameter = e.mem.alloc(8);
        e.mem.set_u32(parameter, object);
        e.mem.set_u32(parameter + 4, info);
        let t = call(&mut e, CREATE_THREAD, &[0, 0, 0x00ab_0300, parameter, 0, 0]);
        // Main waits inside a try region; the thread throws with none open on its own OS thread.
        let stop = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            try_catch(
                &mut e,
                |e| {
                    call(e, WAIT_FOR_SINGLE_OBJECT, &[t, INFINITE]);
                },
                |_, _: Thrown| panic!("main's region took another thread's throw"),
            )
        }))
        .unwrap_err();
        let text = stop.downcast_ref::<String>().cloned().unwrap_or_default();
        assert!(
            text.starts_with("uncaught C++ exception std::exception"),
            "{text}"
        );
        assert!(text.contains("in game thread 2, start 00ab0300"), "{text}");
    }

    #[test]
    fn a_stopped_thread_stops_the_run_that_switched_to_it() {
        let mut e = thread_engine();
        e.register(0x00ab_0200, |e, _| e.call(0x00ab_cdef, &[]));
        let t = call(&mut e, CREATE_THREAD, &[0, 0, 0x00ab_0200, 0, 0, 0]);
        let stop = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[t, INFINITE]);
        }))
        .unwrap_err();
        let text = stop.downcast_ref::<String>().cloned().unwrap_or_default();
        assert!(text.starts_with("open function 00abcdef"), "{text}");
        assert!(text.contains("in game thread 2, start 00ab0200"), "{text}");
        // Its handle is signalled now (it ended).
        assert_eq!(call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[t, 0]), WAIT_OBJECT_0);
        assert!(e.call_stack.is_empty() || e.call_stack.iter().all(|&a| a != 0x00ab_0200));
    }

    #[test]
    fn one_clock_sleep_moves_it_and_the_real_clock_adds_passed_time() {
        let mut e = thread_engine();
        e.clock_ms = 1000;
        assert_eq!(tick_count(&mut e), 1000);
        call(&mut e, SLEEP, &[25]);
        assert_eq!(
            tick_count(&mut e),
            1025,
            "Sleep moves the clock by its time"
        );
        let out = e.mem.alloc(8);
        query_performance_counter(&mut e, Ptr::new(out));
        assert_eq!(
            e.mem.u64(out),
            1_025_000,
            "the counter reads the same clock"
        );
        e.start_real_clock();
        std::thread::sleep(std::time::Duration::from_millis(5));
        let later = tick_count(&mut e);
        assert!(later >= 1030, "real time passed: {later}");
        query_performance_counter(&mut e, Ptr::new(out));
        assert!(e.mem.u64(out) >= u64::from(later) * 1000);
    }

    /// A thread that logs the clock, sleeps 50 ms, and does so three times.
    fn sleeping_thread(e: &mut Engine, _: &[u32]) -> Ret {
        for _ in 0..3 {
            let now = tick_count(e);
            log(e, now);
            sleep(e, 50);
        }
        Ret::default()
    }

    #[test]
    fn a_game_threads_sleep_leaves_the_clock_and_waits_for_its_wake_time() {
        let mut e = thread_engine();
        e.register(0x00ab_0500, sleeping_thread);
        e.clock_ms = 1000;
        call(&mut e, CREATE_THREAD, &[0, 0, 0x00ab_0500, 0, 0, 0]);
        // Main's Sleep(0): the thread runs and sleeps; the clock stays.
        call(&mut e, SLEEP, &[0]);
        assert_eq!(
            tick_count(&mut e),
            1000,
            "a game thread's Sleep keeps the clock"
        );
        // Passes before its wake time leave it asleep.
        e.clock_ms = 1049;
        call(&mut e, SLEEP, &[0]);
        assert_eq!(logged(&e).len(), 1);
        // From its wake time it runs again.
        e.clock_ms = 1050;
        call(&mut e, SLEEP, &[0]);
        assert_eq!(
            logged(&e).iter().map(|l| l.0).collect::<Vec<_>>(),
            [1000, 1050]
        );
        // Main's own Sleep moves the clock as before, and the thread runs when due.
        call(&mut e, SLEEP, &[60]);
        assert_eq!(tick_count(&mut e), 1110);
        assert_eq!(
            logged(&e).iter().map(|l| l.0).collect::<Vec<_>>(),
            [1000, 1050, 1110]
        );
    }

    #[test]
    fn with_the_real_clock_mains_sleep_really_waits_and_the_clock_keeps_to_real_time() {
        let mut e = thread_engine();
        e.start_real_clock();
        let start = std::time::Instant::now();
        let before = u64::from(tick_count(&mut e));
        call(&mut e, SLEEP, &[30]);
        let after = u64::from(tick_count(&mut e));
        let real = start.elapsed().as_millis() as u64;
        assert!(real >= 30, "the host waited: {real} ms");
        assert!(
            after - before >= 30,
            "the clock moved on: {}",
            after - before
        );
        assert!(
            after - before <= real + 1,
            "the clock is not ahead of the real time: {} > {real}",
            after - before
        );
    }

    #[test]
    fn main_waiting_while_every_thread_sleeps_jumps_the_clock_to_the_earliest_wake() {
        let mut e = thread_engine();
        e.register(0x00ab_0500, sleeping_thread);
        e.clock_ms = 1000;
        let t = call(&mut e, CREATE_THREAD, &[0, 0, 0x00ab_0500, 0, 0, 0]);
        // Main waits for the thread's end: the clock jumps to each wake time in turn.
        assert_eq!(
            call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[t, INFINITE]),
            WAIT_OBJECT_0
        );
        assert_eq!(
            logged(&e).iter().map(|l| l.0).collect::<Vec<_>>(),
            [1000, 1050, 1100]
        );
        assert_eq!(tick_count(&mut e), 1150);
        // A timed wait on an event nobody sets, with nobody sleeping: the clock jumps to
        // its deadline and it times out.
        let ev = call(&mut e, CREATE_EVENT_A, &[0, 1, 0, 0]);
        assert_eq!(
            call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[ev, 30]),
            WAIT_TIMEOUT
        );
        assert_eq!(tick_count(&mut e), 1180);
    }

    #[test]
    fn get_exit_code_thread_is_still_active_until_the_thread_ends() {
        let mut e = thread_engine();
        e.register(0x00ab_0400, |_, _| 9u32.into_ret());
        let t = call(
            &mut e,
            CREATE_THREAD,
            &[0, 0, 0x00ab_0400, 0, CREATE_SUSPENDED, 0],
        );
        let out = e.mem.alloc(4);
        assert_eq!(call(&mut e, GET_EXIT_CODE_THREAD, &[t, out]), 1);
        assert_eq!(e.mem.u32(out), STILL_ACTIVE);
        call(&mut e, RESUME_THREAD, &[t]);
        assert_eq!(
            call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[t, INFINITE]),
            WAIT_OBJECT_0
        );
        assert_eq!(call(&mut e, GET_EXIT_CODE_THREAD, &[t, out]), 1);
        assert_eq!(e.mem.u32(out), 9);
        assert_eq!(call(&mut e, GET_EXIT_CODE_THREAD, &[0x1234, out]), 0);
        assert_eq!(e.kernel.last_error, ERROR_INVALID_HANDLE);
    }

    #[test]
    fn exit_thread_ends_the_thread_with_its_code() {
        let mut e = thread_engine();
        e.register(0x00ab_0300, |e, _| {
            exit_thread(e, 5);
            unreachable!("ExitThread returned")
        });
        let t = call(&mut e, CREATE_THREAD, &[0, 0, 0x00ab_0300, 0, 0, 0]);
        assert_eq!(
            call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[t, INFINITE]),
            WAIT_OBJECT_0
        );
        assert!(matches!(
            crate::thread_host::by_handle(&mut e, t).unwrap().state,
            crate::thread_host::RunState::Finished { code: 5 }
        ));
    }

    #[test]
    fn tls_slots_have_a_fixed_limit_and_free_clears_all_threads() {
        let mut e = thread_engine();
        let slots = ["TlsAlloc", "TlsFree", "TlsGetValue", "TlsSetValue"];
        let imports: Vec<_> = slots
            .iter()
            .enumerate()
            .map(|(i, name)| crate::exe::Import {
                slot: 0x00ab_1000 + 4 * i as u32,
                dll: "KERNEL32.dll".into(),
                name: (*name).into(),
            })
            .collect();
        assert_eq!(e.register_imports(&imports), 4);
        let [alloc, free, get, set] = [0x00ab_1000, 0x00ab_1004, 0x00ab_1008, 0x00ab_100c];
        assert_eq!(call(&mut e, set, &[1087, 42]), 1);
        assert_eq!(call(&mut e, get, &[1087]), 42);
        assert_eq!(call(&mut e, set, &[1088, 43]), 0);
        for index in 0..1088 {
            assert_eq!(call(&mut e, alloc, &[]), index);
        }
        assert_eq!(call(&mut e, alloc, &[]), u32::MAX);
        assert_eq!(call(&mut e, free, &[1087]), 1);
        assert_eq!(call(&mut e, set, &[2, 17]), 1);
        e.register(0x00ab_1100, |e, a| {
            assert_eq!(call(e, a[0], &[1, 8]), 1);
            assert_eq!(call(e, a[0], &[2, 9]), 1);
            Ret::default()
        });
        let t = call(&mut e, CREATE_THREAD, &[0, 0, 0x00ab_1100, set, 0, 0]);
        assert_eq!(call(&mut e, WAIT_FOR_SINGLE_OBJECT, &[t, u32::MAX]), 0);
        assert_eq!(tls_values_of(&e, 1), [0, 0, 17]);
        assert_eq!(tls_values_of(&e, 2), [0, 8, 9]);
        assert_eq!(call(&mut e, free, &[2]), 1);
        assert_eq!(call(&mut e, alloc, &[]), 2);
        assert_eq!(call(&mut e, get, &[2]), 0);
        assert!(tls_values_of(&e, 1).is_empty());
        assert_eq!(tls_values_of(&e, 2), [0, 8]);
    }
}
