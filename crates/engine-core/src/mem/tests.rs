use super::*;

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

#[test]
fn strings() {
    let mut m = Mem::new();
    let a = m.alloc(16);
    m.set_cstr(a, b"Goodsprings");
    assert_eq!(m.cstr(a), b"Goodsprings");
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
