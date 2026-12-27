use super::*;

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

#[test]
fn shared_freed_blocks_name_both_threads_functions_and_inner_paths() {
    let mut m = Mem::new();
    m.enable_freed_check(false);
    m.start_sharing();
    let mut other = m.view();
    m.set_view_thread(7);
    m.set_check_frame(0x1111, 0x1110);
    m.note_path(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
    let a = m.alloc_asked(12);
    other.set_view_thread(9);
    other.set_check_frame(0x2222, 0x2220);
    other.note_path(&[21, 22]);
    other.free_asked(a);
    assert_eq!(m.asked_size(a), None);
    assert_eq!(
        m.freed_block_info(a).unwrap(),
        format!(
            "the freed block {a:08x}: 0xc bytes, allocated while 00001111 ran (in \
             0000000c < 0000000b < 0000000a < 00000009 < 00000008 < 00000007 < 00000006 < \
             00000005 < 00000004 < 00000003), freed while 00002222 ran (in 00000016 < \
             00000015); allocated on game thread 7, freed on game thread 9"
        )
    );
}

#[test]
fn views_forget_an_asked_size_only_outside_a_run() {
    for pooled in [false, true] {
        let mut m = Mem::new();
        if pooled {
            m.enable_thread_heap();
        } else {
            m.pools = None;
        }
        m.start_sharing();
        let mut other = m.view();
        let a = m.alloc_asked(0);
        assert_eq!(other.asked_size(a), Some(1));
        assert_eq!(other.block_size(a), Some(8));
        other.set_asked(a, 5);
        assert_eq!(m.asked_size(a), Some(5));
        assert_eq!(other.forget_asked(a), Some(5));
        assert_eq!(other.forget_asked(a), if pooled { Some(5) } else { None });
        other.free_asked(a);
        assert_eq!(m.asked_size(a), None);
        assert_eq!(m.block_size(a), None);
    }
}

#[test]
fn tracking_marks_a_run_free_then_bypasses_the_run() {
    let mut m = Mem::new();
    m.enable_thread_heap();
    let a = m.alloc_asked(12);
    assert!(m.pools.as_ref().unwrap().run_of(a).is_some());
    let page = a & !0xfff;
    let t = m.enable_track().unwrap();
    t.set_tracked(page, 4096, true);
    let _ = dirty(&t);
    m.free_asked(a);
    assert_eq!(dirty(&t), [page]);
    let b = m.alloc_asked(12);
    assert!(m.pools.as_ref().unwrap().run_of(b).is_none());
    assert_eq!(m.asked_size(b), Some(12));
    assert_eq!(m.block_size(b), Some(16));
}

#[test]
fn a_large_request_under_the_work_limit_leaves_the_heap_and_load_budget_alone() {
    let mut m = Mem::new();
    m.map(0x10000, 4096);
    m.set_u8(0x10000, 7);
    let top = m.heap_top();
    m.limit_work(1);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.alloc(0x100001)));
    assert_eq!(panic_text(result), "a block over the work limit's size");
    assert_eq!(m.heap_top(), top);
    assert_eq!(m.u8(0x10000), 7);
}
