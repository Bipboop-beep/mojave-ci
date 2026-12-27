use super::*;

/// Mapping a range again keeps the bytes of its pages already mapped; its new pages read
/// zero, and the pages around it stay unmapped.
#[test]
fn map_keeps_the_bytes_of_pages_already_mapped() {
    let mut m = Mem::new();
    m.map(0x3000, 0x1000);
    m.write(0x3ff0, &[0xab; 0x10]);
    // Pages 0x2000, 0x3000 and 0x4000.
    m.map(0x2800, 0x2000);
    assert!(m.is_mapped(0x2000) && m.is_mapped(0x4fff));
    assert!(!m.is_mapped(0x1fff) && !m.is_mapped(0x5000));
    assert_eq!(m.bytes(0x3ff0, 0x10), [0xab; 0x10]);
    assert_eq!(m.u32(0x3ffc), 0xabab_abab);
    assert!(m.bytes(0x2000, 0x1000).iter().all(|&b| b == 0));
    assert!(m.bytes(0x4000, 0x1000).iter().all(|&b| b == 0));
    assert!(m.bytes(0x3000, 0xff0).iter().all(|&b| b == 0));
}

/// Unmapped pages lose their bytes: reads of them fault, and mapped again they read zero;
/// a range with unmapped pages inside it unmaps as a whole.
#[test]
fn unmap_then_map_reads_zero() {
    let mut m = Mem::new();
    m.map(0x1_0000, 0x3000);
    m.write(0x1_0000, &[0x5a; 0x3000]);
    m.unmap(0x1_1000, 0x1000);
    assert!(m.is_mapped(0x1_0fff) && !m.is_mapped(0x1_1000) && m.is_mapped(0x1_2000));
    let mut b = [0; 8];
    assert_eq!(m.try_read(0x1_0ffc, &mut b), Err(Fault(0x1_1000)));
    assert_eq!(m.u32_in_page(0x1_1000), None);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.u32(0x1_1abc)));
    assert_eq!(panic_text(r), "read of unmapped memory at 00011abc");
    m.map(0x1_1000, 0x1000);
    assert!(m.bytes(0x1_1000, 0x1000).iter().all(|&b| b == 0));
    assert_eq!(m.u32(0x1_0ffc), 0x5a5a_5a5a);
    assert_eq!(m.u32(0x1_2000), 0x5a5a_5a5a);
    m.write(0x1_1000, &[0x77; 0x1000]);
    m.unmap(0x1_0000, 0x8000);
    assert!(!(0x1_0000..0x1_8000u32)
        .step_by(PAGE)
        .any(|a| m.is_mapped(a)));
    m.map(0x1_0000, 0x3000);
    assert!(m.bytes(0x1_0000, 0x3000).iter().all(|&b| b == 0));
}

/// A small unmap keeps its pages committed without a host call: they fault like any
/// unmapped page (on the fast path, the slow path and bulk reads), and mapped again they are
/// zeroed in place, again without a host call.
#[test]
fn small_unmaps_keep_their_pages_and_map_zeroes_them() {
    let mut m = Mem::new();
    m.map(0x10_0000, 0x1_0000);
    assert_eq!(m.host_calls(), 1, "sixteen new pages, one run");
    m.write(0x10_0000, &[0x5a; 0x1_0000]);
    m.unmap(0x10_4000, 0x4000);
    assert_eq!(m.host_calls(), 1, "kept, not handed back");
    assert_eq!(m.kept, 4);
    assert!(m.is_mapped(0x10_3fff) && m.is_mapped(0x10_8000));
    assert!(!m.is_mapped(0x10_4000) && !m.is_mapped(0x10_7fff));
    let mut b = [0; 8];
    assert_eq!(m.try_read(0x10_3ffc, &mut b), Err(Fault(0x10_4000)));
    assert_eq!(m.u32_in_page(0x10_3ffe), None);
    assert_eq!(m.u32_in_page(0x10_4000), None);
    assert_eq!(m.u32(0x10_3ffc), 0x5a5a_5a5a);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.u32(0x10_3ffe)));
    assert_eq!(panic_text(r), "read of unmapped memory at 00104000");
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.u64(0x10_5000)));
    assert_eq!(panic_text(r), "read of unmapped memory at 00105000");
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.set_u32(0x10_7ffe, 1)));
    assert_eq!(panic_text(r), "write to unmapped memory at 00107ffe");
    // Unmapping kept pages again changes nothing.
    m.unmap(0x10_4000, 0x4000);
    assert_eq!((m.kept, m.host_calls()), (4, 1));
    m.map(0x10_4000, 0x4000);
    assert_eq!(m.host_calls(), 1, "zeroed in place");
    assert_eq!(m.kept, 0);
    assert!(m.bytes(0x10_4000, 0x4000).iter().all(|&b| b == 0));
    assert_eq!(m.u32(0x10_3ffe), 0x5a5a);
    assert_eq!(m.bytes(0x10_8000, 0x8000), vec![0x5a; 0x8000]);
}

