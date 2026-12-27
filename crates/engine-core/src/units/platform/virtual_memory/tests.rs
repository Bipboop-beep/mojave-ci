#[cfg(test)]
mod cases {
    use super::super::*;
    use crate::units::platform::tests::{call, kernel_engine, VIRTUAL_ALLOC, VIRTUAL_FREE};
    use crate::units::platform::*;

    #[test]
    fn system_info_reports_x86_pages_and_processors() {
        let mut e = Engine::new();
        e.mem.map(0x1000, 0x1000);
        get_system_info(&mut e, Ptr::new(0x1000));
        assert_eq!(e.mem.u32(0x1004), 0x1000);
        assert_eq!(e.mem.u32(0x1008), 0x1_0000);
        assert_eq!(e.mem.u32(0x100c), 0xfffe_ffff, "4 GB: large address aware");
        let n = e.mem.u32(0x1014);
        assert!(n >= 1);
        assert_eq!(e.mem.u32(0x1010).count_ones(), n);
        assert_eq!(e.mem.u32(0x1018), 586);
        assert_eq!(e.mem.u32(0x101c), 0x1_0000);
        assert_eq!(get_current_process(&mut e), 0xffff_ffff);
    }

    #[test]
    fn reserve_commit_decommit_release_on_the_heap() {
        let mut e = kernel_engine();
        let base = call(
            &mut e,
            VIRTUAL_ALLOC,
            &[0, 0x80_0000, MEM_RESERVE, PAGE_READWRITE],
        );
        assert_ne!(base, 0);
        assert_eq!(base % ALLOCATION_GRANULARITY, 0);
        assert!(!e.mem.is_mapped(base), "reserved, not committed");
        // Commit rounds out to whole pages and returns the page start.
        let p = call(
            &mut e,
            VIRTUAL_ALLOC,
            &[base + 0x10, 0x1ff0, MEM_COMMIT, PAGE_READWRITE],
        );
        assert_eq!(p, base);
        assert_eq!(e.mem.bytes(base, 0x2000), vec![0; 0x2000]);
        assert!(!e.mem.is_mapped(base + 0x2000));
        e.mem.set_u32(base + 0x1000, 7);
        // Committing again keeps the contents.
        call(
            &mut e,
            VIRTUAL_ALLOC,
            &[base, 0x2000, MEM_COMMIT, PAGE_READWRITE],
        );
        assert_eq!(e.mem.u32(base + 0x1000), 7);
        // Outside the reservation: fails.
        let end = base + 0x80_0000;
        assert_eq!(
            call(
                &mut e,
                VIRTUAL_ALLOC,
                &[end - 0x1000, 0x2000, MEM_COMMIT, PAGE_READWRITE]
            ),
            0
        );
        // Decommit the tail page; recommitting gives zeros again.
        assert_eq!(
            call(&mut e, VIRTUAL_FREE, &[base + 0x1000, 0x1000, MEM_DECOMMIT]),
            1
        );
        assert!(!e.mem.is_mapped(base + 0x1000));
        assert!(e.mem.is_mapped(base));
        call(
            &mut e,
            VIRTUAL_ALLOC,
            &[base + 0x1000, 0x1000, MEM_COMMIT, PAGE_READWRITE],
        );
        assert_eq!(e.mem.u32(base + 0x1000), 0);
        // Release needs size 0 and the reservation's start.
        assert_eq!(call(&mut e, VIRTUAL_FREE, &[base, 0x1000, MEM_RELEASE]), 0);
        assert_eq!(
            call(&mut e, VIRTUAL_FREE, &[base + 0x1000, 0, MEM_RELEASE]),
            0
        );
        let block = e.kernel.regions[&base].block;
        assert_eq!(call(&mut e, VIRTUAL_FREE, &[base, 0, MEM_RELEASE]), 1);
        assert!(!e.mem.is_mapped(base));
        assert_eq!(e.mem.block_size(block), None, "heap block freed");
        assert_eq!(call(&mut e, VIRTUAL_FREE, &[base, 0, MEM_RELEASE]), 0);
    }

