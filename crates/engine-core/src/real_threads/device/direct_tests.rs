use super::*;
use crate::args;
use crate::real_threads::tests::engine_with_imports;
use std::sync::mpsc;

const TIMEOUT: Duration = Duration::from_secs(5);

fn real_engine() -> (Engine, &'static World, impl Fn(&str) -> u32) {
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    force_direct_for_tests();
    let world = e.real.as_ref().expect("real threads").world;
    (e, world, slot)
}

/// One device call with the half's hold: the lock taken again for it and given back.
fn device_call_here(e: &Engine, world: &'static World) {
    let _call = device_call_lock(e, world);
    assert_eq!(
        world.device.depth.load(Ordering::Relaxed),
        2,
        "the call on top of the half's hold"
    );
}

/// The call after a thread began waiting: the hold given up before it, the call under its own
/// lock only.
fn device_call_after_waiter(e: &Engine, world: &'static World) {
    let _call = device_call_lock(e, world);
    assert_eq!(
        world.device.depth.load(Ordering::Relaxed),
        1,
        "its own lock only"
    );
}

/// A thread that takes the device lock once; answers on the channel when it has it.
fn device_taker(world: &'static World) -> (mpsc::Receiver<()>, std::thread::JoinHandle<()>) {
    let (tx, rx) = mpsc::channel();
    let h = std::thread::spawn(move || {
        world.device.lock(world);
        let _ = tx.send(());
        world.device.unlock();
    });
    (rx, h)
}

/// Until a thread waits for the device lock (bounded).
fn until_waiting(world: &World) -> bool {
    let deadline = std::time::Instant::now() + TIMEOUT;
    while world.device.waiters.load(Ordering::SeqCst) == 0 {
        if std::time::Instant::now() > deadline {
            return false;
        }
        std::thread::yield_now();
    }
    true
}

/// The half's first device call takes the hold, and it is kept over the calls after it.
#[test]
fn the_first_device_call_takes_the_hold_and_keeps_it() {
    let (e, world, _) = real_engine();
    assert!(direct_begin(&e));
    assert!(!direct_holds());
    device_call_here(&e, world);
    assert!(direct_holds() && world.device.held_here());
    device_call_here(&e, world);
    device_call_here(&e, world);
    assert!(direct_holds(), "kept with nobody waiting");
    assert_eq!(world.device.depth.load(Ordering::Relaxed), 1);
    direct_end();
    assert!(!direct_holds() && !device_lock_held(&e));
}

/// A Sleep in the half gives the hold back, so another thread gets the device lock while main
/// sleeps; the next half's first device call takes it again.
#[test]
fn a_sleep_gives_the_hold_back() {
    let (mut e, world, slot) = real_engine();
    assert!(direct_begin(&e));
    device_call_here(&e, world);
    device_call_here(&e, world);
    assert!(direct_holds());
    let (got, taker) = device_taker(world);
    let waiting = until_waiting(world);
    e.call(slot("Sleep"), &args![20u32]);
    let in_time = got.recv_timeout(TIMEOUT).is_ok();
    let after = direct_holds();
    direct_end();
    taker.join().expect("the other thread");
    assert!(waiting, "the other thread waits for the device lock");
    assert!(
        in_time,
        "the other thread got the device lock during main's sleep"
    );
    assert!(!after, "given back by the sleep");
    assert!(direct_begin(&e));
    device_call_here(&e, world);
    assert!(direct_holds(), "taken again at the next half's first call");
    direct_end();
    assert!(!device_lock_held(&e));
}

/// Main waiting for the kernel lock another thread holds gives the hold back: a third thread
/// gets the device lock, and only then does the kernel lock's holder let it go.
#[test]
fn waiting_for_the_kernel_lock_gives_the_hold_back() {
    let (e, world, _) = real_engine();
    let kernel_depth = world.kernel.release_all();
    assert!(direct_begin(&e));
    device_call_here(&e, world);
    device_call_here(&e, world);
    assert!(direct_holds());
    let (go_tx, go_rx) = mpsc::channel::<()>();
    let (held_tx, held_rx) = mpsc::channel::<()>();
    let holder = std::thread::spawn(move || {
        world.kernel.lock(world);
        let _ = held_tx.send(());
        // Until the device lock reached the third thread (or the time is up).
        let reached = go_rx.recv_timeout(TIMEOUT).is_ok();
        world.kernel.unlock();
        reached
    });
    held_rx
        .recv_timeout(TIMEOUT)
        .expect("the kernel lock taken");
    let (got, taker) = device_taker(world);
    let waiting = until_waiting(world);
    let forward = std::thread::spawn(move || {
        if got.recv_timeout(TIMEOUT).is_ok() {
            let _ = go_tx.send(());
        }
    });
    // Contended: main leaves guest code to wait for it.
    world.kernel.lock(world);
    let reached = holder.join().expect("the kernel lock's holder");
    let after = direct_holds();
    world.kernel.unlock();
    direct_end();
    forward.join().expect("the forwarder");
    taker.join().expect("the other thread");
    world.kernel.take_again(world, kernel_depth);
    assert!(waiting, "the third thread waits for the device lock");
    assert!(
        reached,
        "the device lock reached the third thread while main waited"
    );
    assert!(!after, "given back by the wait");
}