/// The mapped pages, lowest first, wherever they sit in a run of 64 pages or a stretch of
/// 4,096: in a run whose first page is unmapped, a run's last page, beside a kept page, a
/// stretch's last page and a stretch's first page. Asked after each change, and of another
/// memory in between, it gives the table as it stands.
#[test]
fn mapped_pages_lists_every_mapped_page() {
    let mut m = Mem::new();
    let other = Mem::new();
    let pages = [
        0x0104_5000,
        0x0107_f000,
        0x0108_1000,
        0x01ff_f000,
        0x0200_0000,
    ];
    for (i, page) in pages.into_iter().enumerate() {
        m.map(page, 0x1000);
        assert_eq!(m.mapped_pages(), pages[..=i]);
        assert!(other.mapped_pages().is_empty());
    }
    m.map(0x0108_0000, 0x1000);
    assert_eq!(m.mapped_pages().len(), pages.len() + 1);
    m.unmap(0x0108_0000, 0x1000);
    assert_eq!(m.kept, 1);
    assert_eq!(m.mapped_pages(), pages);
}

/// One `map` across mapped, kept and unmapped pages keeps the mapped pages' bytes, zeroes
/// the kept ones in place and commits each run of unmapped ones with one host call.
#[test]
fn map_across_mapped_kept_and_unmapped_pages() {
    let mut m = Mem::new();
    // Pages 0x20..0x28: mapped, kept, mapped, unmapped, kept, unmapped, unmapped, mapped.
    m.map(0x2_0000, 0x3000);
    m.map(0x2_4000, 0x1000);
    m.map(0x2_7000, 0x1000);
    m.write(0x2_0000, &[0x11; 0x3000]);
    m.write(0x2_4000, &[0x22; 0x1000]);
    m.write(0x2_7000, &[0x33; 0x1000]);
    m.unmap(0x2_1000, 0x1000);
    m.unmap(0x2_4000, 0x1000);
    assert_eq!((m.kept, m.host_calls()), (2, 3));
    m.map(0x2_0000, 0x8000);
    assert_eq!(
        m.host_calls(),
        5,
        "pages 0x23 and 0x25 to 0x26, one call each"
    );
    assert_eq!(m.kept, 0);
    let b = m.bytes(0x2_0000, 0x8000);
    let page = |i: usize| &b[i * PAGE..(i + 1) * PAGE];
    assert!(page(0).iter().all(|&x| x == 0x11));
    assert!(page(2).iter().all(|&x| x == 0x11));
    assert!(page(7).iter().all(|&x| x == 0x33));
    for i in [1, 3, 4, 5, 6] {
        assert!(page(i).iter().all(|&x| x == 0), "page {i} reads zero");
    }
}

/// A small unmap across mapped, kept and unmapped pages keeps the mapped ones (the kept count
/// grows by those alone) and leaves the others as they were; mapped again, the range reads
/// zero, with only its unmapped page committed by a host call.
#[test]
fn a_small_unmap_across_mapped_kept_and_unmapped_pages() {
    let mut m = Mem::new();
    // Pages 0x30..0x36: mapped, kept, unmapped, mapped, mapped, kept.
    m.map(0x3_0000, 0x2000);
    m.map(0x3_3000, 0x3000);
    m.write(0x3_0000, &[0x44; 0x2000]);
    m.write(0x3_3000, &[0x55; 0x3000]);
    m.unmap(0x3_1000, 0x1000);
    m.unmap(0x3_5000, 0x1000);
    assert_eq!((m.kept, m.host_calls()), (2, 2));
    m.unmap(0x3_0000, 0x6000);
    assert_eq!((m.kept, m.host_calls()), (5, 2));
    assert!(!(0x30..0x36u32).any(|p| m.is_mapped(p << PAGE_BITS)));
    m.map(0x3_0000, 0x6000);
    assert_eq!(
        (m.kept, m.host_calls()),
        (0, 3),
        "page 0x32 alone committed"
    );
    assert!(m.bytes(0x3_0000, 0x6000).iter().all(|&b| b == 0));
}

/// An unmap of more than [`KEEP_SPAN`] pages hands them back to the system, with the kept
/// pages among them, one host call for each run; mapped again they read zero.
#[test]
fn large_unmaps_hand_their_pages_back() {
    let mut m = Mem::new();
    let len = (KEEP_SPAN as u32 + 2) << PAGE_BITS;
    m.map(0x100_0000, len);
    m.set_u32(0x100_0000, 7);
    m.set_u32(0x100_3000, 8);
    m.set_u32(0x100_0000 + len - 4, 9);
    m.unmap(0x100_3000, 0x1000);
    assert_eq!((m.kept, m.host_calls()), (1, 1));
    // KEEP_SPAN + 1 mapped pages, and the kept one between them: one run.
    m.unmap(0x100_0000, len);
    assert_eq!((m.kept, m.host_calls()), (0, 2));
    assert!(!m.is_mapped(0x100_0000) && !m.is_mapped(0x100_0000 + len - 1));
    m.map(0x100_0000, len);
    assert_eq!(m.host_calls(), 3);
    assert_eq!(
        (
            m.u32(0x100_0000),
            m.u32(0x100_3000),
            m.u32(0x100_0000 + len - 4)
        ),
        (0, 0, 0)
    );
}

