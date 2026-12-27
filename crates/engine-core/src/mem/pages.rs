use super::*;

/// [`Mem::unmap`] keeps the pages of a call that unmaps at most this many (4 MB) committed,
/// marked [`KEPT`], instead of handing them back to the system: mapped again, they are zeroed
/// in place (a 4 KiB write each) where a page handed back is committed afresh and faults on its
/// first touch. That covers the game's own `VirtualFree`/`VirtualAlloc` churn through
/// `units/platform.rs`: a memory pool's single pages, the C runtime's 32 KB groups and the
/// scrap heaps' halves, which shrink to their floor and grow again by doubling (from 64 KB to
/// at most 8 MB). On Windows, handing back and committing again cost a system call each (the
/// hand-back also interrupts the process's other running threads to drop the page from their
/// address caches) and a fault on the page's first touch. Measured (2026-11-01,
/// `tests::bench_commit_and_decommit`): one page committed, written and decommitted took
/// 4.5 us handed back (8 us with three other threads busy) against 30 ns kept, and 60 to 90 ns
/// with the boxed pages before the flat block; a scrap heap grown from 64 KB to 1 MB and shrunk
/// back took 530 us handed back (920 us busy) against 5 us kept, and 210 us before. A larger
/// unmap (the 8 MB of heap pages under a new reservation) hands its pages back at once.
const KEEP_SPAN: usize = 1024;
/// The most pages (16 MB) kept at once. An unmap that would keep more first hands back kept
/// pages ([`Mem::hand_back_kept`]), the next ones round the space from where the last hand-back
/// stopped: at least as many as it would go over by, and, while it has made fewer than
/// [`KEEP_BATCH_RUNS`] host calls, up to [`KEEP_BATCH`]. Measured 2026-11-02 (standalone release
/// build of this module, three runs each; the round-2 review's patterns):
/// - Handing every kept page back at once (the first version): with 4096 kept pages in 4096
///   runs, one one-page unmap took 1.7 ms and 4096 host calls (3.2-3.5 ms in the test build).
/// - Handing back only what it went over by (the second): a window of 64 pages sliding forward
///   (a page unmapped and one mapped a step) made a host call at every unmap, 2.3-2.6 us a step
///   against 1.7-1.8 us for the first version, and 5.8-6.2 us against 2.0-2.4 us with three
///   other threads busy, which each call interrupts. Its look for the next kept page read the
///   1 MB table, up to all of it when the kept pages lay behind where the last hand-back
///   stopped: 90-130 us for that one unmap.
/// - Now: the window 1.6-1.7 us a step idle and 2.1-2.3 us busy (a host call per 256 unmaps;
///   the unmap that makes it, 1 MB handed back, 0.1-0.2 ms); one whose look goes round the
///   space ([`Mem::kept_groups`]) 2-4 us. With the kept pages scattered, a one-page unmap makes
///   at most [`KEEP_BATCH_RUNS`] host calls. The slowest took 4-6 us on an idle machine (9-14 us
///   with another build running), but 27-79 us with three other threads busy, which each call
///   interrupts (the second version, one call per unmap: 30-44 us busy). The idle figure is the
///   repair's; the others the third review's (600 unmaps past the limit with 4096 kept pages in
///   4096 runs, three rounds, twice).
/// - An unmap of more pages that the next [`KEEP_BATCH_RUNS`] runs of kept pages cannot make
///   room for hands its own pages back instead of keeping them ([`Mem::kept_runs_hold`]), a
///   host call per run of its range. With the kept pages scattered, a 1024-page unmap (half of
///   an 8 MB scrap heap, which the game decommits in one `VirtualFree`) handed back a kept page
///   per page it went over by: 1024 host calls, 0.9-1.2 ms idle and 3.7-3.9 ms with three other
///   threads busy (the fourth review's measurement). Now one call: 0.14-0.27 ms idle and
///   0.21-0.31 ms busy, the old page table's unmap 0.33-0.36 ms (2026-11-02, five rounds each,
///   other builds running).
const KEEP_MAX: usize = 4096;
/// The most kept pages (1 MB) a hand-back at the limit hands back when it needs fewer: a window
/// of pages sliding forward makes one host call per this many one-page unmaps at the limit, not
/// one each ([`KEEP_MAX`]). With 64, the window busy took 2.3-2.5 us a step.
const KEEP_BATCH: usize = 256;
/// The most host calls (runs of kept pages) an unmap at [`KEEP_MAX`] makes handing back kept
/// pages: a hand-back that has what it needs stops after this many short of [`KEEP_BATCH`], and
/// an unmap that this many runs cannot make room for hands its own pages back instead.
const KEEP_BATCH_RUNS: usize = 8;

