use super::*;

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
}

/// The pages the store track handed over since the last look.
fn dirty(t: &track::Track) -> Vec<u32> {
    let mut v = Vec::new();
    t.take_dirty(|p| v.push(p));
    v
}

/// The store log: stores of every width and bulk writes noted in order with their bytes, runs
/// that continue each other joined, the skipped range left out, a paused write noted by place only; at its end
/// the one flag every store tests is off again.
#[test]
fn the_store_log_notes_writes_in_order() {
    let mut m = Mem::new();
    m.map(0x10000, 0x3000);
    m.set_u32(0x10000, 1);
    m.store_log_begin(0x12000, 0x13000);
    assert!(m.store_log_on() && m.store_diag);
    m.set_u32(0x10100, 0x1122_3344);
    m.set_u16(0x10104, 0x5566);
    m.store_log_mark(1, 7);
    m.set_u8(0x11000, 7);
    m.set_u32(0x12010, 9);
    m.store_log_pause(true);
    m.set_u32(0x10200, 5);
    m.store_log_pause(false);
    m.write(0x11010, &[1, 2, 3]);
    m.zero(0x11020, 2);
    let log = m.store_log_end();
    assert!(!m.store_log_on() && !m.store_diag);
    assert_eq!(
        log,
        [
            (0x10100, vec![0x44, 0x33, 0x22, 0x11, 0x66, 0x55]),
            (STORE_LOG_MARK + 1, vec![7, 0, 0, 0]),
            (0x11000, vec![7]),
            (
                STORE_LOG_MARK + STORE_LOG_QUIET,
                vec![0, 2, 1, 0, 4, 0, 0, 0]
            ),
            (0x11010, vec![1, 2, 3]),
            (0x11020, vec![0, 0]),
        ]
    );
    // Off: nothing more is noted.
    m.set_u32(0x10300, 1);
    assert!(m.store_log_end().is_empty());
}

/// The read audit: loads of every width and reads noted in order, paused stretches left out; stores still made;
/// at its end the pages are plainly mapped again and nothing more is noted.
#[test]
fn the_read_audit_notes_reads() {
    let mut m = Mem::new();
    m.map(0x10000, 0x2000);
    m.set_u32(0x10100, 7);
    m.read_audit_begin();
    assert_eq!(m.u32(0x10100), 7);
    m.set_u32(0x10200, 9);
    m.read_audit_pause(true);
    let _ = m.u16(0x10300);
    m.read_audit_pause(false);
    let mut b = [0u8; 3];
    m.read(0x10ffe, &mut b);
    let log = m.read_audit_end();
    assert_eq!(log, [(0x10100, 4), (0x10ffe, 2), (0x11000, 1)]);
    assert_eq!(m.u32(0x10200), 9);
    assert_eq!(m.page_state(0x10), MAPPED);
    let _ = m.u32(0x10100);
    assert!(m.read_audit_end().is_empty());
}

/// The store track: stores of every width, writes, zeroing and the interlocked words mark the
/// tracked pages they touch (both pages of a store across a page end), and only those; taking
/// the dirty pages clears them; off, nothing is tested.
#[test]
fn track_marks_the_tracked_pages_written() {
    let mut m = Mem::new();
    assert!(!m.store_diag, "off: the store test stays the one flag");
    m.map(0x0010_0000, 0x5000);
    let t = m.enable_track().unwrap();
    assert!(
        std::sync::Arc::ptr_eq(&t, &m.enable_track().unwrap()),
        "one track"
    );
    t.set_tracked(0x0010_1000, 0x2000, true);
    assert!(t.is_tracked(0x101) && t.is_tracked(0x102) && !t.is_tracked(0x103));
    assert_eq!(
        dirty(&t),
        vec![0x0010_1000, 0x0010_2000],
        "pages tracked from now on are checked once"
    );
    m.set_u32(0x0010_0010, 1);
    m.set_u8(0x0010_3010, 1);
    assert_eq!(dirty(&t), Vec::<u32>::new(), "untracked pages");
    m.set_u16(0x0010_1ffe, 7);
    assert_eq!(dirty(&t), vec![0x0010_1000]);
    assert_eq!(dirty(&t), Vec::<u32>::new(), "taken: cleared");
    // A store across the end of an untracked page into a tracked one.
    m.set_u32(0x0010_0ffe, 7);
    assert_eq!(dirty(&t), vec![0x0010_1000]);
    m.set_u64(0x0010_2ffc, 7);
    assert_eq!(dirty(&t), vec![0x0010_2000]);
    // What a store writes is written as ever (read before the zeroing below clears it).
    assert_eq!(m.u64(0x0010_2ffc), 7);
    m.set_f64(0x0010_2008, 1.5);
    m.set_u32(0x0010_1008, 1);
    assert_eq!(dirty(&t), vec![0x0010_1000, 0x0010_2000]);
    m.write(0x0010_0ff0, &[1; 0x20]);
    assert_eq!(dirty(&t), vec![0x0010_1000]);
    m.zero(0x0010_0000, 0x4000);
    assert_eq!(dirty(&t), vec![0x0010_1000, 0x0010_2000]);
    m.try_write(0x0010_2000, &[1, 2]).unwrap();
    assert_eq!(dirty(&t), vec![0x0010_2000]);
    assert!(m.atomic_u32(0x0010_1004).is_some());
    assert_eq!(dirty(&t), vec![0x0010_1000], "an interlocked word");
    assert_eq!(
        dirty(&t),
        vec![0x0010_1000],
        "and again at the next take (its operation follows the hand out)"
    );
    assert_eq!(dirty(&t), Vec::<u32>::new(), "then clean");
    t.set_tracked(0x0010_1000, 0x1000, false);
    m.set_u32(0x0010_1004, 9);
    assert_eq!(dirty(&t), Vec::<u32>::new(), "no longer tracked");
    assert_eq!(m.u32(0x0010_1004), 9);
    assert_eq!(m.u64(0x0010_2ffc), 0, "zeroed");
}

/// A freed block, and pages unmapped or mapped again, mark the tracked pages they cover.
#[test]
fn track_marks_frees_and_page_changes() {
    let mut m = Mem::new();
    let t = m.enable_track().unwrap();
    let block = m.alloc(0x40);
    let page = block & !0xfff;
    t.set_tracked(page, 0x1000, true);
    let _ = dirty(&t);
    m.free(block);
    assert_eq!(dirty(&t), vec![page], "the freed block");
    // The block handed out again is zeroed: its page is marked.
    let again = m.alloc(0x40);
    assert_eq!(again & !0xfff, page, "the same page reused");
    assert_eq!(dirty(&t), vec![page], "the reused block's zeroing");
    m.map(0x0800_0000, 0x2000);
    t.set_tracked(0x0800_1000, 0x1000, true);
    m.unmap(0x0800_0000, 0x2000);
    assert_eq!(dirty(&t), vec![0x0800_1000], "unmapped");
    m.map(0x0800_0000, 0x2000);
    assert_eq!(dirty(&t), vec![0x0800_1000], "mapped again");
}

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

