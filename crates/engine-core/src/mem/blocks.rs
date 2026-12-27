use super::*;

/// A view going away (a real thread ending) gives the thread heap blocks waiting in its stacks back to
/// the stock.
impl Drop for Mem {
    fn drop(&mut self) {
        if self.shared.is_some() && self.pools.is_some() {
            for (class, blocks) in self.pool_cache.take_all() {
                self.pool_give_back(class, blocks);
            }
        }
    }
}

impl Mem {
    /// `f` on the shared `Mem`, under its lock; with the block check on, the check first takes
    /// this view's running function, the allocator's path it was given and its thread, so a block
    /// allocated or freed in `f` is named with them.
    fn with_shared<R>(&mut self, s: Shared, f: impl FnOnce(&mut Mem) -> R) -> R {
        if !self.view_check {
            return s.with(f);
        }
        let (running, caller) = self.view_frame;
        let path = std::mem::take(&mut self.view_path);
        let thread = self.view_thread;
        s.with(|m| {
            m.set_check_frame(running, caller);
            if !path.is_empty() {
                m.note_path(&path);
            }
            if let Some(c) = m.check.as_deref_mut() {
                c.thread = thread;
            }
            f(m)
        })
    }

    /// [`Mem::alloc`], keeping the size asked for (`n`, 1 for 0) for [`Mem::asked_size`]. With the
    /// thread heap on, a block of one of the exe's pools comes from it (`mem/pools.rs`).
    pub fn alloc_asked(&mut self, n: u32) -> u32 {
        if let Some(class) = self.pooled(n) {
            return self.pool_alloc(class, n);
        }
        if let Some(s) = self.shared {
            return self.with_shared(s, |m| m.alloc_asked(n));
        }
        let block = self.alloc(n);
        self.asked.insert(block, n.max(1));
        block
    }

    /// [`Mem::free`] of a block of [`Mem::alloc_asked`], forgetting its asked size.
    pub fn free_asked(&mut self, addr: u32) {
        if self.pool_free(addr) {
            return;
        }
        if let Some(s) = self.shared {
            return self.with_shared(s, |m| m.free_asked(addr));
        }
        self.asked.remove(&addr);
        self.free(addr)
    }

    /// The size a block of [`Mem::alloc_asked`] was asked for.
    pub fn asked_size(&self, addr: u32) -> Option<u32> {
        if let Some(asked) = self.pool_asked(addr) {
            return asked;
        }
        match self.shared {
            Some(s) => s.with(|m| m.asked_size(addr)),
            None => self.asked.get(&addr).copied(),
        }
    }

    /// Keeps `size` as the asked size of `addr` ([`Mem::asked_size`]).
    pub fn set_asked(&mut self, addr: u32, size: u32) {
        if let Some(run) = self.pools.as_deref().and_then(|t| t.run_of(addr)) {
            return run.set_asked(addr, size);
        }
        if let Some(s) = self.shared {
            return s.with(|m| m.set_asked(addr, size));
        }
        self.asked.insert(addr, size);
    }

    /// Forgets the asked size of `addr`, answering it. A thread heap block keeps it until it is
    /// freed (the platform's `HeapReAlloc` and `HeapFree` forget, then free).
    pub fn forget_asked(&mut self, addr: u32) -> Option<u32> {
        if let Some(asked) = self.pool_asked(addr) {
            return asked;
        }
        if let Some(s) = self.shared {
            return s.with(|m| m.forget_asked(addr));
        }
        self.asked.remove(&addr)
    }

    /// Turns the thread heap on (`mem/pools.rs`), as `NV_THREAD_HEAP=1` does when the memory is
    /// made: blocks of the exe's pools asked for from now on come from it. Before
    /// [`Mem::start_sharing`].
    pub fn enable_thread_heap(&mut self) {
        assert!(
            self.shared.is_none(),
            "the thread heap is turned on before the memory is shared"
        );
        if self.pools.is_none() {
            self.pools = Some(std::sync::Arc::new(pools::Tables::new()));
        }
    }