/// How many [`Mem::mapped_pages`] answers a thread keeps: each engine of a differential test's
/// case.
#[cfg(any(test, feature = "test-support"))]
const MAPPED_PAGES_KEPT: usize = 4;

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    /// The last [`Mem::mapped_pages`] answers on this thread, by [`Mem::mapping`], latest first.
    static MAPPED_PAGES: std::cell::RefCell<Vec<(u64, Vec<u32>)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

impl Mem {
    /// Real threads: how many pages the shared memory keeps committed past [`KEEP_MAX`], waiting
    /// for [`Mem::hand_back_deferred`]. 0 when not shared.
    pub fn deferred_pages(&self) -> usize {
        match self.shared {
            Some(s) => s.with(|m| m.kept.saturating_sub(KEEP_MAX)),
            None => 0,
        }
    }

    /// Real threads: hands back to the system the kept pages over [`KEEP_MAX`] that
    /// [`Mem::unmap`] deferred. Only while every game thread is stopped (the thread host's
    /// barrier): none is then between its page test and its access. Answers how many pages went.
    pub fn hand_back_deferred(&mut self) -> usize {
        match self.shared {
            Some(s) => s.with(|m| {
                let over = m.kept.saturating_sub(KEEP_MAX);
                if over > 0 {
                    m.hand_back_kept(over);
                }
                over
            }),
            None => 0,
        }
    }

    /// Makes `[addr, addr + len)` addressable: pages not mapped yet read zero (each run of them
    /// committed with one host call, or, kept by [`Mem::unmap`], zeroed in place); pages already
    /// mapped keep their bytes.
    pub fn map(&mut self, addr: u32, len: u32) {
        if let Some(s) = self.shared {
            return s.with(|m| m.map(addr, len));
        }
        if len == 0 {
            return;
        }
        // Stage 2's slab handles and buffer tokens name host memory, never guest pages
        // (`typed::moved`): mapped, an untyped access of a moved object would read on unseen.
        let never = crate::typed::moved::SLAB_RANGE.start..crate::typed::moved::TOKEN_RANGE.end;
        assert!(
            u64::from(addr) + u64::from(len) <= u64::from(never.start) || addr >= never.end,
            "map of {addr:08x}+{len:x}: the moved area's slab handles and buffer tokens \
             ({:08x}..{:08x}) are never guest memory",
            never.start,
            never.end
        );
        let first = (addr >> PAGE_BITS) as usize;
        let last = ((addr as u64 + len as u64 - 1) >> PAGE_BITS) as usize;
        let end = (last + 1).min(PAGES);
        let mut p = first;
        while p < end {
            let state = self.page_state(p);
            let run = p;
            while p < end && self.page_state(p) == state {
                p += 1;
            }
            let (at, bytes) = (self.host_page(run), (p - run) << PAGE_BITS);
            match state {
                MAPPED | TOUCH => continue,
                KEPT => {
                    // SAFETY: pages `run..p` lie inside the block and are committed (kept); no
                    // guest access reaches a kept page, and `&mut self` excludes every other.
                    unsafe { std::ptr::write_bytes(at, 0, bytes) };
                    self.kept -= p - run;
                }
                _ => {
                    // SAFETY: pages `run..p` lie inside the block (`p <= PAGES`).
                    unsafe { host::commit(at, bytes) };
                    self.count_host_call();
                }
            }
            self.set_state(run, p, MAPPED);
        }
        // The page table this replaced stopped here too, with the pages below the end mapped.
        assert!(
            last < PAGES,
            "map of {addr:08x}+{len:x}: runs past the end of the 4 GB space"
        );
        self.note_written(addr, len);
    }