/// [`Mem::same`] is [`Mem::try_read`] and a compare: true only when every byte is mapped and equal, across a
/// page's end too, for a difference in the eight-byte part, in the tail and in the next page alike.
#[test]
fn same_compares_in_place_as_a_read_and_compare() {
    let mut m = Mem::new();
    m.map(0x0010_0000, 0x2000);
    let at = 0x0010_0ff3u32;
    let bytes: Vec<u8> = (0..37u8)
        .map(|i| i.wrapping_mul(7).wrapping_add(1))
        .collect();
    m.write(at, &bytes);
    assert!(
        m.same(at, &bytes),
        "the bytes written, across the page's end"
    );
    assert!(m.same(at, &[]), "nothing to compare");
    assert!(m.same(at + 3, &bytes[3..14]), "a piece of them");
    for i in [0usize, 7, 8, 12, 13, 14, 36] {
        let mut other = bytes.clone();
        other[i] ^= 0x40;
        assert!(!m.same(at, &other), "byte {i} differs");
        let mut got = vec![0u8; other.len()];
        assert_eq!(
            m.try_read(at, &mut got).is_ok() && got == other,
            m.same(at, &other),
            "as a read and compare (byte {i})"
        );
    }
    // Unmapped: the page after the mapped range, and bytes running into it.
    assert!(!m.same(0x0010_2000, &[0]), "unmapped");
    let end = 0x0010_1ffc;
    let tail = [0u8; 8];
    assert!(!m.same(end, &tail), "running into an unmapped page");
    assert!(m.same(end, &tail[..4]), "the mapped part alone (zero)");
}

/// The write watch with the track on: both see a store.
#[test]
fn track_and_watch_together() {
    let mut m = Mem::new();
    m.map(0x0010_0000, 0x1000);
    let t = m.enable_track().unwrap();
    t.set_tracked(0x0010_0000, 0x1000, true);
    let _ = dirty(&t);
    m.watch(0x0010_0000, 8, false);
    m.set_u32(0x0010_0000, 5);
    assert_eq!(dirty(&t), vec![0x0010_0000]);
    assert_eq!(m.take_watch_hits().len(), 1, "the watch saw it");
}

#[test]
fn release_store_preserves_nonshared_track_and_watch() {
    let mut m = Mem::new();
    m.map(0x0010_0000, 0x1000);
    let t = m.enable_track().unwrap();
    t.set_tracked(0x0010_0000, 0x1000, true);
    let _ = dirty(&t);
    m.watch(0x0010_0000, 8, false);
    m.set_u32_release(0x0010_0004, 0x1234_5678);
    assert_eq!(m.u32(0x0010_0004), 0x1234_5678);
    assert_eq!(dirty(&t), vec![0x0010_0000]);
    let hits = m.take_watch_hits();
    assert_eq!(hits.len(), 1);
    assert_eq!(
        (hits[0].addr, hits[0].old, hits[0].new, hits[0].kind),
        (0x0010_0004, 0, 0x1234_5678, WatchKind::Write)
    );
}

#[test]
fn release_store_is_shared_and_keeps_the_track_atomic_mark() {
    let mut m = Mem::new();
    m.map(0x0010_0000, 0x2000);
    let t = m.enable_track().unwrap();
    t.set_tracked(0x0010_0000, 0x1000, true);
    m.start_sharing();
    let _ = dirty(&t);
    m.set_u32_release(0x0010_0004, 0x8765_4321);
    assert_eq!(dirty(&t), vec![0x0010_0000]);
    let other = m.view();
    assert_eq!(
        other
            .atomic_u32(0x0010_0004)
            .unwrap()
            .load(std::sync::atomic::Ordering::Acquire),
        0x8765_4321
    );
}

#[test]
fn release_store_shared_fallback_retains_unaligned_and_fault_behavior() {
    let mut m = Mem::new();
    m.map(0x0010_0000, 0x2000);
    m.start_sharing();
    assert!(m.atomic_u32(0x0010_0ffe).is_none());
    m.set_u32_release(0x0010_0ffe, 0x1122_3344);
    assert_eq!(m.view().u32(0x0010_0ffe), 0x1122_3344);
    let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        m.set_u32_release(0x0020_0000, 0);
    }));
    assert!(
        stopped.is_err(),
        "an unmapped release store must still fault"
    );
}

/// A span reads what `Mem::u32` reads, only where its page and the next are plainly mapped.
#[test]
fn span_reads_as_u32_where_both_pages_are_mapped() {
    let mut m = Mem::new();
    m.map(0x0010_0000, 0x3000);
    m.set_u32(0x0010_0ffe, 0x1122_3344);
    m.set_u32(0x0010_1e00, 0x5566_7788);
    let s = m.span(0x0010_0f00).expect("both pages mapped");
    assert_eq!(s.u32(0xfe), 0x1122_3344, "across the page's end");
    assert_eq!(s.u32(0xf00), 0x5566_7788, "in the next page");
    assert_eq!(s.u32(SPAN - 4), m.u32(0x0010_0f00 + SPAN - 4));
    // The last mapped page (the next one is not), an unmapped page, address 0.
    assert!(m.span(0x0010_2000).is_none());
    assert!(m.span(0x0020_0000).is_none());
    assert!(m.span(0).is_none());
}

/// A page the touch census tracks (its accesses counted on the slow path) gives no span, so a
/// read-ahead never reads it and the census counts only the walk's own reads; the page before it
/// gives none either (its next page is the tracked one).
#[test]
fn span_gives_none_on_a_page_the_touch_census_tracks() {
    let mut m = Mem::new();
    m.map(0x0010_0000, 0x4000);
    m.enable_touch(TouchSpec::default());
    assert!(m.span(0x0010_1000).is_some(), "plainly mapped");
    m.touch_tag_range(0x0010_2000, 0x40, 0, 0);
    assert!(m.span(0x0010_2000).is_none(), "the tracked page");
    assert!(m.span(0x0010_1000).is_none(), "the page before it");
    assert!(m.span(0x0010_0000).is_some(), "two pages before");
}

#[test]
#[should_panic(expected = "span read past its end")]
fn span_refuses_a_read_past_its_end() {
    let mut m = Mem::new();
    m.map(0x0010_0000, 0x3000);
    let s = m.span(0x0010_0000).expect("mapped");
    let off = std::hint::black_box(SPAN - 3);
    s.u32(off);
}

#[test]
fn loader_addresses_lie_in_the_platform_area() {
    for code in [
        crate::units::platform::loader::PROC_CODE,
        crate::units::platform::loader::KERNEL32_MODULE,
    ] {
        assert!(PLATFORM_AREA.contains(&code), "{code:08x}");
        assert!(code < HELPER_AREA.start, "{code:08x}");
    }
}

/// A word written just past a guarded block is found when the block is freed, with the
/// functions that allocated and freed it; writes inside it are not.
#[test]
fn the_block_check_finds_a_write_past_the_end_at_free() {
    let mut m = Mem::new();
    m.enable_block_check(false, false);
    m.set_check_fn(0x0055_3bb0);
    let a = m.alloc(0x20);
    assert_eq!(m.block_size(a), Some(0x20));
    m.set_u32(a + 0x1c, 7);
    m.free(a);
    assert!(m.take_block_reports().is_empty());
    let b = m.alloc(0x20);
    m.set_u32(b + 0x20, 0);
    m.set_check_fn(0x0040_1000);
    m.free(b);
    let r = m.take_block_reports();
    assert_eq!(r.len(), 1, "{r:?}");
    assert!(r[0].contains("+0x20..+0x24 changed"), "{}", r[0]);
    assert!(r[0].contains("allocated while 00553bb0 ran"), "{}", r[0]);
    assert!(r[0].contains("while 00401000 ran"), "{}", r[0]);
}

/// With `store`, the store into the guard is reported at once, naming the writer; the
/// slack between the size asked and the 8-byte rounding is guarded too.
#[test]
fn the_block_check_names_the_writer_with_store() {
    let mut m = Mem::new();
    m.enable_block_check(true, false);
    let a = m.alloc(0x1c);
    m.set_check_fn(0x004e_75d0);
    m.set_u32(a + 0x18, 1);
    assert!(m.take_block_reports().is_empty());
    m.set_u32(a + 0x1c, 2);
    let r = m.take_block_reports();
    assert_eq!(r.len(), 1, "{r:?}");
    assert!(r[0].starts_with("004e75d0 wrote 4 byte(s)"), "{}", r[0]);
    assert!(r[0].contains("+0x1c into block"), "{}", r[0]);
    // A write well outside any block is not a finding.
    let c = m.alloc(0x100);
    m.write(c, &[1; 0x100]);
    assert!(m.take_block_reports().is_empty());
}