/// Kept pages never pass [`KEEP_MAX`]: the unmap that would keep more first hands back the
/// oldest kept pages (here [`KEEP_BATCH`] of one run, one host call), then keeps its own.
#[test]
fn kept_pages_stay_under_the_limit() {
    let mut m = Mem::new();
    const AT: u32 = 0x0800_0000;
    let pages = KEEP_MAX as u32 + 2;
    m.map(AT, pages << PAGE_BITS);
    for i in 0..pages {
        m.set_u32(AT + (i << PAGE_BITS), i + 1);
    }
    for i in 0..KEEP_MAX as u32 {
        m.unmap(AT + (i << PAGE_BITS), 0x1000);
    }
    assert_eq!((m.kept, m.host_calls()), (KEEP_MAX, 1));
    m.unmap(AT + ((KEEP_MAX as u32) << PAGE_BITS), 0x1000);
    assert_eq!((m.kept, m.host_calls()), (KEEP_MAX - KEEP_BATCH + 1, 2));
    let first = (AT >> PAGE_BITS) as usize;
    assert_eq!(m.page_state(first + KEEP_BATCH - 1), UNMAPPED);
    assert_eq!(m.page_state(first + KEEP_BATCH), KEPT);
    assert!(m.is_mapped(AT + ((pages - 1) << PAGE_BITS)));
    m.check_pages();
    // The pages handed back are committed again in one call, the kept ones zeroed in place.
    m.map(AT, pages << PAGE_BITS);
    assert_eq!((m.kept, m.host_calls()), (0, 3));
    let batch = KEEP_BATCH as u32;
    for i in [0, batch - 1, batch, KEEP_MAX as u32 - 1, KEEP_MAX as u32] {
        assert_eq!(m.u32(AT + (i << PAGE_BITS)), 0, "page {i} reads zero");
    }
    assert_eq!(m.u32(AT + ((pages - 1) << PAGE_BITS)), pages);
    m.check_pages();
}

/// One-page unmaps past [`KEEP_MAX`] with the kept pages in one run (a window of pages
/// sliding forward, as a pool's or a scrap heap's pages can) hand the oldest back
/// [`KEEP_BATCH`] at a time: one host call per [`KEEP_BATCH`] unmaps, not one each (each
/// call also interrupts the process's other running threads).
#[test]
fn a_window_sliding_past_the_limit_hands_back_kept_pages_in_batches() {
    let mut m = Mem::new();
    const AT: u32 = 0x3000_0000;
    const PAST: u32 = 4 * KEEP_BATCH as u32;
    let pages = KEEP_MAX as u32 + PAST;
    m.map(AT, pages << PAGE_BITS);
    for i in 0..KEEP_MAX as u32 {
        m.unmap(AT + (i << PAGE_BITS), 0x1000);
    }
    assert_eq!((m.kept, m.host_calls()), (KEEP_MAX, 1));
    // (unmaps past the limit before it, host calls it made) for each unmap that made any.
    let mut calls = Vec::new();
    for i in 0..PAST {
        let before = m.host_calls();
        m.unmap(AT + ((KEEP_MAX as u32 + i) << PAGE_BITS), 0x1000);
        if m.host_calls() != before {
            calls.push((i, m.host_calls() - before));
        }
        assert!(m.kept <= KEEP_MAX);
    }
    let first_calls = &calls[..calls.len().min(8)];
    assert_eq!(
        calls.len(),
        4,
        "unmaps that made host calls: {first_calls:?}..."
    );
    let batches: Vec<(u32, u32)> = (0..4).map(|k| (k * KEEP_BATCH as u32, 1)).collect();
    assert_eq!(calls, batches);
    // The oldest pages went back, the newest KEEP_MAX are kept.
    let first = (AT >> PAGE_BITS) as usize;
    assert_eq!(m.page_state(first + PAST as usize - 1), UNMAPPED);
    assert_eq!(m.page_state(first + PAST as usize), KEPT);
    assert_eq!(m.kept, KEEP_MAX);
    m.check_pages();
}

