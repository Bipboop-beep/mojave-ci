use super::*;

/// Shared (real threads): the memory and every view carry the one track; a view's stores mark it.
#[test]
fn track_is_carried_into_every_view() {
    let mut m = Mem::new();
    m.map(0x0010_0000, 0x2000);
    let t = m.enable_track().unwrap();
    t.set_tracked(0x0010_0000, 0x1000, true);
    m.start_sharing();
    let _ = dirty(&t);
    m.set_u32(0x0010_0004, 1);
    assert_eq!(dirty(&t), vec![0x0010_0000], "the shared memory's own view");
    let v = m.view();
    v.set_u32(0x0010_0008, 1);
    assert_eq!(dirty(&t), vec![0x0010_0000], "a new view");
    // Once shared, a memory without a track cannot get one (views made before could not carry
    // it): the caller goes without.
    let mut other = Mem::new();
    other.start_sharing();
    assert!(other.enable_track().is_none());
}

/// A dropped `Mem` gives its 4 GB block of address space back: more `Mem`s are made and
/// dropped here, one after another, than a Windows process's 128 TB could hold at once
/// (32,768 blocks), each with a page in use.
#[test]
fn dropped_mems_give_their_address_space_back() {
    for i in 0..40_000u32 {
        let mut m = Mem::new();
        m.map(0x1000, 4);
        m.set_u32(0x1000, i);
        assert_eq!(m.u32(0x1000), i);
    }
}

/// A block a dropped [`Mem::new_reusing`] left for the thread's next one ([`SPARES`]) reads as
/// a new one: no page mapped, and every byte the last one wrote zero again, a kept page's and those in
/// another stretch of the table among them. The thread keeps [`SPARES_KEPT`] blocks and
/// releases the rest; a plain [`Mem::new`]'s block is released.
#[cfg(unix)]
#[test]
fn a_reused_block_holds_nothing_of_the_memory_before() {
    SPARES.with(|s| s.borrow_mut().clear());
    drop(Mem::new());
    assert!(
        SPARES.with(|s| s.borrow().is_empty()),
        "Mem::new keeps no block"
    );
    let mut m = Mem::new_reusing();
    let base = m.space.base;
    m.map(0x0100_0000, 0x3000);
    m.write(0x0100_0000, &[0xaa; 0x3000]);
    m.map(0x7000_0000, 0x1000);
    m.set_u32(0x7000_0ffc, 0xdead_beef);
    m.unmap(0x0100_1000, 0x1000);
    assert_eq!(m.kept, 1);
    drop(m);
    let mut m = Mem::new_reusing();
    assert_eq!(m.space.base, base, "the block is reused");
    assert!(m.mapped_pages().is_empty());
    for page in [0x0100_0000u32, 0x0100_1000, 0x0100_2000, 0x7000_0000] {
        // SAFETY: the page's table byte lies in the block, which `m` owns.
        let flag = unsafe { *m.space.flag((page >> PAGE_BITS) as usize) };
        assert_eq!(flag, UNMAPPED, "{page:08x} reads as never mapped");
    }
    m.check_pages();
    m.map(0x0100_0000, 0x3000);
    m.map(0x7000_0000, 0x1000);
    assert_eq!(m.bytes(0x0100_0000, 0x3000), [0; 0x3000]);
    assert_eq!(m.u32(0x7000_0ffc), 0);
    drop(m);
    let many: Vec<Mem> = (0..SPARES_KEPT + 2).map(|_| Mem::new_reusing()).collect();
    drop(many);
    assert_eq!(SPARES.with(|s| s.borrow().len()), SPARES_KEPT);
}

/// `Mem` stays `Send`, as it was with boxed pages (the thread host moves the engine between OS
/// threads); not `Sync` until the thread host shares it (module documentation, "Threads").
#[test]
fn mem_is_send() {
    fn send<T: Send>() {}
    send::<Mem>();
}

// The script extender's plugin translator depends on one fixed host offset for every page.
#[test]
fn guest_pages_keep_one_host_offset_across_sharing_and_remapping() {
    fn offset(m: &Mem, a: u32) -> usize {
        m.atomic_u32(a).unwrap().as_ptr() as usize - a as usize
    }

    let mut m = Mem::new();
    let low = 0x10000;
    let high = 0xfffff000;
    m.map(low, 4096);
    m.map(high, 4096);
    let base = offset(&m, low);
    assert_eq!(offset(&m, high), base);
    m.start_sharing();
    let mut other = m.view();
    let check = |view: &Mem| {
        assert_eq!(offset(view, low), base);
        assert_eq!(offset(view, high), base);
    };
    check(&m);
    check(&other);
    other.unmap(high, 4096);
    assert!(m.atomic_u32(high).is_none());
    m.map(high, 4096);
    check(&m);
    check(&other);
    // What the translated code reads and writes there is what the game's own accesses see.
    let at = |a: u32| (base + a as usize) as *mut u32;
    m.set_u32(high, 0x12345678);
    // SAFETY: both pages are mapped, and no other thread uses this memory.
    unsafe {
        assert_eq!(at(high).read(), 0x12345678);
        at(low).write(7);
    }
    assert_eq!(other.u32(low), 7);
}

#[test]
fn sharing_refuses_a_watch_even_after_unwatch_and_refuses_touch() {
    use std::panic::{catch_unwind, AssertUnwindSafe};

    for watch in [true, false] {
        let mut m = Mem::default();
        assert!(catch_unwind(AssertUnwindSafe(|| m.view())).is_err());
        m.map(0x10000, 4096);
        m.set_u32(0x10000, 42);
        if watch {
            m.watch(0x10000, 4, false);
            m.unwatch(0x10000);
            assert!(m.watch.is_some());
        } else {
            m.enable_touch(TouchSpec::default());
        }
        assert!(!m.can_share());
        assert!(catch_unwind(AssertUnwindSafe(|| m.start_sharing())).is_err());
        assert!(m.space.owned);
        assert!(!m.is_shared());
        assert_eq!(m.u32(0x10000), 42);
    }
}

#[test]
fn freed_check_follows_nonowning_views_and_the_second_outlives_the_first() {
    let mut m = Mem::new();
    m.enable_freed_check(false);
    m.map(0x10000, 4096);
    m.set_u32(0x10000, 0x12345678);
    assert!(m.can_share());
    let base = m.space.base;
    m.start_sharing();
    let other = m.view();
    for view in [&m, &other] {
        assert!(!view.space.owned);
        assert_eq!(view.space.base, base);
        assert!(view.checking);
        assert!(!view.check_store);
    }
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.start_sharing())).is_err());
    drop(m);
    assert_eq!(other.u32(0x10000), 0x12345678);
}

#[test]
fn both_views_inherit_the_thread_heap_setting() {
    // Each child gets its own OnceLock without changing other tests' environment.
    if let Ok(expected) = std::env::var("MCI_TEST_EXPECT_THREAD_HEAP") {
        let on = expected == "true";
        let mut m = Mem::new();
        assert_eq!(m.thread_heap_on(), on);
        m.start_sharing();
        assert_eq!(m.thread_heap_on(), on);
        assert_eq!(m.view().thread_heap_on(), on);
        return;
    }
    for (setting, on) in [(None, false), (Some(" 1 "), true), (Some("0"), false)] {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap());
        child
            .arg("--exact")
            .arg(std::thread::current().name().unwrap())
            .env("MCI_TEST_EXPECT_THREAD_HEAP", on.to_string())
            .env_remove("NV_THREAD_HEAP");
        if let Some(value) = setting {
            child.env("NV_THREAD_HEAP", value);
        }
        let output = child.output().unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
    }
}