/// With the check on, `stop` panics at the finding.
#[test]
#[should_panic(expected = "NV_BLOCK_CHECK")]
fn the_block_check_stops_when_asked() {
    let mut m = Mem::new();
    m.enable_block_check(true, true);
    let a = m.alloc(8);
    m.set_u8(a + 8, 1);
}

/// With the freed check, a store that runs past a live block's end and on into a freed
/// neighbour is named for the live block's own guard, which it reaches first.
#[test]
fn an_overrun_into_a_freed_neighbour_names_the_overrun_block() {
    let mut m = Mem::new();
    m.enable_freed_check(false);
    let live = m.alloc(0x20);
    let neighbour = m.alloc(0x20);
    assert_eq!(neighbour, live + 0x20 + GUARD);
    m.free(neighbour);
    m.write(live, &[1; 0x34]);
    let reports = m.take_block_reports();
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert!(
        reports[0].contains(&format!("+0x20 into block {live:08x}"))
            && reports[0].contains("past its end"),
        "{}",
        reports[0]
    );
}

/// The write watch records changing stores, frees and re-allocation of a watched range
/// and nothing outside it; a frees-only range sees only its free.
#[test]
fn watch_records_changes_frees_and_reuse() {
    let mut m = Mem::new();
    let a = m.alloc(0x18);
    let b = m.alloc(0x10);
    assert!(!m.has_watch_hits());
    m.watch(a, 0x14, false);
    m.watch(b, 0x10, true);
    m.set_u32(a + 4, 0x1234);
    m.set_u32(a + 4, 0x1234); // unchanged: no event
    m.set_u32(a + 0x14, 9); // past the range
    m.set_u32(b, 7); // frees only
    let hits = m.take_watch_hits();
    assert_eq!(hits.len(), 1);
    assert_eq!(
        (
            hits[0].start,
            hits[0].addr,
            hits[0].len,
            hits[0].old,
            hits[0].new,
            hits[0].kind
        ),
        (a, a + 4, 4, 0, 0x1234, WatchKind::Write)
    );
    m.write(a, &[1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(m.take_watch_hits()[0].new, 0x0807_0605_0403_0201);
    m.free(b);
    m.free(a);
    let kinds: Vec<(u32, WatchKind)> = m
        .take_watch_hits()
        .iter()
        .map(|h| (h.start, h.kind))
        .collect();
    assert_eq!(kinds, vec![(b, WatchKind::Free), (a, WatchKind::Free)]);
    assert_eq!(m.alloc(0x18), a);
    let hits = m.take_watch_hits();
    assert_eq!(
        (hits[0].kind, hits[0].old),
        (WatchKind::Alloc, 0x0807_0605_0403_0201)
    );
    m.unwatch(a);
    m.unwatch(b);
    m.set_u32(a, 5);
    assert!(!m.has_watch_hits());
}

#[test]
fn unmapped_reads_fault() {
    let m = Mem::new();
    let mut b = [0; 4];
    assert_eq!(m.try_read(0x0118_3000, &mut b), Err(Fault(0x0118_3000)));
}

#[test]
fn values_cross_pages() {
    let mut m = Mem::new();
    m.map(0x1000, 0x2000);
    m.set_u32(0x1ffe, 0xdead_beef);
    assert_eq!(m.u32(0x1ffe), 0xdead_beef);
    m.set_f64(0x1ffc, 1.25);
    assert_eq!(m.f64(0x1ffc), 1.25);
}

/// The fixed-size accessors read and write every width at every offset of a page, and
/// across the page's end into the next mapped page, as bytes would.
#[test]
fn scalar_accessors_match_byte_reads_at_every_offset() {
    let mut m = Mem::new();
    m.map(0x1000, 0x2000);
    for (i, a) in (0x1ff0..0x2010u32).enumerate() {
        m.set_u8(a, i as u8 ^ 0x5a);
    }
    for a in 0x1ff0..0x2008u32 {
        let b = m.bytes(a, 8);
        assert_eq!(m.u8(a), b[0]);
        assert_eq!(m.u16(a), u16::from_le_bytes(b[..2].try_into().unwrap()));
        assert_eq!(m.u32(a), u32::from_le_bytes(b[..4].try_into().unwrap()));
        assert_eq!(m.u64(a), u64::from_le_bytes(b.try_into().unwrap()));
    }
    for a in 0x1ff8..0x2001u32 {
        m.set_u64(a, 0x0102_0304_0506_0708);
        assert_eq!(m.bytes(a, 8), [8, 7, 6, 5, 4, 3, 2, 1]);
        m.set_u16(a, 0xa1b2);
        assert_eq!(m.bytes(a, 2), [0xb2, 0xa1]);
    }
}

/// A read of an unmapped page faults with the address, from the fast path and from a
/// read that crosses into the unmapped page (with the first unmapped byte's address).
#[test]
#[should_panic(expected = "read of unmapped memory at 00005000")]
fn unmapped_scalar_reads_name_the_address() {
    Mem::new().u32(0x5000);
}

#[test]
#[should_panic(expected = "read of unmapped memory at 00002000")]
fn reads_into_an_unmapped_page_name_its_first_byte() {
    let mut m = Mem::new();
    m.map(0x1000, 0x1000);
    m.u32(0x1ffe);
}

/// A write that crosses into an unmapped page writes the mapped part, then faults there.
#[test]
fn writes_into_an_unmapped_page_fault_after_the_mapped_part() {
    let mut m = Mem::new();
    m.map(0x1000, 0x1000);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        m.set_u32(0x1ffe, 0xaabb_ccdd)
    }));
    assert!(r.is_err());
    assert_eq!(m.bytes(0x1ffe, 2), [0xdd, 0xcc]);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let m = Mem::new();
        m.set_u8(0x7000, 1)
    }));
    let why = r.unwrap_err();
    assert_eq!(
        why.downcast_ref::<String>().map(String::as_str),
        Some("write to unmapped memory at 00007000")
    );
}

/// `zero` clears a range across pages.
#[test]
fn zero_clears_across_pages() {
    let mut m = Mem::new();
    m.map(0x1000, 0x2000);
    m.write(0x1ff0, &[0xff; 0x20]);
    m.zero(0x1ff4, 0x18);
    let b = m.bytes(0x1ff0, 0x20);
    assert_eq!(&b[..4], &[0xff; 4]);
    assert!(b[4..0x1c].iter().all(|&x| x == 0));
    assert_eq!(&b[0x1c..], &[0xff; 4]);
}

/// A freed block comes back zeroed for the next request of its pool. (It was a 16-byte
/// request taking the freed 12-byte block; the exe's pools keep those apart:
/// `freed_blocks_come_back_only_to_their_exe_pool`.)
#[test]
fn heap_reuses_freed_blocks() {
    let mut m = Mem::new();
    let a = m.alloc(12);
    let b = m.alloc(12);
    assert_eq!(b, a + 16);
    m.set_u32(a, 7);
    m.free(a);
    let c = m.alloc(10);
    assert_eq!(c, a);
    assert_eq!(m.u32(c), 0, "reused blocks are zeroed");
    m.free(0);
}

#[test]
fn strings() {
    let mut m = Mem::new();
    let a = m.alloc(16);
    m.set_cstr(a, b"Goodsprings");
    assert_eq!(m.cstr(a), b"Goodsprings");
}

