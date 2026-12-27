use super::*;
use crate::args;
use crate::real_threads::tests::engine_with_imports;

/// The barrier runs while no game thread runs game code: a thread spinning on interlocked
/// operations stops at one, and goes on after.
#[test]
fn the_barrier_stops_spinning_threads_at_a_safe_point() {
    fn spin(e: &mut Engine, a: &[u32]) -> Ret {
        let p = a[0];
        let inc = e.mem.u32(p);
        while e.mem.u32(p + 8) == 0 {
            e.call(inc, &args![p + 4]);
        }
        Ret::default()
    }
    let (mut e, slot) = engine_with_imports();
    start(&mut e).expect("real threads on");
    e.register(0x0040_3000, spin);
    let p = e.mem.alloc(0x10);
    e.mem.set_u32(p, slot("InterlockedIncrement"));
    let h = e
        .call(
            slot("CreateThread"),
            &args![0u32, 0u32, 0x0040_3000u32, p, 0u32, 0u32],
        )
        .eax;
    while e.mem.u32(p + 4) < 1000 {
        std::thread::yield_now();
    }
    let world = ctx(&e).world;
    let (before, after) = world.barrier(|| {
        let before = e.mem.u32(p + 4);
        std::thread::sleep(Duration::from_millis(20));
        (before, e.mem.u32(p + 4))
    });
    assert_eq!(before, after, "nothing ran during the barrier");
    e.mem.set_u32(p + 8, 1);
    let wait = slot("WaitForSingleObject");
    assert_eq!(e.call(wait, &args![h, 0xffff_ffffu32]).eax, 0);
}

#[test]
fn the_barrier_restores_only_a_counted_caller() {
    let (mut e, _) = engine_with_imports();
    start(&mut e).unwrap();
    let w = ctx(&e).world;
    for counted in [true, false] {
        if counted {
            w.enter_guest();
        }
        assert_eq!(w.running.load(Ordering::SeqCst), usize::from(counted));
        w.barrier(|| {
            assert!(w.stop.load(Ordering::SeqCst));
            assert_eq!(w.running.load(Ordering::SeqCst), 0);
        });
        assert!(!w.stop.load(Ordering::SeqCst));
        assert_eq!(w.running.load(Ordering::SeqCst), usize::from(counted));
        assert_eq!(w.leave_guest(), counted);
        assert!(!w.leave_guest());
        assert_eq!(w.running.load(Ordering::SeqCst), 0);
    }
}

#[test]
fn frame_end_reclaims_pages_and_buffers_at_their_own_limits() {
    for (pages, bytes, pages_left, bytes_left) in [
        (16_383, 67_108_863, 16_383, 67_108_863),
        (16_384, 67_108_863, 0, 67_108_863),
        (1, 67_108_864, 0, 0),
        (16_384, 67_108_864, 0, 0),
    ] {
        let (mut e, _) = engine_with_imports();
        start(&mut e).unwrap();
        end_start_hold_for_tests(&e);
        let r = e.real.as_ref().unwrap();
        assert!(!r.world.kernel.held_here());
        *guard(&r.world.stopped) = Some("worker stopped".into());
        let len = (4096 + pages) * 4096;
        e.mem.map(0x4000_0000, len);
        e.mem.unmap(0x4000_0000, len);
        assert_eq!(e.mem.deferred_pages(), pages as usize);
        let moved = crate::typed::moved::Moved::leak();
        let buffers = &moved.buffers;
        let token = buffers
            .alloc(bytes, crate::typed::FamilyId::new(27), 1)
            .unwrap();
        assert_eq!(buffers.free(token), bytes);
        assert_eq!(buffers.retired_bytes(), u64::from(bytes));
        let stop = r.frame_ended(&mut e.mem, Some(moved), 0);
        assert_eq!(stop.as_deref(), Some("worker stopped"));
        assert!(r.world.kernel.held_here());
        assert_eq!(e.mem.deferred_pages(), pages_left);
        assert_eq!(buffers.retired_bytes(), bytes_left);
        r.frame_begins(true);
        assert!(!r.world.kernel.held_here());
        buffers.reclaim();
    }
}