    /// Whether the thread heap is on.
    pub fn thread_heap_on(&self) -> bool {
        self.pools.is_some()
    }

    /// The pool a request of `n` bytes is served from by the thread heap: none with it off, outside
    /// the exe's pools, or with a memory diagnostic on (they keep the heap's own path).
    #[inline]
    fn pooled(&self, n: u32) -> Option<usize> {
        if self.pools.is_none()
            || self.store_diag
            || self.check.is_some()
            || self.view_check
            || self.touch.is_some()
        {
            return None;
        }
        heap::pool_index(n)
    }

    /// [`Mem::alloc_asked`] from the thread heap's pool `class`: the top of this thread's stack,
    /// zero-filled.
    fn pool_alloc(&mut self, class: usize, n: u32) -> u32 {
        crate::hitch::heap(false);
        let addr = match self.pool_cache.pop(class) {
            Some(a) => a,
            None => self.pool_restock(class),
        };
        let tables = self.pools.as_deref().expect("the thread heap is on");
        let run = tables
            .run_of(addr)
            .expect("a thread heap block lies in a run");
        run.take(addr, n);
        let stride = run.stride;
        self.zero_raw(addr, stride);
        self.note_written(addr, stride);
        addr
    }

    /// Fills this thread's empty stack of pool `class` from the stock (under the shared memory's
    /// lock with real threads) and takes its top.
    #[cold]
    #[inline(never)]
    fn pool_restock(&mut self, class: usize) -> u32 {
        let mut stack = std::mem::take(self.pool_cache.stack(class));
        match self.shared {
            Some(s) => s.with(|m| m.pool_fill(class, &mut stack)),
            None => self.pool_fill(class, &mut stack),
        }
        let top = stack.pop().expect("a restock gives at least one block");
        *self.pool_cache.stack(class) = stack;
        top
    }

    /// The stock's part of [`Mem::pool_restock`] (the shared memory's, or with threads stepped this
    /// one's): given-back blocks, else fresh slots of the pool's newest run, else a new run, on a
    /// page boundary inside a heap block of its own, live while the run is held. Each 32 MB more
    /// held in runs than at the last line, the census line ([`Mem::thread_heap_census`]).
    fn pool_fill(&mut self, class: usize, out: &mut Vec<u32>) {
        let tables = std::sync::Arc::clone(self.pools.as_ref().expect("the thread heap is on"));
        let mut stocks = self.pool_stocks.take().unwrap_or_default();
        let stride = heap::class_bytes(heap::POOLS[class]);
        let mut made = false;
        stocks.restock(&tables, class, stride, out, || {
            made = true;
            let block = self.alloc(pools::RUN_BLOCK);
            (block, pools::run_start(block))
        });
        if made {
            let census = ThreadHeapCensus::of(&tables, Some(&stocks));
            if census.run_bytes >= stocks.next_line {
                stocks.next_line = census.run_bytes + pools::REPORT_STEP;
                eprintln!("{census}");
            }
        }
        self.pool_stocks = Some(stocks);
    }

    /// Frees `addr` into this thread's stack when it is a thread heap block (answers whether it
    /// was); a stack over its bound gives its oldest blocks back to the stock.
    #[inline]
    fn pool_free(&mut self, addr: u32) -> bool {
        let Some(tables) = self.pools.as_deref() else {
            return false;
        };
        let Some(run) = tables.run_of(addr) else {
            return false;
        };
        crate::hitch::heap(true);
        run.give(addr);
        let class = run.class;
        let stride = run.stride;
        if self.store_diag {
            self.pool_free_noted(addr, stride);
        }
        if let Some(back) = self.pool_cache.push(class, addr) {
            self.pool_give_back(class, back);
        }
        true
    }