/// Freeing 0 does nothing: no block, no change to the heap.
#[test]
fn freeing_null_does_nothing() {
    let mut m = Mem::new();
    let a = m.alloc(0x40);
    m.free(0);
    assert_eq!(m.live.len(), 1);
    assert_eq!(m.heap.top(), a + 0x40);
    m.check_heap();
}

/// Several freed blocks of one size come back newest first, as before the bins, for sizes
/// the quick stacks hold and bigger ones (the bins) alike.
#[test]
fn same_size_blocks_come_back_newest_first() {
    for size in [0x18, 0x1f8, 0x1000, 0x2000] {
        let mut m = Mem::new();
        let blocks: Vec<u32> = (0..5).map(|_| m.alloc(size)).collect();
        m.free(blocks[1]);
        m.free(blocks[3]);
        assert_eq!(m.alloc(size), blocks[3]);
        assert_eq!(m.alloc(size), blocks[1]);
        assert_eq!(m.alloc(size), blocks[4] + size);
        m.check_heap();
    }
}

/// The exe's pools (MemoryManager::SpecifyPools 00866770): a freed block comes back only for
/// a request of its own pool (12 is not 16, 28 is not 32), newest first. Before, a request of
/// 16 bytes took a freed 12-byte block: the inventory entry a 16-byte interface object took
/// in the weapon-mod crash, which the exe's Pool 12 and Pool 16 can't do.
#[test]
fn freed_blocks_come_back_only_to_their_exe_pool() {
    let mut m = Mem::new();
    for (freed, other) in [(0xc, 0x10), (0x20, 0x1c), (0x10, 0xc)] {
        let a = m.alloc(freed);
        let _fence = m.alloc(0x40);
        m.free(a);
        assert_ne!(m.alloc(other), a, "{freed:#x} reused by {other:#x}");
        assert_eq!(m.alloc(freed), a);
    }
    m.check_heap();
}

/// Every pair of the exe's pools whose blocks the heap holds at the same 8-rounded size (12
/// and 16, 20 and 24, .., 100 and 104, 596's 600 and none): a freed block of one never serves
/// the other, both ways, with the block check's guard too; a request of the same pool takes
/// it back.
#[test]
fn pools_that_share_a_rounded_size_stay_apart() {
    let pairs = [
        (12, 16),
        (20, 24),
        (28, 32),
        (36, 40),
        (44, 48),
        (52, 56),
        (76, 80),
        (92, 96),
        (100, 104),
    ];
    for check in [false, true] {
        let mut m = Mem::new();
        if check {
            m.enable_block_check(false, true);
        }
        for (odd, even) in pairs {
            assert_eq!(block_bytes(odd), block_bytes(even));
            for (freed, other) in [(odd, even), (even, odd)] {
                let a = m.alloc(freed);
                let _fence = m.alloc(8);
                m.free(a);
                let b = m.alloc(other);
                assert_ne!(b, a, "{freed} reused by {other} (check {check})");
                assert_eq!(m.alloc(freed), a, "{freed} (check {check})");
                m.free(b);
                assert_eq!(m.alloc(other), b);
            }
        }
        m.check_heap();
    }
}

/// The pool each request goes to, at every boundary of `MemoryManager::Allocate` (00aa3e40,
/// its size rounded up to 4, at least 8, then the pool of exactly that size) and its fallback
/// 00aa4960 (below 300 the pool of the size rounded up to 16; below 0x200 that or the one of
/// it rounded up to 32; below 0x240 the 576-byte pool; none from there, but the 596-byte
/// pool's exact size); the block the heap holds is that pool's size rounded up to 8.
#[test]
fn requests_go_to_the_exe_pool_for_their_size() {
    for (asked, pool) in [
        (0, 8),
        (1, 8),
        (8, 8),
        (9, 12),
        (12, 12),
        (13, 16),
        (0x3d, 64),
        // 68 has no pool: 80, its size rounded up to 16.
        (0x41, 80),
        (0x44, 80),
        (0x4c, 76),
        (0x51, 96),
        (0x59, 92),
        // 132: no pool of 132 or 144, so the general heap (rounded to 8).
        (0x84, 136),
        (0xed, 240),
        (0xf4, 256),
        (0x101, 272),
        (0x120, 288),
        // From 300 on 00aa4960 tries the size rounded up to 32 as well.
        (0x12c, 304),
        (0x154, 344),
        (0x190, 400),
        (0x1a0, 416),
        (0x1c8, 480),
        (0x1e4, 488),
        (0x1fc, 508),
        (0x1fd, 576),
        (0x23c, 576),
        (0x240, 576),
        (0x241, 0x248),
        (0x254, 596),
        (0x3fc, 0x400),
        (0x1000, 0x1000),
    ] {
        assert_eq!(heap::pool_size(asked), pool, "{asked:#x}");
        assert_eq!(block_bytes(asked), heap::class_bytes(pool), "{asked:#x}");
    }
    // Requests of one pool share its blocks: a freed 0x41-byte block (Pool 80) serves an
    // 80-byte request, and a freed 0x204-byte one (Pool 576) a 0x240-byte one.
    let mut m = Mem::new();
    for (freed, same) in [(0x41, 0x50), (0x204, 0x240)] {
        let a = m.alloc(freed);
        assert_eq!(m.block_size(a), Some(block_bytes(same)));
        let _fence = m.alloc(8);
        m.free(a);
        assert_eq!(m.alloc(same), a);
    }
    m.check_heap();
}

/// A big freed block serves smaller requests from its start, zero-filled, and the rest of it
/// serves the next.
#[test]
fn a_big_freed_block_serves_smaller_requests() {
    let mut m = Mem::new();
    let big = m.alloc(4 << 20);
    let after = m.alloc(0x40);
    m.write(big, &[0xab; 0x100]);
    m.free(big);
    let a = m.alloc(1 << 20);
    assert_eq!(a, big);
    assert_eq!(m.bytes(a, 0x100), vec![0; 0x100]);
    assert_eq!(m.alloc(0x300), big + (1 << 20));
    assert_eq!(m.alloc((3 << 20) - 0x300), big + (1 << 20) + 0x300);
    assert_eq!(m.heap_top(), after + 0x40);
    m.check_heap();
}

/// Freed blocks at the top lower the heap's next fresh address (merging on the way down);
/// `heap_top` keeps the highest it reached.
#[test]
fn freed_blocks_at_the_top_lower_it() {
    let mut m = Mem::new();
    // Bigger than the quick stacks take, so a freed block goes straight to the bins.
    let a = m.alloc(0x2000);
    let b = m.alloc(0x2000);
    let c = m.alloc(0x2000);
    let peak = m.heap_top();
    m.free(a);
    m.free(c);
    assert_eq!(m.heap.top(), c);
    m.free(b);
    assert_eq!(m.heap.top(), HEAP_BASE);
    assert_eq!(m.heap_top(), peak);
    m.check_heap();
    assert_eq!(m.alloc(0x1000), a);
}

/// Blocks leaving the freed-block check's quarantine merge with free neighbours in the bins,
/// even small ones.
#[test]
fn blocks_leaving_the_quarantine_merge() {
    let mut m = Mem::new();
    m.enable_freed_check(false);
    m.check.as_deref_mut().unwrap().quarantine_limit = 0x90;
    let blocks: Vec<u32> = (0..3).map(|_| m.alloc(0x40)).collect();
    let keep = m.alloc(8);
    assert_eq!(blocks[1], blocks[0] + 0x40 + GUARD);
    m.free(blocks[0]);
    assert_eq!(m.heap.free_blocks(), 0, "held back");
    m.free(blocks[1]);
    assert_eq!(m.heap.free_block_at(blocks[0]), Some((blocks[0], 0x50)));
    m.free(blocks[2]);
    assert_eq!(m.heap.free_block_at(blocks[0]), Some((blocks[0], 0xa0)));
    assert_eq!(m.heap.quick_blocks(), 0);
    m.check_heap();
    assert_eq!(m.alloc(0x90), blocks[0]);
    m.free(keep);
    m.check_heap();
    assert!(m.take_block_reports().is_empty());
}