/// With the kept pages scattered (every other page kept: 4096 runs), the unmap past
/// [`KEEP_MAX`] hands back [`KEEP_BATCH_RUNS`] runs, a host call each (handing every kept
/// page back made 4096 and took about 3 ms); each hand-back goes on from where the last
/// stopped, the next kept pages round the space. One that goes over by more than those runs
/// hold hands its own pages back instead, a host call per run of its range (it handed back
/// a kept page a call, one per page it went over by).
#[test]
fn scattered_kept_pages_cost_an_unmap_a_bounded_hand_back() {
    let mut m = Mem::new();
    const AT: u32 = 0x2000_0000;
    let pages = 2 * KEEP_MAX as u32 + 2;
    m.map(AT, pages << PAGE_BITS);
    for i in 0..KEEP_MAX as u32 {
        m.unmap(AT + ((2 * i) << PAGE_BITS), 0x1000);
    }
    assert_eq!((m.kept, m.host_calls()), (KEEP_MAX, 1));
    let page = |i: usize| (AT >> PAGE_BITS) as usize + i;
    let runs = KEEP_BATCH_RUNS;
    let calls = 1 + runs as u32;
    // One page over: the first KEEP_BATCH_RUNS kept pages go, pages 0 to 14.
    m.unmap(AT + ((pages - 1) << PAGE_BITS), 0x1000);
    assert_eq!((m.kept, m.host_calls()), (KEEP_MAX - runs + 1, calls));
    for p in (0..2 * runs).step_by(2) {
        assert_eq!(m.page_state(page(p)), UNMAPPED, "page {p}");
    }
    assert_eq!(m.page_state(page(2 * runs)), KEPT);
    // The next seven one-page unmaps (pages 1 to 13) keep their pages without a host call.
    for p in 0..runs as u32 - 1 {
        m.unmap(AT + ((2 * p + 1) << PAGE_BITS), 0x1000);
    }
    assert_eq!((m.kept, m.host_calls()), (KEEP_MAX, calls));
    // Pages 15 to 38: twelve mapped (the odd ones), so twelve over, more than the next
    // KEEP_BATCH_RUNS runs hold (the kept pages 16, 18, ... 30, one each). The range goes
    // back instead, its kept pages (the even ones) with it: one run, one call.
    let from = 2 * runs - 1;
    let hand = m.keep_hand;
    m.unmap(AT + ((from as u32) << PAGE_BITS), 24 << PAGE_BITS);
    assert_eq!((m.kept, m.host_calls()), (KEEP_MAX - 12, calls + 1));
    for p in from..from + 24 {
        assert_eq!(m.page_state(page(p)), UNMAPPED, "page {p}");
    }
    assert_eq!(m.page_state(page(from + 25)), KEPT);
    assert_eq!(
        m.keep_hand, hand,
        "no kept page outside the range handed back"
    );
    m.check_pages();
}

/// An unmap of up to [`KEEP_SPAN`] pages at [`KEEP_MAX`] makes at most [`KEEP_BATCH_RUNS`]
/// host calls for the kept pages, however far it goes over. With the kept pages scattered
/// (4096 runs), a 1024-page unmap (half of an 8 MB scrap heap, which the game decommits in
/// one `VirtualFree`) made 1024 calls, one per page it went over by, and took 1-4 ms; now its
/// own pages go back in one call. Where the next runs hold enough (here one run of kept pages
/// that the hand reaches before the scattered ones), it hands those back and keeps its own.
#[test]
fn an_unmap_far_past_the_limit_makes_a_bounded_number_of_host_calls() {
    let mut m = Mem::new();
    const AT: u32 = 0x2000_0000;
    const HALF: u32 = 0x4000_0000;
    let half = KEEP_SPAN as u32;
    m.map(AT, (2 * KEEP_MAX as u32) << PAGE_BITS);
    for i in 0..KEEP_MAX as u32 {
        m.unmap(AT + ((2 * i) << PAGE_BITS), 0x1000);
    }
    assert_eq!((m.kept, m.host_calls()), (KEEP_MAX, 1));
    m.map(HALF, half << PAGE_BITS);
    for i in 0..half {
        m.set_u32(HALF + (i << PAGE_BITS), i + 1);
    }
    let before = m.host_calls();
    m.unmap(HALF, half << PAGE_BITS);
    assert_eq!((m.kept, m.host_calls() - before), (KEEP_MAX, 1));
    assert!(!m.is_mapped(HALF) && m.page_state((HALF >> PAGE_BITS) as usize) == UNMAPPED);
    m.check_pages();
    // Mapped again, its pages read zero (committed afresh, one call).
    m.map(HALF, half << PAGE_BITS);
    assert_eq!(m.host_calls() - before, 2);
    assert!((0..half).all(|i| m.u32(HALF + (i << PAGE_BITS)) == 0));
    // The first 1024 scattered kept pages mapped again, the same number kept in one run
    // below them, where the hand (still at page 0) comes first: the next unmap of the half
    // hands that run back in one call and keeps its own pages.
    let first = (AT >> PAGE_BITS) as usize;
    let run = 0x0800_0000;
    m.map(AT, (2 * half) << PAGE_BITS);
    m.map(run, half << PAGE_BITS);
    m.unmap(run, half << PAGE_BITS);
    assert_eq!((m.kept, m.keep_hand), (KEEP_MAX, 0));
    let before = m.host_calls();
    m.unmap(HALF, half << PAGE_BITS);
    assert_eq!((m.kept, m.host_calls() - before), (KEEP_MAX, 1));
    assert_eq!(m.page_state((run >> PAGE_BITS) as usize), UNMAPPED);
    assert_eq!(m.page_state((HALF >> PAGE_BITS) as usize), KEPT);
    assert_eq!(m.page_state(first + 2 * half as usize), KEPT);
    m.check_pages();
}