    /// A thread heap free seen by a diagnostic turned on after the block was handed out (the
    /// write watch's free, the store track's written bytes): the blocks it hands out meanwhile
    /// keep the heap's own path, but these come back here.
    #[cold]
    #[inline(never)]
    fn pool_free_noted(&self, addr: u32, size: u32) {
        if self.watched_page(addr, size) {
            self.watch_note(addr, size, None, WatchKind::Free);
        }
        self.note_written(addr, size);
    }

    /// Gives `blocks` of pool `class` back to the stock; the runs that gave their memory back
    /// meanwhile have their heap blocks freed (and, each 16 of them, the census line).
    #[cold]
    #[inline(never)]
    fn pool_give_back(&mut self, class: usize, blocks: Vec<u32>) {
        let give = |m: &mut Mem| {
            let tables = std::sync::Arc::clone(m.pools.as_ref().expect("the thread heap is on"));
            let mut stocks = m.pool_stocks.take().unwrap_or_default();
            let freed = stocks.give_back(&tables, class, blocks);
            let report = !freed.is_empty() && stocks.runs_given_back % 16 == 0;
            m.pool_stocks = Some(stocks);
            for block in freed {
                m.free(block);
            }
            if report {
                if let Some(census) = m.thread_heap_census() {
                    eprintln!("{census}");
                }
            }
        };
        match self.shared {
            Some(s) => s.with(give),
            None => give(self),
        }
    }

    /// The thread heap's census (`None` with it off): the runs held and their bytes, the blocks
    /// live in them and their bytes, the runs that gave their memory back.
    pub fn thread_heap_census(&self) -> Option<ThreadHeapCensus> {
        if let Some(s) = self.shared {
            return s.with(|m| m.thread_heap_census());
        }
        let tables = self.pools.as_deref()?;
        Some(ThreadHeapCensus::of(tables, self.pool_stocks.as_deref()))
    }

    /// For an address in a thread heap run, the size its block was asked for (`None` inside: not a
    /// live block); `None` for any other address.
    #[inline]
    fn pool_asked(&self, addr: u32) -> Option<Option<u32>> {
        let run = self.pools.as_deref()?.run_of(addr)?;
        Some(run.asked_of(addr))
    }

    /// The highest address the heap has reached: no block was ever handed out at or above it.
    /// Tools that map their own memory inside the heap range above it (the oracle check's
    /// buffer arena at 0x30000000) check that the heap has not reached them. The heap's next
    /// fresh address can be lower: it comes down again when the blocks at the top are freed
    /// (`mem/heap.rs`), and this stays at the highest it has been.
    pub fn heap_top(&self) -> u32 {
        if let Some(s) = self.shared {
            return s.with(|m| m.heap_top());
        }
        self.heap.peak()
    }

    /// The bytes the heap can still hand out, in both its ranges (`GlobalMemoryStatus`'s
    /// available virtual size).
    pub fn heap_available(&self) -> u64 {
        if let Some(s) = self.shared {
            return s.with(|m| m.heap_available());
        }
        self.heap.available()
    }

    /// Allocates `size` bytes (8-byte aligned, zero-filled) on the heap, as a block of the exe's
    /// memory pool for that size ([`block_bytes`]). A freed block of the same pool is reused
    /// first, newest first: from its quick stack (up to 4 KB), or among the first blocks of its
    /// bin; else part of a bigger free block, else fresh memory. A fitting block deeper in its bin
    /// is used only when the top has no room (`mem/heap.rs` has the policy). As in the exe, a
    /// freed small block never comes back for another pool's request (a 12-byte object's block
    /// not for a 16-byte one), unless the quick stacks, over their bound, moved it on.
    pub fn alloc(&mut self, size: u32) -> u32 {
        #[cfg(any(test, feature = "test-support"))]
        assert!(
            self.work_left.is_none() || size <= 1 << 20,
            "a block over the work limit's size"
        );
        let timer = crate::hitch::heap_timer();
        let addr = self.alloc_untimed(size);
        crate::hitch::heap_timer_end(timer);
        addr
    }