/// A request bigger than the heap's largest range stops as a full heap does, whatever its
/// size: up to 0xFFFFFFFF, which rounded up to 8 is no bytes at all.
#[test]
fn a_request_bigger_than_the_heap_stops_as_a_full_heap_does() {
    for size in [HEAP_END - HEAP_HIGH_BASE + 1, 0xffff_fff0, u32::MAX] {
        let mut m = Mem::new();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.alloc(size)));
        let why = r.unwrap_err();
        let text = why.downcast_ref::<String>().cloned().unwrap_or_default();
        assert!(
            text.starts_with(&format!("heap exhausted allocating {size} bytes (live 0 ")),
            "{size:#x}: {text}"
        );
    }
}

/// A full heap stops with its state: live and free bytes, the largest free block, the sizes
/// holding the most.
#[test]
fn heap_exhausted_reports_the_heap() {
    let mut m = Mem::new();
    let _a = m.alloc(0x100);
    let b = m.alloc(1 << 20);
    let _c = m.alloc(0x100);
    m.free(b);
    // The rest of the heap as one block per range, taken without mapping its pages.
    m.fill_heap();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.alloc(2 << 20)));
    let why = r.unwrap_err();
    let text = why.downcast_ref::<String>().cloned().unwrap_or_default();
    assert!(
        text.starts_with("heap exhausted allocating 2097152 bytes (live 4 blocks "),
        "{text}"
    );
    assert!(
        text.contains("free 1MB in 1 blocks, the largest 1048576 bytes"),
        "{text}"
    );
    let high = HEAP_END - HEAP_HIGH_BASE;
    assert!(text.contains(&format!("most live 1x{high}=")), "{text}");
    assert!(text.contains("2x256=0MB"), "{text}");
    assert!(
        text.contains("quick stacks 0KB in 0 blocks (moved to the bins first)"),
        "{text}"
    );
    assert!(text.contains("most free 1x1048576=1MB)"), "{text}");
}

/// The stop names what waited in the quick stacks when the request came: the request moved
/// it all to the bins before giving up, so the stacks are empty by the time of the report.
/// Here 64 freed 0x40-byte blocks, each with a live block after it, cannot make 0x100 bytes.
#[test]
fn heap_exhausted_names_what_waited_in_the_quick_stacks() {
    let mut m = Mem::new();
    let blocks: Vec<u32> = (0..64)
        .map(|_| {
            let a = m.alloc(0x40);
            m.alloc(8);
            a
        })
        .collect();
    m.fill_heap();
    for &a in &blocks {
        m.free(a);
    }
    assert_eq!((m.heap.quick_blocks(), m.heap.quick_bytes()), (64, 0x1000));
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.alloc(0x100)));
    let text = panic_text(r);
    assert!(
        text.contains("free 0MB in 64 blocks, the largest 64 bytes, quick stacks 4KB in 64 blocks"),
        "{text}"
    );
    assert_eq!(m.heap.quick_blocks(), 0);
}

/// A nearly full, fragmented heap serves a request from a free block that fits even when
/// eight newer, smaller blocks of the same bin sit in front of it (0x2000, 0x2080 and 0x20f8
/// share a bin).
#[test]
fn a_full_heap_serves_a_request_from_deep_in_its_bin() {
    let mut m = Mem::new();
    let fitting = m.alloc(0x20f8);
    m.alloc(8);
    let smaller: Vec<u32> = (0..8)
        .map(|_| {
            let a = m.alloc(0x2000);
            m.alloc(8);
            a
        })
        .collect();
    m.fill_heap();
    m.free(fitting);
    for a in smaller {
        m.free(a);
    }
    m.check_heap();
    assert_eq!(m.alloc(0x2080), fitting);
    assert_eq!(
        m.heap.free_block_at(fitting + 0x2080),
        Some((fitting + 0x2080, 0x78))
    );
    m.check_heap();
}

/// Once the lower range is used up, the heap goes on in the upper range, from 0x80000000: a
/// block there reads and writes like any other (across its pages too) and frees; the lower
/// range's free blocks still serve first; when the upper range empties, the top goes back
/// to the lower range.
#[test]
fn the_heap_goes_on_above_2_gb_once_the_lower_range_is_used() {
    let mut m = Mem::new();
    let low = m.alloc(0x100);
    assert!(low < HEAP_LOW_END);
    let (filler, _) = m.fill_lower_range().unwrap();
    let a = m.alloc(0x3000);
    assert_eq!(a, HEAP_HIGH_BASE);
    assert!(m.bytes(a, 0x3000).iter().all(|&b| b == 0));
    m.set_u32(a, 0x1122_3344);
    m.set_u64(a + 0xffc, 0x5566_7788_99aa_bbcc);
    m.set_u32(a + 0x2ffc, 0xdead_beef);
    assert_eq!(m.u32(a), 0x1122_3344);
    assert_eq!(m.u64(a + 0xffc), 0x5566_7788_99aa_bbcc);
    assert_eq!(m.u32(a + 0x1000), 0x5566_7788);
    assert_eq!(m.u32(a + 0x2ffc), 0xdead_beef);
    assert_eq!(m.block_size(a), Some(0x3000));
    let b = m.alloc(0x2000);
    assert_eq!(b, a + 0x3000);
    assert_eq!(m.heap_top(), b + 0x2000);
    m.check_heap();
    // A freed block of the lower range serves the next request it fits.
    m.free(low);
    assert_eq!(m.alloc(0x100), low);
    // A freed block up there is reused, zero-filled, and counts as available again.
    let room = m.heap_available();
    m.free(a);
    assert_eq!(m.heap_available(), room + 0x3000);
    assert_eq!(m.alloc(0x3000), a);
    assert_eq!(m.u32(a), 0, "zero-filled");
    assert_eq!(m.heap_available(), room);
    // Freeing the upper blocks merges them and brings the top back to the lower range.
    m.free(a);
    assert_eq!(m.heap.free_block_at(a), Some((a, 0x3000)));
    m.free(b);
    assert_eq!(m.heap.top(), HEAP_LOW_END);
    assert_eq!(m.heap.free_blocks(), 0);
    assert_eq!(m.heap_top(), b + 0x2000, "the peak stays");
    m.check_heap();
    m.free(filler);
    assert_eq!(m.heap.top(), filler);
    m.check_heap();
    assert_eq!(m.alloc(0x3000), filler);
}

/// The rest of the lower range above the top, when it is too small for a request, becomes
/// a free block that later requests take; a block never spans the platform's addresses.
#[test]
fn the_lower_range_rest_stays_usable_after_the_move_up() {
    let mut m = Mem::new();
    let (filler, size) = m.fill_lower_range().unwrap();
    m.free(filler);
    assert_eq!(m.heap.top(), HEAP_BASE);
    // Leave 0x2000 bytes at the end of the lower range.
    let big = m.heap.take(size - 0x2000).unwrap();
    m.live.insert(big, size - 0x2000);
    let a = m.alloc(0x3000);
    assert_eq!(a, HEAP_HIGH_BASE);
    assert_eq!(
        m.heap.free_block_at(HEAP_LOW_END - 0x2000),
        Some((HEAP_LOW_END - 0x2000, 0x2000))
    );
    let b = m.alloc(0x1800);
    assert_eq!(b, HEAP_LOW_END - 0x2000);
    m.set_u32(b + 0x17fc, 0x0bad_f00d);
    assert_eq!(m.u32(b + 0x17fc), 0x0bad_f00d);
    assert!(
        !m.is_mapped(HEAP_LOW_END),
        "nothing of the heap is in the platform's area"
    );
    m.check_heap();
    // Too big for the upper range: the heap is exhausted, not wrapped.
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        m.alloc(HEAP_END - HEAP_HIGH_BASE)
    }));
    assert!(panic_text(r).starts_with("heap exhausted"));
}