    #[test]
    fn commit_at_address_zero_reserves_and_commits() {
        let mut e = kernel_engine();
        let base = call(
            &mut e,
            VIRTUAL_ALLOC,
            &[0, 0x1800, MEM_COMMIT, PAGE_READWRITE],
        );
        assert_eq!(base % ALLOCATION_GRANULARITY, 0);
        assert_eq!(e.mem.bytes(base, 0x2000), vec![0; 0x2000]);
        assert_eq!(call(&mut e, VIRTUAL_FREE, &[base, 0, MEM_DECOMMIT]), 1);
        assert!(!e.mem.is_mapped(base));
        assert_eq!(call(&mut e, VIRTUAL_FREE, &[base, 0, MEM_RELEASE]), 1);
    }

    /// A commit or decommit of many pages maps or unmaps each run of pages that change in one
    /// call, as the game's one `VirtualAlloc` or `VirtualFree` call asks: committing 64 new pages
    /// costs one host call, not 64. Recommitted pages read zero; pages committed all along keep
    /// their bytes.
    #[test]
    fn commit_and_decommit_take_each_run_of_pages_whole() {
        let mut e = kernel_engine();
        const AT: u32 = 0x0400_0000;
        assert_eq!(
            call(
                &mut e,
                VIRTUAL_ALLOC,
                &[AT, 0x10_0000, MEM_RESERVE, PAGE_READWRITE]
            ),
            AT
        );
        let calls = e.mem.host_calls();
        assert_eq!(
            call(
                &mut e,
                VIRTUAL_ALLOC,
                &[AT, 0x4_0000, MEM_COMMIT, PAGE_READWRITE]
            ),
            AT
        );
        assert_eq!(e.mem.host_calls(), calls + 1, "64 new pages, one run");
        for i in 0..0x40u32 {
            e.mem.set_u32(AT + i * 0x1000, i + 1);
        }
        // Pages 2 to 4 and 9: two runs, then both committed again in one call over all 64.
        assert_eq!(
            call(&mut e, VIRTUAL_FREE, &[AT + 0x2000, 0x3000, MEM_DECOMMIT]),
            1
        );
        assert_eq!(
            call(&mut e, VIRTUAL_FREE, &[AT + 0x9000, 0x1000, MEM_DECOMMIT]),
            1
        );
        assert!(e.mem.is_mapped(AT + 0x1fff) && !e.mem.is_mapped(AT + 0x2000));
        assert!(!e.mem.is_mapped(AT + 0x4fff) && e.mem.is_mapped(AT + 0x5000));
        assert!(!e.mem.is_mapped(AT + 0x9000));
        call(
            &mut e,
            VIRTUAL_ALLOC,
            &[AT, 0x4_0000, MEM_COMMIT, PAGE_READWRITE],
        );
        assert_eq!(
            e.mem.host_calls(),
            calls + 1,
            "small spans kept, zeroed in place"
        );
        for i in 0..0x40u32 {
            let want = if (2..5).contains(&i) || i == 9 {
                0
            } else {
                i + 1
            };
            assert_eq!(e.mem.u32(AT + i * 0x1000), want, "page {i}");
        }
        assert!(e.mem.bytes(AT + 0x2000, 0x3000).iter().all(|&b| b == 0));
        // The whole reservation decommitted (size 0), then released.
        assert_eq!(call(&mut e, VIRTUAL_FREE, &[AT, 0, MEM_DECOMMIT]), 1);
        assert!(!(0..0x100u32).any(|i| e.mem.is_mapped(AT + i * 0x1000)));
        assert_eq!(call(&mut e, VIRTUAL_FREE, &[AT, 0, MEM_RELEASE]), 1);
    }