    /// [`Mem::alloc`] without the hitch log's timing.
    fn alloc_untimed(&mut self, size: u32) -> u32 {
        if let Some(s) = self.shared {
            return self.with_shared(s, |m| m.alloc(size));
        }
        crate::hitch::heap(false);
        // A request no range of the heap can hold stops here as a full heap does. The largest
        // ones (the exe asks for 0xFFFFFFFF where a count times a size overflowed) would wrap
        // to a block of no bytes when rounded up, handed out while it is still free.
        if size > HEAP_END - HEAP_HIGH_BASE {
            self.heap_exhausted(size);
        }
        let asked = size;
        let guard = if self.check.is_some() { GUARD } else { 0 };
        let pool = heap::pool_size(size);
        let size = heap::class_bytes(pool) + guard;
        let odd = pool & ODD_POOL;
        let addr = match self.heap.take(size - odd) {
            Some(a) => a,
            None => self.heap_exhausted(size),
        };
        self.map(addr, size);
        if self.watched_page(addr, size) {
            self.watch_note(addr, size, None, WatchKind::Alloc);
        }
        self.zero_raw(addr, size);
        // The zeroed block's pages (the store track), after the zeroing.
        self.note_written(addr, size);
        if let Some(r) = &self.race {
            r.forget(addr, size);
        }
        self.live.insert(addr, size | odd);
        if guard != 0 {
            self.check_guard_block(addr, asked, size);
        }
        if self.touch.is_some() {
            let path = self
                .check
                .as_deref()
                .and_then(|c| c.alloc_paths.get(&addr))
                .cloned()
                .unwrap_or_default();
            self.touch_alloc(addr, asked, &path);
        }
        addr
    }

    /// Frees a block from [`Mem::alloc`]. Freeing 0 does nothing (as the
    /// game's `Deallocate`); freeing anything else that is not a live block
    /// panics.
    pub fn free(&mut self, addr: u32) {
        if addr == 0 {
            return;
        }
        let timer = crate::hitch::heap_timer();
        self.free_untimed(addr);
        crate::hitch::heap_timer_end(timer);
    }

    /// [`Mem::free`] (a block that is not 0) without the hitch log's timing.
    fn free_untimed(&mut self, addr: u32) {
        if self.pool_free(addr) {
            return;
        }
        if self.pools.as_deref().is_some_and(|t| t.is_run_block(addr)) {
            panic!("free of {addr:08x}, which is not a live heap block (a thread heap run's own)");
        }
        if let Some(s) = self.shared {
            return self.with_shared(s, |m| m.free(addr));
        }
        crate::hitch::heap(true);
        let entry = self
            .live
            .remove(&addr)
            .unwrap_or_else(|| panic!("free of {addr:08x}, which is not a live heap block"));
        let size = entry & !ODD_POOL;
        // Tagged objects in the block lose their tags before the freed check fills it.
        if self.touch.is_some() {
            self.touch_forget(addr, size);
        }
        // The watch sees the bytes the block held, before the freed check fills it.
        if self.watched_page(addr, size) {
            self.watch_note(addr, size, None, WatchKind::Free);
        }
        let mut released = None;
        if let Some(c) = self.check.as_deref() {
            let info = c.blocks.get(&addr).copied();
            self.check_free_block(addr);
            released = self.quarantine_block(addr, size, info);
            if released.is_none() {
                if let Some(c) = self.check.as_deref_mut() {
                    c.alloc_paths.remove(&addr);
                    c.alloc_threads.remove(&addr);
                    c.pending_path.clear();
                }
            }
        }
        match released {
            // Blocks leaving the freed-block check's quarantine go straight to the bins, where
            // they merge with their free neighbours.
            Some(blocks) => {
                for (a, s) in blocks {
                    self.heap.release(a, s);
                }
            }
            None => self.heap.give(addr, size - (entry & ODD_POOL)),
        }
        // The block's pages, after the freed check's fill and the bins' links are written.
        self.note_written(addr, size);
    }