/// The freed-block check's words lie above the heap's upper range, so a pointer read from a
/// freed block there still faults and names the block.
#[test]
fn freed_words_lie_above_the_heap() {
    for a in [HEAP_BASE, HEAP_LOW_END - 8, HEAP_HIGH_BASE, HEAP_END - 8] {
        let w = freed_word(a);
        assert!((HEAP_END..0xff00_0000).contains(&w), "{a:08x}: {w:08x}");
    }
    assert!(PLATFORM_AREA.contains(&HEAP_LOW_END) && !PLATFORM_AREA.contains(&HEAP_HIGH_BASE));
    let mut m = Mem::new();
    m.enable_freed_check(false);
    m.fill_lower_range();
    let a = m.alloc(0x40);
    assert!(a >= HEAP_HIGH_BASE);
    m.free(a);
    assert_eq!(m.u32(a + 4), freed_word(a));
    let named = m.freed_block_of(freed_word(a) + 4).unwrap();
    assert!(named.contains(&format!("freed block {a:08x}")), "{named}");
    assert!(!m.is_mapped(freed_word(a)));
}

/// A small pseudo-random generator (xorshift64) for the tests below.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 32) as u32
    }
    fn below(&mut self, n: u32) -> u32 {
        self.next() % n
    }
}

/// Random allocations and frees of mixed sizes, checked against a shadow list of the live
/// blocks: every block is 8-byte aligned, inside `[HEAP_BASE, top)`, disjoint from every
/// other live block and zero-filled when handed out, and keeps what was written into it;
/// the heap's own bookkeeping is checked as it goes. With `freed_check`, the freed-block
/// check holds blocks back and lets them go into the bins.
fn stress(freed_check: bool, seed: u64) {
    let mut m = Mem::new();
    if freed_check {
        m.enable_freed_check(false);
        m.check.as_deref_mut().unwrap().quarantine_limit = 0x4_0000;
    }
    let big = if freed_check { 0x1_0000 } else { 0x10_0000 };
    let mut rng = Rng(seed);
    let mut shadow: BTreeMap<u32, (u32, u32)> = BTreeMap::new();
    let mut order: Vec<u32> = Vec::new();
    for step in 0..20_000u32 {
        let grow = order.len() < 50 || (order.len() < 3000 && rng.below(100) < 55);
        if grow {
            let asked = match rng.below(100) {
                0..=4 => 0,
                5..=74 => rng.below(300),
                75..=97 => 300 + rng.below(6000),
                _ => 0x1_0000 + rng.below(big),
            };
            let a = m.alloc(asked);
            let size = *m.live.get(&a).expect("a live block") & !ODD_POOL;
            assert_eq!(a % 8, 0);
            assert!(
                a >= HEAP_BASE && a + size <= m.heap.top(),
                "{a:08x}+{size:x}"
            );
            if let Some((&p, &(ps, _))) = shadow.range(..a).next_back() {
                assert!(p + ps <= a, "{a:08x} overlaps {p:08x}+{ps:x}");
            }
            if let Some((&n, _)) = shadow.range(a..).next() {
                assert!(a + size <= n, "{a:08x}+{size:x} overlaps {n:08x}");
            }
            assert!(m.bytes(a, asked.min(64)).iter().all(|&x| x == 0));
            let words = asked / 4;
            if words > 0 {
                m.set_u32(a, step);
                m.set_u32(a + (words - 1) * 4, step);
            }
            shadow.insert(a, (size, words));
            order.push(a);
        } else {
            let a = order.swap_remove(rng.below(order.len() as u32) as usize);
            let (_, words) = shadow.remove(&a).unwrap();
            if words > 0 {
                let tag = m.u32(a);
                assert_eq!(
                    m.u32(a + (words - 1) * 4),
                    tag,
                    "block {a:08x} was overwritten"
                );
            }
            m.free(a);
        }
        if step % 1000 == 0 {
            m.check_heap();
        }
    }
    m.check_heap();
    for a in order {
        m.free(a);
    }
    m.check_heap();
    assert!(m.take_block_reports().is_empty());
}

#[test]
fn random_allocs_and_frees_never_overlap() {
    stress(false, 0x2545_f491_4f6c_dd1d);
}

#[test]
fn random_allocs_and_frees_never_overlap_with_the_freed_check() {
    stress(true, 0x9e37_79b9_7f4a_7c15);
}

/// The allocator before the bins, kept for the comparisons below: fresh blocks from a bump
/// pointer, and a freed block reused only by a later request of exactly its size, newest
/// first (indexed by size / 8 up to 4096 bytes, a map above).
struct OldHeap {
    brk: u32,
    small_free: Vec<Vec<u32>>,
    free: crate::engine::AddrMap<u32, Vec<u32>>,
}

impl OldHeap {
    fn new() -> Self {
        OldHeap {
            brk: HEAP_BASE,
            small_free: vec![Vec::new(); 4096 / 8 + 1],
            free: Default::default(),
        }
    }
    #[inline]
    fn list(&mut self, size: u32) -> &mut Vec<u32> {
        if size <= 4096 {
            &mut self.small_free[(size / 8) as usize]
        } else {
            self.free.entry(size).or_default()
        }
    }
    #[inline]
    fn take(&mut self, size: u32) -> u32 {
        if let Some(a) = self.list(size).pop() {
            return a;
        }
        let a = self.brk;
        assert!(
            (a as u64 + size as u64) <= HEAP_END as u64,
            "old heap exhausted"
        );
        self.brk += size;
        a
    }
}

/// One step of a replayed pattern: allocate object `id` with `size` bytes, or free it.
enum Op {
    Alloc(usize, u32),
    Free(usize),
}

/// Cells loaded and unloaded as the open world does: each round allocates a cell of 300
/// objects of varied sizes (70% up to 256 bytes, 25% 1-16 KB, 5% 16-256 KB, any multiple of
/// 8), unloads the oldest when more than four are loaded, and replaces 200 random objects of
/// the loaded cells. Answers the steps, each object's size, the most bytes live at once and
/// the step where the second half of the rounds starts.
fn cell_churn(rounds: usize) -> (Vec<Op>, Vec<u32>, u64, usize) {
    fn size(rng: &mut Rng) -> u32 {
        match rng.below(100) {
            0..=69 => 8 + rng.below(32) * 8,
            70..=94 => 1024 + rng.below(1920) * 8,
            _ => 16384 + rng.below(30720) * 8,
        }
    }
    let mut rng = Rng(0x0123_4567_89ab_cdef);
    let mut ops = Vec::new();
    let mut sizes: Vec<u32> = Vec::new();
    let mut cells: std::collections::VecDeque<Vec<usize>> = Default::default();
    let (mut live, mut most) = (0u64, 0u64);
    let mut half = 0;
    for round in 0..rounds {
        if round == rounds / 2 {
            half = ops.len();
        }
        let mut cell = Vec::new();
        for _ in 0..300 {
            let s = size(&mut rng);
            ops.push(Op::Alloc(sizes.len(), s));
            cell.push(sizes.len());
            sizes.push(s);
            live += u64::from(s);
            most = most.max(live);
        }
        cells.push_back(cell);
        if cells.len() > 4 {
            for id in cells.pop_front().unwrap() {
                ops.push(Op::Free(id));
                live -= u64::from(sizes[id]);
            }
        }
        for _ in 0..200 {
            let c = rng.below(cells.len() as u32) as usize;
            let k = rng.below(cells[c].len() as u32) as usize;
            let old = cells[c][k];
            ops.push(Op::Free(old));
            live -= u64::from(sizes[old]);
            let s = size(&mut rng);
            ops.push(Op::Alloc(sizes.len(), s));
            cells[c][k] = sizes.len();
            sizes.push(s);
            live += u64::from(s);
            most = most.max(live);
        }
    }
    (ops, sizes, most, half)
}