/// A hand-back whose run of kept pages ends at the last page of the space, short of
/// [`KEEP_BATCH`] and with host calls to spare ([`KEEP_BATCH_RUNS`]), goes on from page 0.
/// Its next look started at [`PAGES`], one group past the end of [`Mem::kept_groups`], and
/// the unmap panicked (index out of bounds). The game can reach it: `units/platform.rs`
/// takes a fixed reservation that ends at 4 GB, and a memory pool tries 16 MB slots up to
/// 0xFF000000 and decommits single pages.
#[test]
fn a_hand_back_that_reaches_the_end_of_the_space_goes_on_from_its_start() {
    let mut m = Mem::new();
    const LOW: u32 = 0x0800_0000;
    let page = |a: u32| (a >> PAGE_BITS) as usize;
    // The last page of the space, then 4095 pages in one run at LOW: 4096 kept.
    m.map(0xffff_f000, 0x1000);
    m.unmap(0xffff_f000, 0x1000);
    let low_pages = KEEP_MAX as u32 - 1;
    m.map(LOW, low_pages << PAGE_BITS);
    for at in (0..low_pages).step_by(KEEP_SPAN) {
        let len = (low_pages - at).min(KEEP_SPAN as u32);
        m.unmap(LOW + (at << PAGE_BITS), len << PAGE_BITS);
    }
    assert_eq!(m.kept, KEEP_MAX);
    // Unmaps of 1000, 1000, 1000 and 1024 pages below LOW (behind the hand) each hand back
    // as many kept pages at LOW, one run a call, and keep their own: still 4096 kept.
    let behind = [
        (0x0100_0000, 1000),
        (0x0200_0000, 1000),
        (0x0300_0000, 1000),
        (0x0400_0000, 1024),
    ];
    for (at, pages) in behind {
        m.map(at, pages << PAGE_BITS);
        m.unmap(at, pages << PAGE_BITS);
    }
    assert_eq!(m.kept, KEEP_MAX);
    assert_eq!(m.keep_hand, page(LOW) + 4024);
    // 71 kept pages are left at LOW, then the last page of the space. A one-page unmap
    // hands back those 72 (two runs, the second ending at the end of the space), then goes
    // on round the space: the first 184 of the 1000 pages kept at 0x01000000.
    const SINGLE: u32 = 0x0500_0000;
    m.map(SINGLE, 0x1000);
    let before = m.host_calls();
    m.unmap(SINGLE, 0x1000);
    assert_eq!(m.host_calls() - before, 3);
    assert_eq!(m.kept, KEEP_MAX - KEEP_BATCH + 1);
    assert_eq!(m.page_state(page(LOW) + low_pages as usize - 1), UNMAPPED);
    assert_eq!(m.page_state(PAGES - 1), UNMAPPED);
    let wrapped = page(behind[0].0);
    assert_eq!(m.page_state(wrapped + 183), UNMAPPED);
    assert_eq!(m.page_state(wrapped + 184), KEPT);
    assert_eq!(m.keep_hand, wrapped + 184);
    m.check_pages();
}

/// The look for the next kept page ([`Mem::next_kept`]) goes round the space through the
/// groups' bits: from any page it finds the first kept page at or after it, in its own group
/// or a later one, and round from the start to the pages of its own group before it; a
/// group whose kept pages are all mapped again loses its bit.
#[test]
fn the_look_for_the_next_kept_page_goes_round_the_space() {
    let mut m = Mem::new();
    let last = PAGES - 1;
    let kept = [5, 200, 240, 0x5_0000, last];
    for &p in &kept {
        m.map((p << PAGE_BITS) as u32, 0x1000);
        m.unmap((p << PAGE_BITS) as u32, 0x1000);
    }
    m.check_pages();
    let first_kept_from = |m: &Mem, from: usize| {
        (from..PAGES)
            .chain(0..from)
            .find(|&p| m.page_state(p) == KEPT)
            .expect("a kept page")
    };
    let froms = [
        0,
        5,
        6,
        63,
        64,
        199,
        201,
        241,
        0x4_ffff,
        0x5_0001,
        last - 64,
        last,
    ];
    for from in froms {
        assert_eq!(
            m.next_kept(from),
            first_kept_from(&m, from),
            "from {from:#x}"
        );
    }
    // From the end of the space (where a hand-back's run that ends at the last page leaves
    // its next look): round to the start.
    assert_eq!(m.next_kept(PAGES), first_kept_from(&m, 0));
    // Only pages 5 and 200 kept: from past them the look goes round the space.
    for &p in &kept[2..] {
        m.map((p << PAGE_BITS) as u32, 0x1000);
    }
    m.check_pages();
    assert_eq!(m.kept, 2);
    for (from, want) in [(201, 5), (6, 200), (0x8_0000, 5), (last, 5), (5, 5)] {
        assert_eq!(m.next_kept(from), want, "from {from:#x}");
    }
    // Page 200 alone: from just past it, round the space to it.
    m.map(5 << PAGE_BITS, 0x1000);
    assert_eq!(m.next_kept(201), 200);
    assert_eq!(m.next_kept(0), 200);
    assert_eq!(m.next_kept(PAGES), 200);
    m.check_pages();
}