    /// The scrap heaps' contract (`00aa5ec0`, `ExpandBuffer`): an address-0 reservation of 8 MiB
    /// lies in the gap below the heap, 64 KiB aligned, short of the moved area, takes no heap
    /// block, keeps its range while pages are committed after one another and decommitted, and once
    /// released leaves its range for the next.
    #[test]
    fn an_address_zero_reservation_lies_in_the_gap_and_keeps_its_range() {
        let mut e = kernel_engine();
        e.kernel.reserve_gap = Some(ReserveGap::On);
        let top = e.mem.heap_top();
        let base = call(
            &mut e,
            VIRTUAL_ALLOC,
            &[0, 0x80_0000, MEM_RESERVE, PAGE_READWRITE],
        );
        assert!(RESERVE_GAP.contains(&base), "{base:08x}");
        assert_eq!(base % ALLOCATION_GRANULARITY, 0);
        assert!(base + 0x80_0000 <= crate::typed::moved::MOVED_AREA.start);
        assert_eq!(e.mem.heap_top(), top, "no heap block");
        assert!(!e.mem.is_mapped(base));
        for (at, len) in [(base, 0x1_0000), (base + 0x1_0000, 0x1_0000)] {
            assert_eq!(
                call(
                    &mut e,
                    VIRTUAL_ALLOC,
                    &[at, len, MEM_COMMIT, PAGE_READWRITE]
                ),
                at
            );
            e.mem.set_u32(at + len - 4, 7);
        }
        assert!(!e.mem.is_mapped(base + 0x2_0000));
        assert_eq!(e.mem.u32(base + 0xfffc), 7);
        assert_eq!(
            call(
                &mut e,
                VIRTUAL_FREE,
                &[base + 0x1_0000, 0x1_0000, MEM_DECOMMIT]
            ),
            1
        );
        assert!(!e.mem.is_mapped(base + 0x1_0000) && e.mem.is_mapped(base));
        assert_eq!(call(&mut e, VIRTUAL_FREE, &[base, 0, MEM_RELEASE]), 1);
        assert!(!e.mem.is_mapped(base) && e.kernel.regions.is_empty());
        let again = call(
            &mut e,
            VIRTUAL_ALLOC,
            &[0, 0x80_0000, MEM_RESERVE, PAGE_READWRITE],
        );
        assert_eq!(again, base, "first fit");
    }

    /// The gap passes over a reservation and a mapped page in its way; when it has no room left a
    /// reservation is a heap block, as before; with the gap off every one is.
    #[test]
    fn the_gap_fills_first_fit_then_heap_blocks_take_over() {
        let mut e = kernel_engine();
        e.kernel.reserve_gap = Some(ReserveGap::On);
        // A chosen-address reservation at the gap's start and a page mapped after it.
        let chosen = RESERVE_GAP.start;
        let at = call(
            &mut e,
            VIRTUAL_ALLOC,
            &[chosen, 0x1_0000, MEM_RESERVE, PAGE_READWRITE],
        );
        assert_eq!(at, chosen);
        e.mem.map(chosen + 0x2_0000, 0x1000);
        let first = call(
            &mut e,
            VIRTUAL_ALLOC,
            &[0, 0x80_0000, MEM_RESERVE, PAGE_READWRITE],
        );
        assert_eq!(
            first,
            chosen + 0x3_0000,
            "past the reservation and the page"
        );
        let mut bases = vec![first];
        loop {
            let b = call(
                &mut e,
                VIRTUAL_ALLOC,
                &[0, 0x80_0000, MEM_RESERVE, PAGE_READWRITE],
            );
            assert_ne!(b, 0);
            if !RESERVE_GAP.contains(&b) {
                assert!(b >= crate::mem::HEAP_BASE, "a heap block: {b:08x}");
                assert!(!e.kernel.regions[&b].in_gap());
                break;
            }
            assert!(b + 0x80_0000 <= RESERVE_GAP.end);
            bases.push(b);
        }
        assert_eq!(
            bases.len(),
            29,
            "the gap's room past the reservation and the page"
        );
        e.kernel.reserve_gap = Some(ReserveGap::Off);
        let b = call(
            &mut e,
            VIRTUAL_ALLOC,
            &[0, 0x1_0000, MEM_RESERVE, PAGE_READWRITE],
        );
        assert!(b >= crate::mem::HEAP_BASE, "{b:08x}");
    }