    /// Makes the pages of `[addr, addr + len)` unaddressable again, their contents dropped (a
    /// later [`Mem::map`] reads zero). A call that unmaps at most [`KEEP_SPAN`] pages keeps them
    /// committed (marked [`KEPT`]); a larger one hands them back to the system, with any kept
    /// pages in the range, one host call for each run. So does a smaller one at [`KEEP_MAX`]
    /// that the next [`KEEP_BATCH_RUNS`] runs of kept pages cannot make room for
    /// ([`Mem::kept_runs_hold`]). `addr` and `len` must be page multiples (the `VirtualFree`
    /// stand-in in `units/platform.rs` decommits this way).
    pub fn unmap(&mut self, addr: u32, len: u32) {
        assert!(
            addr % PAGE as u32 == 0 && len % PAGE as u32 == 0,
            "unmap of {addr:08x}+{len:x}: not whole pages"
        );
        if let Some(s) = self.shared {
            return s.with(|m| m.unmap(addr, len));
        }
        // Tagged objects in the range lose their tags (the touch census), so its pages are plainly
        // mapped again first.
        if self.touch.is_some() {
            self.touch_forget(addr, len);
        }
        let first = (addr >> PAGE_BITS) as usize;
        let end = first + (len >> PAGE_BITS) as usize;
        let stop = end.min(PAGES);
        let mapped = (first..stop)
            .filter(|&p| self.page_state(p) == MAPPED)
            .count();
        let over = (self.kept + mapped).saturating_sub(KEEP_MAX);
        if self.defer_hand_back {
            // Real threads: kept, however many (`Mem::defer_hand_back`).
            self.keep_mapped(first, stop, mapped);
        } else if mapped > KEEP_SPAN || (mapped > 0 && over > 0 && !self.kept_runs_hold(over)) {
            // Its own pages go back: more than KEEP_SPAN, or more than the next KEEP_BATCH_RUNS
            // runs of kept pages make room for (handing back a kept page per page it went over
            // by cost a 1024-page unmap at the limit, the kept pages scattered, 1024 host calls).
            self.hand_back(first, stop);
        } else if mapped > 0 {
            if over > 0 {
                self.hand_back_kept(over);
            }
            self.keep_mapped(first, stop, mapped);
        }
        assert!(
            end <= PAGES,
            "unmap of {addr:08x}+{len:x}: runs past the end of the 4 GB space"
        );
        self.note_written(addr, len);
    }

    /// Marks the [`MAPPED`] pages of `first..stop` (`mapped` of them) [`KEPT`].
    fn keep_mapped(&mut self, first: usize, stop: usize, mapped: usize) {
        let mut p = first;
        while p < stop {
            if self.page_state(p) != MAPPED {
                p += 1;
                continue;
            }
            let run = p;
            while p < stop && self.page_state(p) == MAPPED {
                p += 1;
            }
            self.set_state(run, p, KEPT);
        }
        self.kept += mapped;
    }

    /// Hands back at least `need` kept pages (all of them when fewer are kept), and, while it
    /// has made fewer than [`KEEP_BATCH_RUNS`] host calls, up to [`KEEP_BATCH`]: the first ones
    /// the table marks [`KEPT`] from [`Mem::keep_hand`] on, round the space, one host call per
    /// run. The next call goes on from where this one stopped, so every kept page comes round in
    /// turn. Contiguous kept pages go back [`KEEP_BATCH`] in one call, so the unmaps after it
    /// keep their pages without a host call; scattered ones cost an unmap at most
    /// [`KEEP_BATCH_RUNS`] calls ([`Mem::unmap`] calls this only when that many runs hold
    /// `need` pages, [`Mem::kept_runs_hold`]).
    fn hand_back_kept(&mut self, need: usize) {
        let most = need.max(KEEP_BATCH).min(self.kept);
        let need = need.min(most);
        let (mut done, mut runs) = (0, 0);
        let mut p = self.keep_hand;
        while done < most && (done < need || runs < KEEP_BATCH_RUNS) {
            // A run that ended at the last page of the space leaves `p` at `PAGES`: the look
            // goes on from page 0.
            p = self.next_kept(p);
            let run = p;
            while p < PAGES && done < most && self.page_state(p) == KEPT {
                p += 1;
                done += 1;
            }
            self.kept -= p - run;
            self.set_state(run, p, UNMAPPED);
            // SAFETY: pages `run..p` lie inside the block, and no reference into the guest
            // space outlives a call of this module (`&mut self` here).
            unsafe { host::decommit(self.host_page(run), (p - run) << PAGE_BITS) };
            self.count_host_call();
            runs += 1;
        }
        self.keep_hand = p % PAGES;
    }

    /// Whether the first [`KEEP_BATCH_RUNS`] runs of kept pages from [`Mem::keep_hand`] on,
    /// round the space (the runs [`Mem::hand_back_kept`] would hand back, a host call each), hold
    /// at least `need` pages. Each run holds one at least, so a `need` of at most
    /// [`KEEP_BATCH_RUNS`] always fits. `need` is below the kept count (an unmap that keeps its
    /// pages adds at most [`KEEP_SPAN`], fewer than [`KEEP_MAX`]), so the look never comes round
    /// to a page it has counted.
    fn kept_runs_hold(&self, need: usize) -> bool {
        debug_assert!(need < self.kept);
        if need <= KEEP_BATCH_RUNS {
            return true;
        }
        let (mut p, mut held) = (self.keep_hand, 0);
        for _ in 0..KEEP_BATCH_RUNS {
            p = self.next_kept(p);
            while p < PAGES && self.page_state(p) == KEPT {
                p += 1;
                held += 1;
                if held >= need {
                    return true;
                }
            }
        }
        false
    }