/// The page table this module used before the flat block (one boxed page per slot), kept
/// only to compare against in [`bench_random_word_access`].
struct PagedMem {
    pages: Box<[Option<Box<[u8; PAGE]>>; PAGES]>,
    store_diag: bool,
}

#[cold]
#[inline(never)]
fn paged_slow(a: u32) -> u32 {
    panic!("the benchmark left its pages at {a:08x}")
}

impl PagedMem {
    fn new() -> Self {
        let mut pages = Vec::with_capacity(PAGES);
        pages.resize_with(PAGES, || None);
        PagedMem {
            pages: pages.into_boxed_slice().try_into().expect("PAGES slots"),
            // Not known to the compiler, as `Mem`'s is not: each store tests it.
            store_diag: std::hint::black_box(false),
        }
    }

    fn map(&mut self, addr: u32, len: u32) {
        for p in (addr >> PAGE_BITS)..=((addr + len - 1) >> PAGE_BITS) {
            self.pages[p as usize].get_or_insert_with(|| Box::new([0; PAGE]));
        }
    }

    fn unmap(&mut self, addr: u32, len: u32) {
        for p in (addr >> PAGE_BITS)..((addr + len) >> PAGE_BITS) {
            self.pages[p as usize] = None;
        }
    }

    /// What `units/platform.rs` did for each page it committed before the flat block: map
    /// the page, then write 4 KiB of zeros over it.
    fn commit_page(&mut self, page: u32) {
        self.map(page, PAGE as u32);
        let p = self.pages[(page >> PAGE_BITS) as usize].as_deref_mut();
        p.expect("mapped")
            .copy_from_slice(std::hint::black_box(&[0; PAGE]));
    }

    #[inline(always)]
    fn u32(&self, a: u32) -> u32 {
        let off = (a as usize) & (PAGE - 1);
        if off <= PAGE - 4 {
            if let Some(p) = self.pages[(a >> PAGE_BITS) as usize].as_deref() {
                let mut b = [0; 4];
                b.copy_from_slice(&p[off..off + 4]);
                return u32::from_le_bytes(b);
            }
        }
        paged_slow(a)
    }

    #[inline(always)]
    fn set_u32(&mut self, a: u32, v: u32) {
        if self.store_diag {
            paged_slow(a);
        }
        let off = (a as usize) & (PAGE - 1);
        if off <= PAGE - 4 {
            if let Some(p) = self.pages[(a >> PAGE_BITS) as usize].as_deref_mut() {
                p[off..off + 4].copy_from_slice(&v.to_le_bytes());
                return;
            }
        }
        paged_slow(a);
    }
}