/// The fragmentation the open world showed ("heap exhausted" with 901 MB on the free lists):
/// with sizes that seldom repeat exactly, the old allocator's top keeps climbing with every
/// cell loaded, while the heap's stays within a small multiple of the bytes live at once and
/// stops climbing.
#[test]
fn churn_of_varied_sizes_keeps_the_heap_bounded() {
    let (ops, sizes, most, half) = cell_churn(60);
    let mut m = Mem::new();
    let mut addrs = vec![0u32; sizes.len()];
    let mut at_half = 0;
    for (i, op) in ops.iter().enumerate() {
        if i == half {
            at_half = m.heap_top() - HEAP_BASE;
        }
        match *op {
            Op::Alloc(id, s) => addrs[id] = m.alloc(s),
            Op::Free(id) => m.free(addrs[id]),
        }
    }
    m.check_heap();
    let new = m.heap_top() - HEAP_BASE;
    let mut old = OldHeap::new();
    let mut old_half = 0;
    for (i, op) in ops.iter().enumerate() {
        if i == half {
            old_half = old.brk - HEAP_BASE;
        }
        match *op {
            Op::Alloc(id, s) => addrs[id] = old.take(s),
            Op::Free(id) => old.list(sizes[id]).push(addrs[id]),
        }
    }
    let old_top = old.brk - HEAP_BASE;
    let mb = |b: u32| f64::from(b) / f64::from(1 << 20);
    eprintln!(
        "most live {:.1} MB; heap top {:.1} MB (half way {:.1}); old allocator {:.1} MB (half \
         way {:.1})",
        most as f64 / f64::from(1 << 20),
        mb(new),
        mb(at_half),
        mb(old_top),
        mb(old_half)
    );
    assert!(
        u64::from(new) <= most * 3 / 2 + heap::QUICK_BYTES,
        "the heap reached {new:#x} bytes for {most:#x} live"
    );
    // Both tops hold whatever waits in the quick stacks, so the climb is measured without
    // an allowance for them.
    assert!(
        u64::from(new) <= u64::from(at_half) * 5 / 4,
        "the heap kept climbing: {at_half:#x} half way, {new:#x} at the end"
    );
    // The pattern is one the old allocator could not hold: it climbs without bound.
    assert!(u64::from(old_top) > most * 5, "{old_top:#x}");
    assert!(old_top > old_half * 3 / 2, "{old_half:#x} -> {old_top:#x}");
}

/// What the speed comparison runs on.
trait Allocator {
    fn alloc(&mut self, size: u32) -> u32;
    fn free(&mut self, addr: u32);
    fn top(&self) -> u32;
}

impl Allocator for Mem {
    #[inline]
    fn alloc(&mut self, size: u32) -> u32 {
        Mem::alloc(self, size)
    }
    #[inline]
    fn free(&mut self, addr: u32) {
        Mem::free(self, addr)
    }
    fn top(&self) -> u32 {
        self.heap_top()
    }
}

/// [`Mem::alloc`] and [`Mem::free`] as they were with the old allocator (the same steps
/// around it: rounding, mapping, the watch test, zero-fill, the live map), on a `Mem` used
/// for its pages.
struct OldMem {
    mem: Mem,
    heap: OldHeap,
    live: crate::engine::AddrMap<u32, u32>,
}

impl Allocator for OldMem {
    #[inline]
    fn alloc(&mut self, size: u32) -> u32 {
        let guard = if self.mem.check.is_some() { GUARD } else { 0 };
        let size = size.max(1).div_ceil(8) * 8 + guard;
        let addr = self.heap.take(size);
        self.mem.map(addr, size);
        if self.mem.watched_page(addr, size) {
            self.mem.watch_note(addr, size, None, WatchKind::Alloc);
        }
        self.mem.zero_raw(addr, size);
        self.live.insert(addr, size);
        addr
    }
    #[inline]
    fn free(&mut self, addr: u32) {
        if addr == 0 {
            return;
        }
        let size = self.live.remove(&addr).expect("live block");
        if self.mem.watched_page(addr, size) {
            self.mem.watch_note(addr, size, None, WatchKind::Free);
        }
        assert!(self.mem.check.is_none());
        self.heap.list(size).push(addr);
    }
    fn top(&self) -> u32 {
        self.heap.brk
    }
}

/// `steps` frees of a random one of `slots` live blocks, each followed by an allocation of a
/// size from `size`, after filling the slots; answers ns per free and allocation.
fn churn_ns(h: &mut impl Allocator, slots: usize, steps: u32, size: fn(&mut Rng) -> u32) -> f64 {
    let mut rng = Rng(0x5851_f42d_4c95_7f2d);
    let mut live: Vec<u32> = (0..slots).map(|_| h.alloc(size(&mut rng))).collect();
    let t = std::time::Instant::now();
    for _ in 0..steps {
        let i = rng.below(slots as u32) as usize;
        h.free(live[i]);
        live[i] = h.alloc(size(&mut rng));
    }
    let ns = t.elapsed().as_nanos() as f64 / f64::from(steps);
    for a in live {
        h.free(a);
    }
    ns
}

/// Not a check: ns per free and allocation of the heap against the allocator before the
/// bins, the best of three runs each, on small blocks alone, on blocks of 264 bytes to 4 KB
/// alone (every size, and five sizes) and on a game-like mix (`cargo test --release -p
/// engine-core --lib heap_speed -- --ignored --nocapture`).
#[test]
#[ignore]
fn heap_speed() {
    fn small(rng: &mut Rng) -> u32 {
        8 * (1 + rng.below(32).min(rng.below(32)))
    }
    // Every multiple of 8 from 264 to 4096.
    fn mid(rng: &mut Rng) -> u32 {
        264 + rng.below(480) * 8
    }
    fn five(rng: &mut Rng) -> u32 {
        [264, 512, 1024, 2048, 4096][rng.below(5) as usize]
    }
    // 89% up to 256 bytes, 10% 264 bytes to 4 KB, 1% 1-64 KB (64 sizes of each), 0.005%
    // multi-MB (8454160 is one of the open world's).
    fn game(rng: &mut Rng) -> u32 {
        match rng.below(100_000) {
            0..=88_999 => small(rng),
            89_000..=98_999 => 264 + rng.below(64) * 60,
            99_000..=99_994 => 1024 + rng.below(64) * 1008,
            _ => [1 << 20, (2 << 20) + 16, 4 << 20, 8_454_160][rng.below(4) as usize],
        }
    }
    let mixes: [(&str, fn(&mut Rng) -> u32); 4] = [
        ("small 8-256", small),
        ("mid 264-4096", mid),
        ("five sizes 264-4096", five),
        ("game mix", game),
    ];
    for (name, size) in mixes {
        let (mut old, mut new, mut bins) = (f64::MAX, f64::MAX, f64::MAX);
        let (mut old_top, mut new_top) = (0, 0);
        for _ in 0..3 {
            let mut o = OldMem {
                mem: Mem::new(),
                heap: OldHeap::new(),
                live: Default::default(),
            };
            old = old.min(churn_ns(&mut o, 50_000, 5_000_000, size));
            old_top = o.top() - HEAP_BASE;
            drop(o);
            let mut m = Mem::new();
            new = new.min(churn_ns(&mut m, 50_000, 5_000_000, size));
            new_top = m.top() - HEAP_BASE;
            drop(m);
            let mut m = Mem::new();
            m.heap = heap::Heap::new().without_quick();
            bins = bins.min(churn_ns(&mut m, 50_000, 5_000_000, size));
        }
        eprintln!(
            "heap speed, {name}: old {old:.1} ns, new {new:.1} ns ({:+.0}%), bins alone \
             {bins:.1} ns ({:+.0}%) per free and allocation; top old {:.1} MB, new {:.1} MB",
            (new / old - 1.0) * 100.0,
            (bins / old - 1.0) * 100.0,
            f64::from(old_top) / f64::from(1 << 20),
            f64::from(new_top) / f64::from(1 << 20)
        );
    }
}