/// A thread that waits for the device lock gets it at main's next device call: the hold is
/// given up for the rest of the half, and main's later calls in it lock per call.
#[test]
fn a_waiting_thread_gets_the_device_lock_at_the_next_call() {
    let (e, world, _) = real_engine();
    assert!(direct_begin(&e));
    device_call_here(&e, world);
    device_call_here(&e, world);
    assert!(direct_holds());
    let (got, taker) = device_taker(world);
    let waiting = until_waiting(world);
    device_call_after_waiter(&e, world);
    let in_time = got.recv_timeout(TIMEOUT).is_ok();
    let given_up = !direct_holds();
    // Later calls of the half still work, each under its own lock, and the hold is not taken
    // again in this half.
    let mut per_call = true;
    for _ in 0..3 {
        let _call = device_call_lock(&e, world);
        per_call &= world.device.held_here() && world.device.depth.load(Ordering::Relaxed) == 1;
    }
    let again = direct_holds();
    let held_after = world.device.held_here();
    direct_end();
    taker.join().expect("the other thread");
    assert!(waiting, "the other thread waits for the device lock");
    assert!(in_time, "the other thread got the device lock");
    assert!(given_up, "the hold given up for the rest of the half");
    assert!(per_call, "later calls lock per call");
    assert!(!again && !held_after, "not taken again in this half");
    assert!(direct_begin(&e));
    device_call_here(&e, world);
    assert!(direct_holds(), "the next half takes it again");
    direct_end();
    assert!(!device_lock_held(&e));
}

/// The half's end gives the hold back, and so does a panic inside the half (the drawing code's
/// guard, [`DirectHalf`]), also with a device call's lock taken when it panics.
#[test]
fn the_end_and_a_panic_give_the_device_lock_back() {
    let (e, world, _) = real_engine();
    assert!(direct_begin(&e));
    device_call_here(&e, world);
    assert!(device_lock_held(&e));
    direct_end();
    let after_end = (
        device_lock_held(&e),
        world.device.depth.load(Ordering::Relaxed),
    );
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _half = DirectHalf::begin(&e);
        device_call_here(&e, world);
        let _call = device_call_lock(&e, world);
        panic!("in the half");
    }));
    let after_panic = (
        device_lock_held(&e),
        direct_holds(),
        world.device.depth.load(Ordering::Relaxed),
    );
    // Bounded either way: another thread takes it at once, or the test fails.
    let free = if after_end.0 || after_panic.0 {
        world.device.release_all();
        false
    } else {
        let (got, taker) = device_taker(world);
        let free = got.recv_timeout(TIMEOUT).is_ok();
        taker.join().expect("the other thread");
        free
    };
    assert_eq!(after_end, (false, 0), "after the end");
    assert!(caught.is_err());
    assert_eq!(after_panic, (false, false, 0), "after a panic in the half");
    assert!(free, "free for another thread");
    // A second end is harmless.
    direct_end();
    assert!(!device_lock_held(&e));
}

/// A device call made inside a device function keeps the lock, even with a thread waiting, and
/// a wait's release there leaves it held; the hold is given up only between calls.
#[test]
fn a_nested_device_call_does_not_give_the_lock_away() {
    let (e, world, _) = real_engine();
    assert!(direct_begin(&e));
    device_call_here(&e, world);
    let (waiting, got, taker, inner_held, outer_held, released_inside) = {
        // The outer device function runs; a thread begins to wait while it does.
        let _outer = device_call_lock(&e, world);
        let (got, taker) = device_taker(world);
        let waiting = until_waiting(world);
        let inner_held = {
            let _inner = device_call_lock(&e, world);
            world.device.held_here() && direct_holds()
        };
        release_direct(world);
        let released_inside = !world.device.held_here();
        let outer_held = world.device.held_here() && direct_holds();
        (waiting, got, taker, inner_held, outer_held, released_inside)
    };
    let not_yet = got.try_recv().is_err();
    // Between calls: given up.
    device_call_after_waiter(&e, world);
    let in_time = got.recv_timeout(TIMEOUT).is_ok();
    direct_end();
    taker.join().expect("the other thread");
    assert!(waiting, "the other thread waits");
    assert!(inner_held, "held through the nested call");
    assert!(
        outer_held && !released_inside,
        "held through the outer function"
    );
    assert!(
        not_yet,
        "the waiter did not get it inside the device function"
    );
    assert!(in_time, "the waiter got it after");
    assert!(!device_lock_held(&e));
}

/// Work without the kernel lock in the half gives the hold back first, so the kernel lock is
/// released as without direct calls and another thread takes it meanwhile.
#[test]
fn work_without_the_kernel_lock_in_the_half_releases_it() {
    let (e, world, _) = real_engine();
    assert!(world.kernel.held_here(), "start returns holding it");
    assert!(direct_begin(&e));
    device_call_here(&e, world);
    assert!(direct_holds());
    let (tx, rx) = mpsc::channel::<()>();
    let other = std::thread::spawn(move || {
        world.kernel.lock(world);
        let _ = tx.send(());
        world.kernel.unlock();
    });
    let (released, took) = without_kernel_lock(&e, || {
        (!world.kernel.held_here(), rx.recv_timeout(TIMEOUT).is_ok())
    });
    let after = direct_holds();
    direct_end();
    let depth = if took {
        Holds::default()
    } else {
        // Let the other thread finish before failing.
        world.kernel.release_all()
    };
    other.join().expect("the other thread");
    world.kernel.take_again(world, depth);
    assert!(released, "the kernel lock given back for the work");
    assert!(took, "another thread took the kernel lock meanwhile");
    assert!(!after, "the hold given back first");
    assert!(world.kernel.held_here(), "the kernel lock taken back");
}