/// Not a check: what the game's `VirtualAlloc(MEM_COMMIT)` and `VirtualFree(MEM_DECOMMIT)`
/// cost through `units/platform.rs`, in three versions: the page table before the flat block
/// (`paged`: a boxed page each, mapped and zeroed page by page), the flat block handing every
/// page back as it is unmapped and committing it afresh, page by page (`hand back`: the
/// first version of the flat block), and the flat block as it is now (`now`: one call per
/// run, small unmaps kept). Two patterns: one page committed, written and decommitted, over
/// 64 pages in turn (a memory pool's pages), and a scrap heap growing from 64 KB to 1 MB by
/// doubling, one word written in each page, and shrinking back by halving. Each with the
/// process otherwise idle and with three other threads busy (as the viewer has: a decommit
/// then has to interrupt them). Run with `cargo test --release -p engine-core --lib
/// mem::pages::tests::bench_commit_and_decommit -- --ignored --nocapture`.
#[test]
#[ignore]
fn bench_commit_and_decommit() {
    use std::hint::black_box;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Instant;
    const BASE: u32 = 0x0400_0000;
    const P: u32 = PAGE as u32;
    // The scrap heap's sizes: grown 64 KB -> 1 MB by doubling, then shrunk back by halving.
    const SIZES: [u32; 5] = [0x1_0000, 0x2_0000, 0x4_0000, 0x8_0000, 0x10_0000];

    /// Best of five, in nanoseconds per round of `f`.
    fn best(rounds: u32, f: &mut dyn FnMut()) -> f64 {
        (0..5)
            .map(|_| {
                let t = Instant::now();
                for _ in 0..rounds {
                    f();
                }
                t.elapsed().as_secs_f64() * 1e9 / rounds as f64
            })
            .fold(f64::INFINITY, f64::min)
    }

    let pool_paged = |m: &mut PagedMem| {
        for i in 0..64 {
            let page = BASE + i * P;
            m.commit_page(page);
            m.set_u32(page + 8, i);
            m.unmap(page, P);
        }
    };
    let pool_hand_back = |m: &mut Mem| {
        for i in 0..64 {
            let page = BASE + i * P;
            m.map(page, P);
            m.zero(page, P);
            m.set_u32(page + 8, i);
            let p = (page >> PAGE_BITS) as usize;
            m.hand_back(p, p + 1);
        }
    };
    let pool_now = |m: &mut Mem| {
        for i in 0..64 {
            let page = BASE + i * P;
            m.map(page, P);
            m.set_u32(page + 8, i);
            m.unmap(page, P);
        }
    };
    // The scrap heap's first 64 KB stay committed (mapped below, before the rounds).
    const HEAP: u32 = 0x0800_0000;
    let scrap_paged = |m: &mut PagedMem| {
        for w in SIZES.windows(2) {
            for page in (HEAP + w[0]..HEAP + w[1]).step_by(PAGE) {
                m.commit_page(page);
                m.set_u32(page, page);
            }
        }
        for w in SIZES.windows(2).rev() {
            m.unmap(HEAP + w[0], w[1] - w[0]);
        }
    };
    let scrap_hand_back = |m: &mut Mem| {
        for w in SIZES.windows(2) {
            for page in (HEAP + w[0]..HEAP + w[1]).step_by(PAGE) {
                m.map(page, P);
                m.zero(page, P);
                m.set_u32(page, page);
            }
        }
        for w in SIZES.windows(2).rev() {
            for page in (HEAP + w[0]..HEAP + w[1]).step_by(PAGE) {
                let p = (page >> PAGE_BITS) as usize;
                m.hand_back(p, p + 1);
            }
        }
    };
    let scrap_now = |m: &mut Mem| {
        for w in SIZES.windows(2) {
            m.map(HEAP + w[0], w[1] - w[0]);
            for page in (HEAP + w[0]..HEAP + w[1]).step_by(PAGE) {
                m.set_u32(page, page);
            }
        }
        for w in SIZES.windows(2).rev() {
            m.unmap(HEAP + w[0], w[1] - w[0]);
        }
    };

    let stop = AtomicBool::new(false);
    for busy in [0, 3] {
        std::thread::scope(|s| {
            for _ in 0..busy {
                s.spawn(|| {
                    let mut n = 0u64;
                    while !stop.load(Ordering::Relaxed) {
                        n = black_box(n.wrapping_add(1));
                    }
                });
            }
            for round in 0..3 {
                let mut paged = PagedMem::new();
                let mut flat = Mem::new();
                paged.map(HEAP, SIZES[0]);
                flat.map(HEAP, SIZES[0]);
                let a = best(200, &mut || pool_paged(black_box(&mut paged)));
                let b = best(200, &mut || pool_hand_back(black_box(&mut flat)));
                let c = best(200, &mut || pool_now(black_box(&mut flat)));
                println!(
                    "{busy} busy threads, round {round}: one page committed, written and \
                     decommitted, ns per page: paged {:.0}, hand back {:.0}, now {:.0}",
                    a / 64.0,
                    b / 64.0,
                    c / 64.0
                );
                let a = best(50, &mut || scrap_paged(black_box(&mut paged)));
                let b = best(50, &mut || scrap_hand_back(black_box(&mut flat)));
                let c = best(50, &mut || scrap_now(black_box(&mut flat)));
                println!(
                    "{busy} busy threads, round {round}: scrap heap 64 KB -> 1 MB -> 64 KB, \
                     us per cycle: paged {:.0}, hand back {:.0}, now {:.0}",
                    a / 1e3,
                    b / 1e3,
                    c / 1e3
                );
            }
            stop.store(true, Ordering::Relaxed);
        });
        stop.store(false, Ordering::Relaxed);
    }
}

/// Not a check: nanoseconds per access of random 4-byte loads, random 4-byte stores and a
/// chain of dependent loads (each address read from the word before), on the flat block and
/// on the page table it replaced, over working sets of 1 MB and 64 MB. Run with
/// `cargo test --release -p engine-core --lib mem::pages::tests::bench_random_word_access --
/// --ignored --nocapture`.
#[test]
#[ignore]
fn bench_random_word_access() {
    use std::hint::black_box;
    use std::time::Instant;
    const BASE: u32 = 0x2000_0000;
    const ACCESSES: usize = 1 << 23;
    let mut x = 0x9e37_79b9u32;
    let mut next = move || {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x
    };
    for set in [1u32 << 20, 64 << 20] {
        let mut flat = Mem::new();
        let mut paged = PagedMem::new();
        flat.map(BASE, set);
        paged.map(BASE, set);
        // Both where the compiler cannot follow them (as `flat` is, handed to functions it
        // does not inline), so the loops below reload their fields alike.
        black_box(&mut flat);
        black_box(&mut paged);
        let words = (set / 4) as usize;
        let addrs: Vec<u32> = (0..ACCESSES)
            .map(|_| BASE + ((next() % set) & !3))
            .collect();
        // One cycle through every word of the set in a random order, for the chain.
        let mut order: Vec<u32> = (0..words as u32).map(|w| BASE + w * 4).collect();
        for i in (1..words).rev() {
            order.swap(i, next() as usize % (i + 1));
        }
        for i in 0..words {
            let to = order[(i + 1) % words];
            flat.set_u32(order[i], to);
            paged.set_u32(order[i], to);
        }
        let best = |f: &mut dyn FnMut() -> u32| {
            (0..5)
                .map(|_| {
                    let t = Instant::now();
                    black_box(f());
                    t.elapsed().as_secs_f64() * 1e9 / ACCESSES as f64
                })
                .fold(f64::INFINITY, f64::min)
        };
        // Three rounds, each variant right after the other, so a move of the thread to
        // another kind of core (this machine has two) shows as a round apart.
        for round in 0..3 {
            let flat_load = best(&mut || addrs.iter().fold(0u32, |s, &a| s ^ flat.u32(a)));
            let paged_load = best(&mut || addrs.iter().fold(0u32, |s, &a| s ^ paged.u32(a)));
            let flat_chain = best(&mut || (0..ACCESSES).fold(BASE, |a, _| flat.u32(a)));
            let paged_chain = best(&mut || (0..ACCESSES).fold(BASE, |a, _| paged.u32(a)));
            // Stores write the address back, so the chain stays intact for the next set.
            let flat_store = best(&mut || {
                for &a in &addrs {
                    flat.set_u32(a, black_box(flat.u32(a)));
                }
                0
            });
            let paged_store = best(&mut || {
                for &a in &addrs {
                    paged.set_u32(a, black_box(paged.u32(a)));
                }
                0
            });
            println!(
                "{} MB set, round {round}, ns per access: random load {flat_load:.2} flat, \
                 {paged_load:.2} paged; dependent load {flat_chain:.2} flat, {paged_chain:.2} \
                 paged; random load and store {flat_store:.2} flat, {paged_store:.2} paged",
                set >> 20
            );
        }
    }
}