    /// Held (the gate's setting): the reservation lies in the gap, as on, while the heap moves as
    /// off moves it (the same block, kept unused), so the next heap block lies where it lies off;
    /// the release frees the kept block.
    #[test]
    fn a_held_reservation_lies_in_the_gap_and_the_heap_moves_as_off() {
        let reserve_then_alloc = |mode| {
            let mut e = kernel_engine();
            e.kernel.reserve_gap = Some(mode);
            let base = call(
                &mut e,
                VIRTUAL_ALLOC,
                &[0, 0x80_0000, MEM_RESERVE, PAGE_READWRITE],
            );
            let next = e.mem.alloc(0x40);
            (base, next, e)
        };
        let (off, off_next, _) = reserve_then_alloc(ReserveGap::Off);
        let (on, on_next, _) = reserve_then_alloc(ReserveGap::On);
        let (held, held_next, mut e) = reserve_then_alloc(ReserveGap::Held);
        assert!(off >= crate::mem::HEAP_BASE, "{off:08x}");
        assert_eq!((on, held), (RESERVE_GAP.start, RESERVE_GAP.start));
        assert_ne!(on_next, off_next, "on, the heap does not move");
        assert_eq!(held_next, off_next, "held: the next block lies as off");
        let block = e.kernel.regions[&held].block();
        assert!(e.kernel.regions[&held].in_gap());
        assert!(e.mem.block_size(block).is_some(), "the kept block is live");
        assert_eq!(call(&mut e, VIRTUAL_FREE, &[held, 0, MEM_RELEASE]), 1);
        assert!(e.kernel.regions.is_empty());
        assert_eq!(e.mem.block_size(block), None, "freed with the reservation");
    }

    /// A reservation that ends where user space ends (0xFFFF0000: the last 64 KB stay unmapped,
    /// the moved families' poison points there) commits and decommits its pages like any other;
    /// one that reaches into the last 64 KB is refused. (The page loop before the flat guest memory
    /// ran from the range's start to its end as 32-bit addresses; a reservation to the end of the
    /// space wrapped to 0 there, so it committed and decommitted nothing.)
    #[test]
    fn a_reservation_at_the_top_of_the_space_commits() {
        let mut e = kernel_engine();
        const AT: u32 = 0xfff0_0000;
        const TOP: u32 = crate::typed::moved::POISON_BASE;
        for len in [0x10_0000, TOP - AT + 0x1000] {
            let at = call(
                &mut e,
                VIRTUAL_ALLOC,
                &[AT, len, MEM_RESERVE, PAGE_READWRITE],
            );
            assert_eq!(at, 0, "{len:#x}: into the last 64 KB");
        }
        assert_eq!(
            call(
                &mut e,
                VIRTUAL_ALLOC,
                &[AT, TOP - AT, MEM_RESERVE, PAGE_READWRITE]
            ),
            AT
        );
        assert_eq!(
            call(
                &mut e,
                VIRTUAL_ALLOC,
                &[AT, TOP - AT, MEM_COMMIT, PAGE_READWRITE]
            ),
            AT
        );
        assert!(e.mem.is_mapped(AT) && e.mem.is_mapped(TOP - 1));
        assert!(!e.mem.is_mapped(TOP));
        e.mem.set_u32(TOP - 4, 5);
        assert_eq!(call(&mut e, VIRTUAL_FREE, &[AT, 0, MEM_DECOMMIT]), 1);
        assert!(!e.mem.is_mapped(AT) && !e.mem.is_mapped(TOP - 1));
        assert_eq!(call(&mut e, VIRTUAL_FREE, &[AT, 0, MEM_RELEASE]), 1);
    }