    /// The first page at or after `from` (round the space; `from` at most [`PAGES`], which is
    /// page 0 again) that the table marks [`KEPT`]; there must be one. Looks at the rest of
    /// `from`'s group of [`KEEP_GROUP`] pages, then at [`Mem::kept_groups`] for the next group
    /// that holds one, and at that group's pages. A hand-back's run that ends at the last page
    /// of the space leaves its next look at [`PAGES`]: read as a group, that was one past the
    /// end of [`Mem::kept_groups`], and the unmap panicked.
    fn next_kept(&self, from: usize) -> usize {
        debug_assert!(from <= PAGES);
        let from = from % PAGES;
        // SAFETY: the table holds a byte for each of the `PAGES` pages and stays committed while
        // the block lives; it changes only through `&mut self` (module documentation), and
        // nothing changes it while the slice lives.
        let table = unsafe { std::slice::from_raw_parts(self.space.flag(0), PAGES) };
        let group = from / KEEP_GROUP;
        let end = (group + 1) * KEEP_GROUP;
        if self.group_marked(group) {
            if let Some(p) = (from..end).find(|&p| table[p] == KEPT) {
                return p;
            }
        }
        // The groups after it, round the space and back to its own word: the bits below the
        // next group in that word last (its own group's pages before `from` among them).
        let next = group + 1;
        for i in 0..=KEEP_GROUP_WORDS {
            let w = (next / 64 + i) % KEEP_GROUP_WORDS;
            let mut bits = self.kept_groups[w];
            if i == 0 {
                bits &= !0u64 << (next % 64);
            }
            if bits != 0 {
                let g = w * 64 + bits.trailing_zeros() as usize;
                return (g * KEEP_GROUP..(g + 1) * KEEP_GROUP)
                    .find(|&p| table[p] == KEPT)
                    .unwrap_or_else(|| panic!("group {g} is marked with no kept page"));
            }
        }
        panic!("no kept page anywhere ({} counted)", self.kept)
    }

    /// Whether [`Mem::kept_groups`] marks group `g` (pages `64g..64g + 64`).
    #[inline]
    fn group_marked(&self, g: usize) -> bool {
        (self.kept_groups[g / 64] >> (g % 64)) & 1 != 0
    }

    /// Hands back to the system each run of the pages `from..to` that the table marks [`KEPT`]
    /// or [`MAPPED`], one host call per run, and marks them [`UNMAPPED`].
    fn hand_back(&mut self, from: usize, to: usize) {
        let held = |s: u8| s == KEPT || s == MAPPED || s == TOUCH;
        let mut p = from;
        while p < to {
            if !held(self.page_state(p)) {
                p += 1;
                continue;
            }
            let run = p;
            while p < to && held(self.page_state(p)) {
                if self.page_state(p) == KEPT {
                    self.kept -= 1;
                }
                p += 1;
            }
            self.set_state(run, p, UNMAPPED);
            // SAFETY: pages `run..p` lie inside the block, and no reference into the guest
            // space outlives a call of this module (`&mut self` here).
            unsafe { host::decommit(self.host_page(run), (p - run) << PAGE_BITS) };
            self.count_host_call();
        }
    }

    /// Counts a host call of [`Mem::map`] or [`Mem::unmap`] for the tests; nothing otherwise.
    #[inline(always)]
    fn count_host_call(&mut self) {
        #[cfg(test)]
        {
            self.host_calls += 1;
        }
    }

    /// How many times [`Mem::map`] and [`Mem::unmap`] have called the host so far.
    #[cfg(test)]
    pub(crate) fn host_calls(&self) -> u32 {
        self.host_calls
    }

    /// How many pages the table marks [`KEPT`] (the tests' view of the count).
    #[cfg(test)]
    pub(crate) fn kept_pages(&self) -> usize {
        self.kept
    }