/// The text of a caught panic.
fn panic_text<T>(r: std::thread::Result<T>) -> String {
    let why = r.err().expect("a panic");
    why.downcast_ref::<String>()
        .cloned()
        .or_else(|| why.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_default()
}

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

/// The last page of a mapped range (its next page unmapped, so off the pair test) reads and
/// writes every width at every offset that stays inside it, without touching the next page;
/// a value that runs one byte further faults at the next page's first byte, a store after
/// writing the bytes before it.
#[test]
fn the_last_page_of_a_range_reaches_its_last_word() {
    let mut m = Mem::new();
    m.map(0x7000, 0x1000);
    m.set_u64(0x7ff8, 0x0102_0304_0506_0708);
    m.set_u32(0x7ffc, 0xcafe_f00d);
    assert_eq!(m.u32(0x7ffc), 0xcafe_f00d);
    assert_eq!(m.u64(0x7ff8), 0xcafe_f00d_0506_0708);
    assert_eq!(m.u16(0x7ffe), 0xcafe);
    assert_eq!(m.u8(0x7fff), 0xca);
    assert_eq!(m.u32_in_page(0x7ffc), Some(0xcafe_f00d));
    assert_eq!(m.u32_in_page(0x7ffd), None);
    for a in 0x7ff0..0x8000u32 {
        m.set_u8(a, a as u8);
    }
    for a in 0x7ff0..0x8000u32 {
        let left = (0x8000 - a) as usize;
        let b = m.bytes(a, left as u32);
        assert_eq!(m.u8(a), b[0]);
        if left >= 2 {
            assert_eq!(m.u16(a), u16::from_le_bytes(b[..2].try_into().unwrap()));
        }
        if left >= 4 {
            assert_eq!(m.u32(a), u32::from_le_bytes(b[..4].try_into().unwrap()));
        }
        if left >= 8 {
            assert_eq!(m.u64(a), u64::from_le_bytes(b[..8].try_into().unwrap()));
        }
    }
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.u32(0x7ffd)));
    assert_eq!(panic_text(r), "read of unmapped memory at 00008000");
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.u64(0x7ff9)));
    assert_eq!(panic_text(r), "read of unmapped memory at 00008000");
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        m.set_u32(0x7ffe, 0x5566_7788)
    }));
    assert_eq!(panic_text(r), "write to unmapped memory at 00008000");
    assert_eq!(m.u16(0x7ffe), 0x7788);
}

/// The last page of the 4 GB space is an ordinary page: the fast path reads its last word,
/// and a value that runs past its end wraps to address 0, as with the page table before.
#[test]
fn the_last_page_of_the_space_wraps_to_address_zero() {
    let mut m = Mem::new();
    m.map(0xffff_f000, 0x1000);
    m.set_u32(0xffff_fffc, 0x1122_3344);
    assert_eq!(m.u32(0xffff_fffc), 0x1122_3344);
    assert_eq!(m.u32_in_page(0xffff_fffc), Some(0x1122_3344));
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.u32(0xffff_fffe)));
    assert_eq!(panic_text(r), "read of unmapped memory at 00000000");
    m.map(0, 0x1000);
    m.set_u32(0xffff_fffe, 0xaabb_ccdd);
    assert_eq!(m.bytes(0xffff_fffe, 4), [0xdd, 0xcc, 0xbb, 0xaa]);
    assert_eq!(m.u16(0), 0xaabb);
    assert_eq!(m.u32(0xffff_fffe), 0xaabb_ccdd);
    m.unmap(0xffff_f000, 0x1000);
    assert!(!m.is_mapped(0xffff_ffff) && m.is_mapped(0));
}

/// A value across two pages mapped by separate calls reads and writes as its bytes do (the
/// fast path takes it whole, the guest space being one block); `u32_in_page` reads it too.
#[test]
fn a_value_across_pages_mapped_apart() {
    let mut m = Mem::new();
    m.map(0x2_1000, 0x1000);
    m.map(0x2_0000, 0x1000);
    m.set_u64(0x2_0ffd, 0x8877_6655_4433_2211);
    assert_eq!(
        m.bytes(0x2_0ffd, 8),
        [0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88]
    );
    assert_eq!(m.u64(0x2_0ffd), 0x8877_6655_4433_2211);
    assert_eq!(m.u32(0x2_0ffe), 0x5544_3322);
    assert_eq!(m.u32_in_page(0x2_0ffe), Some(0x5544_3322));
    assert_eq!(m.u32_in_page(0x2_1000), Some(0x7766_5544));
    // Unmapping the second page leaves the word across the boundary to the slow path.
    m.unmap(0x2_1000, 0x1000);
    assert_eq!(m.u32_in_page(0x2_0ffe), None);
    assert_eq!(m.u32_in_page(0x2_0ffc), Some(0x3322_1100));
    m.map(0x2_1000, 0x1000);
    assert_eq!(m.u32(0x2_0ffe), 0x3322);
    m.write(0x2_0ffe, b"abc\0");
    assert_eq!(m.cstr(0x2_0ffe), b"abc");
}

/// Bulk accesses fault where they did before: a read or write at the first byte of the
/// first unmapped page (a write after storing the bytes before it), a string that runs
/// into an unmapped page at that page's first byte, a zeroing likewise after zeroing what
/// lies before it.
#[test]
fn bulk_accesses_fault_at_the_first_unmapped_byte() {
    let mut m = Mem::new();
    m.map(0x4000, 0x2000);
    let mut buf = vec![0; 0x3000];
    assert_eq!(m.try_read(0x4800, &mut buf), Err(Fault(0x6000)));
    assert_eq!(m.try_read(0x3fff, &mut buf[..2]), Err(Fault(0x3fff)));
    assert_eq!(m.try_write(0x5ffe, &[1, 2, 3, 4]), Err(Fault(0x6000)));
    assert_eq!(m.bytes(0x5ffe, 2), [1, 2]);
    m.write(0x5ff0, &[b'x'; 0x10]);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.cstr(0x5ff8)));
    assert_eq!(panic_text(r), "read of unmapped memory at 00006000");
    m.set_u8(0x5ff4, 0);
    assert_eq!(m.cstr(0x5ff0), b"xxxx");
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.zero(0x5ff0, 0x20)));
    assert_eq!(panic_text(r), "write to unmapped memory at 00006000");
    assert_eq!(m.bytes(0x5ff0, 0x10), [0; 0x10]);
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
/// mem::tests::bench_commit_and_decommit -- --ignored --nocapture`.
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
/// `cargo test --release -p engine-core --lib mem::tests::bench_random_word_access --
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