    /// `commit` relies on a page the reservation has not committed being unmapped (`Mem::map`
    /// then gives it zeros, where it keeps the bytes of a mapped page). A page mapped inside a
    /// reservation by anything but `VirtualAlloc` breaks that, and debug builds stop there.
    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "a page the reservation has not committed is mapped")]
    fn a_commit_over_a_page_mapped_behind_virtual_alloc_stops() {
        let mut e = kernel_engine();
        const AT: u32 = 0x0400_0000;
        call(
            &mut e,
            VIRTUAL_ALLOC,
            &[AT, 0x1_0000, MEM_RESERVE, PAGE_READWRITE],
        );
        e.mem.map(AT + 0x1000, 0x1000);
        call(
            &mut e,
            VIRTUAL_ALLOC,
            &[AT, 0x1_0000, MEM_COMMIT, PAGE_READWRITE],
        );
    }

    /// Where the heap and the flat guest memory meet. A reservation from the heap (a heap
    /// block of its size and 64 KB more) is committed, partly decommitted and committed again
    /// through `VirtualAlloc` and `VirtualFree`, then released; the heap splits the freed block
    /// and hands its pieces out, then all of it at once. Every byte handed out reads zero,
    /// whether its page stayed mapped, was kept by an unmap or was handed back to the system;
    /// the kept pages are counted exactly (and on Windows are, with the mapped ones, exactly the
    /// pages the system has committed); decommitted and released pages fault until the heap
    /// hands them out again. Both a reservation whose release keeps its pages (1 MB) and one
    /// whose release hands most of them back (8 MB).
    #[test]
    fn a_released_reservation_is_split_and_reused_by_the_heap() {
        for (size, kept_by_release) in [(0x10_0000u32, 256), (0x80_0000, 10)] {
            let mut e = kernel_engine();
            // Live blocks on both sides, so the freed block merges with nothing.
            let before = e.mem.alloc(0x40);
            let base = call(
                &mut e,
                VIRTUAL_ALLOC,
                &[0, size, MEM_RESERVE, PAGE_READWRITE],
            );
            assert_ne!(base, 0);
            let block = e.kernel.regions[&base].block;
            let len = size + ALLOCATION_GRANULARITY;
            assert_eq!(block, before + 0x40, "the block comes fresh from the top");
            assert_eq!(e.mem.block_size(block), Some(len));
            e.mem.alloc(0x40);
            assert!(!e.mem.is_mapped(base), "reserved, not committed");
            e.mem.check_pages();
            // All of it committed and filled; pages 2 to 4 and 9 decommitted, 3 committed again.
            assert_eq!(
                call(
                    &mut e,
                    VIRTUAL_ALLOC,
                    &[base, size, MEM_COMMIT, PAGE_READWRITE]
                ),
                base
            );
            e.mem.write(base, &vec![0xa5; size as usize]);
            let kept = e.mem.kept_pages();
            assert_eq!(
                call(&mut e, VIRTUAL_FREE, &[base + 0x2000, 0x3000, MEM_DECOMMIT]),
                1
            );
            assert_eq!(
                call(&mut e, VIRTUAL_FREE, &[base + 0x9000, 0x1000, MEM_DECOMMIT]),
                1
            );
            assert_eq!(
                e.mem.kept_pages(),
                kept + 4,
                "small decommits keep their pages"
            );
            let mut two = [0; 8];
            assert_eq!(
                e.mem.try_read(base + 0x1ffc, &mut two),
                Err(crate::mem::Fault(base + 0x2000))
            );
            assert_eq!(
                call(
                    &mut e,
                    VIRTUAL_ALLOC,
                    &[base + 0x3000, 0x1000, MEM_COMMIT, PAGE_READWRITE]
                ),
                base + 0x3000
            );
            assert_eq!(e.mem.kept_pages(), kept + 3);
            assert!(e.mem.bytes(base + 0x3000, 0x1000).iter().all(|&b| b == 0));
            assert_eq!(e.mem.u32(base + 0x1ffc), 0xa5a5_a5a5);
            assert_eq!(e.mem.u32(base + 0x5000), 0xa5a5_a5a5);
            e.mem.check_pages();
            // Released: every committed page decommitted (kept in runs of at most 1024 pages,
            // handed back in longer ones) and the heap block freed.
            assert_eq!(call(&mut e, VIRTUAL_FREE, &[base, 0, MEM_RELEASE]), 1);
            assert_eq!(e.mem.kept_pages(), kept + kept_by_release);
            assert_eq!(e.mem.block_size(block), None);
            assert!(!e.mem.is_mapped(base) && !e.mem.is_mapped(base + size - 1));
            assert!(e.mem.try_read(base + 0x5000, &mut two).is_err());
            e.mem.check_pages();
            e.mem.check_heap();
            // The heap splits the block from its start, three pieces making up all of it.
            let sizes = [0x3_0008, len / 2 - 0x3_0008, len - len / 2];
            let pieces: Vec<u32> = sizes.iter().map(|&s| e.mem.alloc(s)).collect();
            assert_eq!(pieces, [block, block + sizes[0], block + len / 2]);
            for (&at, &s) in pieces.iter().zip(&sizes) {
                assert!(
                    e.mem.bytes(at, s).iter().all(|&b| b == 0),
                    "{at:08x}+{s:x} reads zero"
                );
                e.mem.write(at, &vec![0x5a; s as usize]);
            }
            e.mem.check_pages();
            e.mem.check_heap();
            // Freed, the pieces merge back into the block, which serves one request whole.
            for &at in &pieces {
                e.mem.free(at);
            }
            let again = e.mem.alloc(len - ALLOCATION_GRANULARITY);
            assert_eq!(again, block);
            assert!(e.mem.bytes(again, size).iter().all(|&b| b == 0));
            e.mem.check_pages();
            e.mem.check_heap();
        }
    }

    #[test]
    fn reserve_at_a_fixed_address_only_where_nothing_is() {
        let mut e = kernel_engine();
        let reserve = |e: &mut Engine, at: u32| {
            call(
                e,
                VIRTUAL_ALLOC,
                &[at, 0x2_0000, MEM_RESERVE, PAGE_READWRITE],
            )
        };
        // The image, the heap region: fail (the memory pools then try the
        // next 16 MiB step).
        assert_eq!(reserve(&mut e, 0x0100_0000), 0);
        assert_eq!(reserve(&mut e, 0x2000_0000), 0);
        // The entire platform area remains reserved, including the space after helper stacks.
        assert_eq!(reserve(&mut e, 0x7e00_0000), 0);
        assert_eq!(reserve(&mut e, crate::mem::HELPER_AREA.end), 0);
        assert_eq!(reserve(&mut e, 0x7f00_0000), 0);
        assert_eq!(reserve(&mut e, 0x8000_0000), 0);
        assert_eq!(reserve(&mut e, 0xeff0_0000), 0);
        // The moved area below the heap (stage 2's slab handles and stubs).
        assert_eq!(reserve(&mut e, crate::typed::moved::MOVED_AREA.start), 0);
        assert_eq!(
            reserve(&mut e, crate::typed::moved::STUB_RANGE.end - 0x1_0000),
            0
        );
        assert_eq!(
            reserve(&mut e, crate::typed::moved::MOVED_AREA.start - 0x1_0000),
            0
        );
        // Above the heap: free.
        assert_eq!(reserve(&mut e, 0xf000_0000), 0xf000_0000);
        assert_eq!(reserve(&mut e, 0x0200_0000), 0x0200_0000);
        assert_eq!(reserve(&mut e, 0x0201_0000), 0, "overlaps a reservation");
        e.mem.map(0x0300_0000, 4);
        assert_eq!(reserve(&mut e, 0x0300_0000), 0, "mapped memory");
        let page = call(
            &mut e,
            VIRTUAL_ALLOC,
            &[0x0201_0000, 0x1000, MEM_COMMIT, PAGE_READWRITE],
        );
        assert_eq!(page, 0x0201_0000);
        assert!(e.mem.is_mapped(0x0201_0000));
        assert_eq!(
            call(&mut e, VIRTUAL_FREE, &[0x0200_0000, 0, MEM_RELEASE]),
            1
        );
        assert!(!e.mem.is_mapped(0x0201_0000));
        assert_eq!(reserve(&mut e, 0x0200_0000), 0x0200_0000, "free again");
    }

    #[test]
    #[should_panic(expected = "only MEM_RESERVE and MEM_COMMIT with PAGE_READWRITE")]
    fn other_allocation_types_stop() {
        let mut e = kernel_engine();
        call(
            &mut e,
            VIRTUAL_ALLOC,
            &[0, 0x1000, MEM_COMMIT | 0x10_0000, PAGE_READWRITE],
        );
    }
}