    /// Stops with the heap's state: live blocks and bytes, free bytes and blocks with the
    /// largest free block, what waited in the quick stacks when the request came (the request
    /// moved it all to the bins before giving up, so it is counted in the free bytes too), the
    /// bytes in the block check's quarantine, and the sizes holding the most live and the most
    /// free bytes.
    #[cold]
    #[inline(never)]
    fn heap_exhausted(&self, size: u32) -> ! {
        fn most(by_size: HashMap<u32, (u64, u64)>) -> String {
            let mut top: Vec<_> = by_size.into_iter().collect();
            top.sort_by(|a, b| b.1 .1.cmp(&a.1 .1).then(a.0.cmp(&b.0)));
            top.iter()
                .take(8)
                .map(|(s, (n, b))| format!("{n}x{s}={}MB", b >> 20))
                .collect::<Vec<_>>()
                .join(" ")
        }
        let tally = |sizes: &mut dyn Iterator<Item = u32>| {
            let mut by_size: HashMap<u32, (u64, u64)> = HashMap::new();
            for s in sizes {
                let e = by_size.entry(s).or_default();
                e.0 += 1;
                e.1 += u64::from(s);
            }
            by_size
        };
        let live: u64 = self.live.values().map(|&s| u64::from(s & !ODD_POOL)).sum();
        let quarantine = self.check.as_deref().map_or(0, |c| c.quarantine_bytes);
        let h = &self.heap;
        let waited = h.failed_flush();
        panic!(
            "heap exhausted allocating {size} bytes (live {} blocks {}MB, free {}MB in {} blocks, \
             the largest {} bytes, quick stacks {}KB in {} blocks (moved to the bins first), \
             quarantine {}MB, top {:08x}; most live {}; most free {})",
            self.live.len(),
            live >> 20,
            h.free_bytes() >> 20,
            h.free_blocks(),
            h.largest_free(),
            waited.0 >> 10,
            waited.1,
            quarantine >> 20,
            h.top(),
            most(tally(&mut self.live.values().map(|&s| s & !ODD_POOL))),
            most(tally(&mut h.free_sizes()))
        )
    }

    /// Size of a live heap block.
    pub fn block_size(&self, addr: u32) -> Option<u32> {
        if let Some(run) = self.pools.as_deref().and_then(|t| t.run_of(addr)) {
            return run.asked_of(addr).map(|_| run.stride);
        }
        if let Some(s) = self.shared {
            return s.with(|m| m.block_size(addr));
        }
        if let Some(&(asked, _)) = self.check.as_deref().and_then(|c| c.blocks.get(&addr)) {
            return Some(block_bytes(asked));
        }
        self.live.get(&addr).map(|&s| s & !ODD_POOL)
    }

    /// Checks the heap's bookkeeping against the live blocks and those the freed-block check
    /// holds back (see `heap::Heap::check`).
    #[cfg(test)]
    pub(crate) fn check_heap(&self) {
        let held = self
            .check
            .as_deref()
            .and_then(|c| c.quarantine.as_ref())
            .into_iter()
            .flatten()
            .copied();
        self.heap.check(
            self.live
                .iter()
                .map(|(&a, &s)| (a, s & !ODD_POOL))
                .chain(held),
        );
    }

    /// Takes the rest of the heap's lower range as one live block without mapping its pages:
    /// the next allocation that does not fit in a free block goes to the upper range (the
    /// tests of a heap that has used its lower range). Answers the block, if any was left.
    #[cfg(test)]
    pub(crate) fn fill_lower_range(&mut self) -> Option<(u32, u32)> {
        let taken = self.heap.take_lower_rest();
        if let Some((a, s)) = taken {
            self.live.insert(a, s);
        }
        taken
    }

    /// Takes the rest of both heap ranges as live blocks (one per range) without mapping their
    /// pages: the tests of a full heap.
    #[cfg(test)]
    pub(crate) fn fill_heap(&mut self) {
        for (a, s) in self.heap.take_rest() {
            self.live.insert(a, s);
        }
    }
}

#[cfg(test)]
mod tests;