#[test]
fn shared_unmap_defers_all_pages_then_returns_a_batch_for_one_excess_page() {
    let mut m = Mem::new();
    m.start_sharing();
    let mut other = m.view();
    m.map(0x04000000, 4097 * 4096);
    other.unmap(0x04000000, 4097 * 4096);
    let owner = m.shared.unwrap();
    owner.with(|mem| {
        assert_eq!(mem.kept_pages(), 4097);
        assert_eq!(mem.host_calls(), 1);
    });
    assert_eq!(m.deferred_pages(), 1);
    assert_eq!(other.deferred_pages(), 1);
    // No workers are running. It is safe to return pages now.
    assert_eq!(m.hand_back_deferred(), 1);
    owner.with(|mem| {
        assert_eq!(mem.kept_pages(), 3841);
        assert_eq!(mem.host_calls(), 2);
        assert_eq!(mem.page_state(0x040ff000 >> PAGE_BITS), UNMAPPED);
        assert_eq!(mem.page_state(0x04100000 >> PAGE_BITS), KEPT);
        mem.check_pages();
    });
    assert_eq!(other.hand_back_deferred(), 0);
}

#[test]
fn views_see_mapping_changes_and_page_snapshots_keep_the_old_bytes() {
    let mut m = Mem::new();
    m.start_sharing();
    let mut other = m.view();
    assert!(m.mapped_pages().is_empty());
    other.map(0x2000, 4096);
    other.map(0x4000, 4096);
    other.unmap(0x2000, 4096);
    assert_eq!(m.mapped_pages(), [0x4000]);
    assert_eq!(other.mapped_pages(), [0x4000]);
    m.set_u8(0x4000, 7);
    let old = other.page_bytes(0x4000);
    other.set_u8(0x4000, 9);
    assert_eq!(old[0], 7);
    assert!(!m.page_is(0x4000, &old));
    let mut now = [0; 4096];
    now[0] = 9;
    assert!(m.page_is(0x4000, &now));
}

#[test]
fn ranges_past_the_end_change_the_last_page_before_panicking() {
    use std::panic::{catch_unwind, AssertUnwindSafe};

    let mut m = Mem::new();
    let last = 0xfffff000;
    assert_eq!(
        panic_text(catch_unwind(AssertUnwindSafe(|| m.map(last, 0x2000)))),
        "map of fffff000+2000: runs past the end of the 4 GB space"
    );
    assert_eq!(m.u32(last), 0);
    assert!(!m.is_mapped(0));
    assert_eq!(
        panic_text(catch_unwind(AssertUnwindSafe(|| m.unmap(last, 0x2000)))),
        "unmap of fffff000+2000: runs past the end of the 4 GB space"
    );
    assert_eq!(m.kept_pages(), 1);
    assert_eq!(m.page_state(0xfffff), KEPT);
    assert!(!m.is_mapped(0));
    assert_eq!(
        panic_text(catch_unwind(AssertUnwindSafe(|| m.unmap(0x1001, 0)))),
        "unmap of 00001001+0: not whole pages"
    );
}

#[test]
fn a_small_unmap_skips_a_page_marked_for_read_audit() {
    let mut m = Mem::new();
    m.map(0x10000, 4096);
    m.set_u8(0x10000, 7);
    m.read_audit_begin();
    m.unmap(0x10000, 4096);
    assert_eq!(m.page_state(0x10), TOUCH);
    assert_eq!(m.kept_pages(), 0);
    m.check_pages();
    assert_eq!(m.u8(0x10000), 7);
    assert_eq!(m.read_audit_end(), [(0x10000, 1)]);
    assert_eq!(m.page_state(0x10), MAPPED);
}