    /// Checks the table of pages: the count of kept pages is the number the table marks
    /// [`KEPT`] and within [`KEEP_MAX`], [`Mem::kept_groups`] marks exactly the groups that hold
    /// one, and on Windows the system has committed exactly the pages the table marks
    /// [`MAPPED`] or [`KEPT`].
    #[cfg(test)]
    pub(crate) fn check_pages(&self) {
        let kept = (0..PAGES).filter(|&p| self.page_state(p) == KEPT).count();
        assert_eq!(kept, self.kept, "the kept pages counted");
        assert!(self.kept <= KEEP_MAX);
        for g in 0..PAGES / KEEP_GROUP {
            assert_eq!(
                self.group_marked(g),
                self.group_holds_kept(g),
                "group {g} (pages {:08x}..)",
                (g * KEEP_GROUP) << PAGE_BITS
            );
        }
        #[cfg(windows)]
        for (at, len, committed) in host::committed_runs(self.space.base, SPACE) {
            for p in at >> PAGE_BITS..(at + len) >> PAGE_BITS {
                let state = self.page_state(p);
                assert_eq!(
                    committed,
                    state == MAPPED || state == KEPT || state == TOUCH,
                    "page {:08x} (table {state})",
                    p << PAGE_BITS
                );
            }
        }
    }

    /// The addresses of the mapped pages, lowest first (the differential test, `typed::diff`,
    /// compares whole memories). Kept by [`Mem::mapping`] for the next call while the table stays
    /// as it is: the differential test asks at every call the function under test makes. Not on a
    /// view, whose table the shared `Mem` changes.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn mapped_pages(&self) -> Vec<u32> {
        if self.shared.is_some() {
            return self.mapped_pages_in_table();
        }
        MAPPED_PAGES.with(|kept| {
            let mut kept = kept.borrow_mut();
            if let Some((_, pages)) = kept.iter().find(|(m, _)| *m == self.mapping) {
                return pages.clone();
            }
            let pages = self.mapped_pages_in_table();
            kept.truncate(MAPPED_PAGES_KEPT - 1);
            kept.insert(0, (self.mapping, pages.clone()));
            pages
        })
    }

    /// [`Mem::mapped_pages`], read from the table.
    #[cfg(any(test, feature = "test-support"))]
    fn mapped_pages_in_table(&self) -> Vec<u32> {
        // SAFETY: the table holds a byte for each of the `PAGES` pages and stays committed while
        // the block lives; it changes only through `&mut self` (module documentation), and
        // nothing changes it while the slice lives.
        let table = unsafe { std::slice::from_raw_parts(self.space.flag(0).cast_const(), PAGES) };
        let mut out = Vec::new();
        // A compare per stretch: nearly all of the table is zero, and this also runs in test builds.
        for (k, stretch) in table.chunks_exact(TABLE_STRETCH).enumerate() {
            if !self.space.stretch_written(k) || stretch == [UNMAPPED; TABLE_STRETCH] {
                continue;
            }
            // Again a compare per run of pages, then each page of a run that has one.
            const RUN: usize = 64;
            const _: () = assert!(TABLE_STRETCH % RUN == 0, "a run never crosses a stretch");
            for (r, run) in stretch.chunks_exact(RUN).enumerate() {
                if run == [UNMAPPED; RUN] {
                    continue;
                }
                for (i, state) in run.iter().enumerate() {
                    if *state == MAPPED || *state == TOUCH {
                        out.push(((k * TABLE_STRETCH + r * RUN + i) << PAGE_BITS) as u32);
                    }
                }
            }
        }
        out
    }

    /// The bytes of the mapped page at `page` (an address from [`Mem::mapped_pages`]), copied:
    /// a store through `&self` may change the page while a borrowed slice of it would live.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn page_bytes(&self, page: u32) -> Vec<u8> {
        assert!(self.is_mapped(page) && page & (PAGE as u32 - 1) == 0);
        self.bytes(page, PAGE as u32)
    }

    /// Whether the mapped page at `page` holds `bytes`, compared where it lies.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn page_is(&self, page: u32, bytes: &[u8]) -> bool {
        assert!(self.is_mapped(page) && page & (PAGE as u32 - 1) == 0);
        let at = self.host_page((page >> PAGE_BITS) as usize).cast_const();
        // SAFETY: the page is mapped and changes its state only through `&mut self`; nothing stores
        // while the slice lives, which is this comparison.
        unsafe { std::slice::from_raw_parts(at, PAGE) == bytes }
    }

    /// The host address of page `p`'s first byte (`p` at most [`PAGES`]).
    fn host_page(&self, p: usize) -> *mut u8 {
        self.space.base.wrapping_add(p << PAGE_BITS)
    }
}

#[cfg(test)]
mod tests;
