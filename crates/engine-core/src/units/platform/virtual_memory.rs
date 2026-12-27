//! Guest reservations, page commitment and the limits reported to the game.

use super::Kernel;
use crate::prelude::*;

/// `VirtualAlloc`/`VirtualFree` types and the one protection the game
/// passes.
const MEM_COMMIT: u32 = 0x1000;
const MEM_RESERVE: u32 = 0x2000;
const MEM_DECOMMIT: u32 = 0x4000;
const MEM_RELEASE: u32 = 0x8000;
const PAGE_READWRITE: u32 = 4;
const PAGE_BYTES: u32 = 0x1000;
/// Reservations start on 64 KiB boundaries, as on Windows.
pub const ALLOCATION_GRANULARITY: u32 = 0x1_0000;
/// End of FalloutNV.exe's image (`.reloc` ends at `014089ff`): a reserve
/// at a fixed address inside the image fails, as on Windows.
const IMAGE_END: u32 = 0x0140_9000;

/// A `VirtualAlloc` reservation: its size and which pages are committed.
/// `block` is the [`crate::Mem`] heap block behind a reservation the system
/// made a heap block (address 0), or the unused one [`ReserveGap::Held`] keeps
/// for a reservation in the gap; 0 for one in the gap otherwise, or at an
/// address the caller chose.
#[derive(Debug, Clone)]
pub struct Region {
    size: u32,
    block: u32,
    committed: Vec<bool>,
    /// Placed by the system in [`RESERVE_GAP`] (address 0; its heap block, if
    /// any, only the unused one [`ReserveGap::Held`] keeps).
    in_gap: bool,
}

impl Region {
    /// Its bytes reserved.
    pub fn size(&self) -> u32 {
        self.size
    }

    /// The heap block behind it (0: in [`RESERVE_GAP`] unless held, or at an address the caller chose).
    pub fn block(&self) -> u32 {
        self.block
    }

    /// Whether the system placed it in [`RESERVE_GAP`].
    pub fn in_gap(&self) -> bool {
        self.in_gap
    }

    /// Its bytes committed now.
    pub fn committed_bytes(&self) -> u32 {
        let pages = self.committed.iter().filter(|&&c| c).count();
        u32::try_from(pages).map_or(u32::MAX, |p| p.saturating_mul(PAGE_BYTES))
    }
}

impl Kernel {
    /// Base of the reservation holding all of `[start, end)`.
    fn region_containing(&self, start: u64, end: u64) -> Option<u32> {
        let (&base, region) = self.regions.range(..=start as u32).next_back()?;
        (end <= base as u64 + region.size as u64).then_some(base)
    }

    /// Whether `[start, end)` overlaps a reservation.
    fn overlaps_region(&self, start: u64, end: u64) -> bool {
        self.regions
            .iter()
            .any(|(&b, r)| start < b as u64 + r.size as u64 && (b as u64) < end)
    }
}

fn page_up(v: u64) -> u64 {
    v.div_ceil(PAGE_BYTES as u64) * PAGE_BYTES as u64
}

/// Where a reservation the caller leaves to the system (address 0) goes first: the gap the image
/// leaves below the moved area (`mem.rs`'s layout), which ordinary play never otherwise uses. The
/// game's address-0 reservations are the scrap heaps' 8 MiB buffers (`00aa5ec0`), of which about 99%
/// is never committed (the census's `# reservation` lines, 11-10): as heap blocks they took 128-144 MB
/// of the heap's address space on the route, in the gap they take none. A reservation keeps the range
/// it was given for its life (commits and decommits happen in place), as on Windows, which placed
/// them wherever it chose: no guest code can depend on where. When the gap has no room (about 29
/// such buffers at once) a reservation is a heap block, as before. On by default (`NV_RESERVE_GAP=off`
/// turns it off: [`ReserveGap`]).
pub const RESERVE_GAP: std::ops::Range<u32> = 0x0141_0000..0x1000_0000;
const _: () = assert!(
    RESERVE_GAP.start >= IMAGE_END
        && RESERVE_GAP.start % ALLOCATION_GRANULARITY == 0
        && RESERVE_GAP.end == crate::typed::moved::MOVED_AREA.start
);

/// Where address-0 reservations go (`NV_RESERVE_GAP`, read once; a test sets the kernel's own).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReserveGap {
    /// `NV_RESERVE_GAP=off`: every one is a heap block, as before the gap.
    Off,
    /// The default: in [`RESERVE_GAP`] first, a heap block when it has no room.
    On,
    /// `NV_RESERVE_GAP=held`, for the gate only: placed as `On`, but each still takes, and keeps
    /// unused, the heap block it would take `Off`, so every other heap block lies where it lies
    /// `Off`. Where heap blocks lie changes how many calls the game makes (its tables keyed by
    /// address walk other chains) and the repeatable mode turns that into time, so `On` against
    /// `Off` cannot be byte-identical; `Held` against `Off` shows the gap itself changes nothing.
    Held,
}

fn reserve_gap(kernel: &Kernel) -> ReserveGap {
    kernel.reserve_gap.unwrap_or_else(reserve_gap_setting)
}

/// `NV_RESERVE_GAP` as this process has it, read once.
fn reserve_gap_setting() -> ReserveGap {
    static FROM_ENV: std::sync::OnceLock<ReserveGap> = std::sync::OnceLock::new();
    *FROM_ENV.get_or_init(reserve_gap_from_env)
}

/// `NV_RESERVE_GAP` (`off`, `held`; anything else is on), said once when not on.
fn reserve_gap_from_env() -> ReserveGap {
    match std::env::var("NV_RESERVE_GAP").as_deref().map(str::trim) {
        Ok("off") => {
            println!("NV_RESERVE_GAP=off: address-0 reservations are heap blocks");
            ReserveGap::Off
        }
        Ok("held") => {
            println!(
                "NV_RESERVE_GAP=held: address-0 reservations go in the gap below the heap, each \
                 keeping the heap block it would take off (unused: the heap's layout is off's, for \
                 the gate)"
            );
            ReserveGap::Held
        }
        _ => ReserveGap::On,
    }
}

/// The lowest 64 KiB-aligned base in [`RESERVE_GAP`] where `len` bytes overlap no reservation and
/// no mapped page, if any.
fn gap_fit(e: &Engine, len: u64) -> Option<u32> {
    let step = u64::from(ALLOCATION_GRANULARITY);
    let up = |v: u64| v.div_ceil(step) * step;
    let mut base = u64::from(RESERVE_GAP.start);
    while base + len <= u64::from(RESERVE_GAP.end) {
        let end = base + len;
        let blocking = e.kernel.regions.iter().find(|(&b, r)| {
            let (lo, hi) = (u64::from(b), u64::from(b) + u64::from(r.size));
            lo < end && base < hi
        });
        if let Some((&b, r)) = blocking {
            base = up(u64::from(b) + u64::from(r.size));
            continue;
        }
        let mapped = (base..end)
            .step_by(PAGE_BYTES as usize)
            .filter(|&p| e.mem.is_mapped(p as u32))
            .last();
        if let Some(p) = mapped {
            base = up(p + u64::from(PAGE_BYTES));
            continue;
        }
        return u32::try_from(base).ok();
    }
    None
}

/// Reserves `size` bytes at `address` (0: anywhere: first in [`RESERVE_GAP`], else a heap block).
/// Returns the base.
fn reserve(e: &mut Engine, address: u32, size: u32) -> Option<u32> {
    let mut in_gap = false;
    let mode = reserve_gap(&e.kernel);
    let gap = if address == 0 && size > 0 && mode != ReserveGap::Off {
        gap_fit(e, page_up(size as u64))
    } else {
        None
    };
    let (base, len, block) = if let Some(base) = gap {
        in_gap = true;
        let len = page_up(size as u64) as u32;
        // Held: the heap block `Off` takes here, the same size at the same moment, kept unused
        // (and mapped: nothing reads it) until the reservation's release frees it.
        let block = if mode == ReserveGap::Held {
            e.mem.alloc(len + ALLOCATION_GRANULARITY)
        } else {
            0
        };
        (base, len, block)
    } else if address == 0 {
        // From the Mem heap, aligned within an oversized block.
        let len = page_up(size as u64);
        // A block lies in one of the heap's two ranges, so no reservation is bigger than the
        // larger of them.
        if len + ALLOCATION_GRANULARITY as u64 > crate::mem::HEAP_LARGEST_BLOCK as u64 {
            return None;
        }
        let len = len as u32;
        let block = e.mem.alloc(len + ALLOCATION_GRANULARITY);
        let base = block.next_multiple_of(ALLOCATION_GRANULARITY);
        (base, len, block)
    } else {
        let base = address & !(ALLOCATION_GRANULARITY - 1);
        let end = page_up(address as u64 + size as u64);
        let overlaps = |lo: u32, hi: u32| (base as u64) < hi as u64 && end > lo as u64;
        let moved = crate::typed::moved::MOVED_AREA;
        // Not into the last 64 KB, which no Windows process has as user space and where the moved
        // families' poison points (`typed::moved::POISON_BASE`): mapped, a poisoned pointer would
        // read on instead of stopping.
        if base < ALLOCATION_GRANULARITY
            || end > u64::from(crate::typed::moved::POISON_BASE)
            || overlaps(crate::exe::IMAGE_BASE, IMAGE_END)
            || overlaps(moved.start, moved.end)
            || overlaps(crate::mem::HEAP_BASE, crate::mem::HEAP_END)
            || e.kernel.overlaps_region(base as u64, end)
            || (base as u64..end)
                .step_by(PAGE_BYTES as usize)
                .any(|p| e.mem.is_mapped(p as u32))
        {
            return None;
        }
        (base, (end - base as u64) as u32, 0)
    };
    // Reserved pages are not addressable until committed.
    e.mem.unmap(base, len);
    e.kernel.regions.insert(
        base,
        Region {
            size: len,
            block,
            committed: vec![false; (len / PAGE_BYTES) as usize],
            in_gap,
        },
    );
    Some(base)
}

/// Commits the pages of `[start, start + len)` (whole pages) in the
/// reservation at `base`; newly committed pages read as zero.
fn commit(e: &mut Engine, base: u32, start: u32, len: u32) {
    // A page the reservation has not committed is not mapped (`reserve`
    // unmaps the whole range, `decommit` the pages it takes, and nothing else
    // maps memory inside a reservation), so `Mem::map` gives it zeros.
    set_committed(e, base, start, len, true, |mem, at, len| {
        debug_assert!(
            (at as u64..at as u64 + len as u64)
                .step_by(PAGE_BYTES as usize)
                .all(|p| !mem.is_mapped(p as u32)),
            "VirtualAlloc commit of {at:08x}+{len:x}: a page the reservation \
             has not committed is mapped"
        );
        mem.map(at, len)
    });
}

/// Decommits the pages of `[start, start + len)` (whole pages) in the
/// reservation at `base`: they are no longer addressable.
fn decommit(e: &mut Engine, base: u32, start: u32, len: u32) {
    set_committed(e, base, start, len, false, crate::Mem::unmap);
}

/// Marks the pages of `[start, start + len)` in the reservation at `base`
/// committed or not (`to`), and hands each run of consecutive pages that
/// change to `apply` (`Mem::map` or `Mem::unmap`) in one call, as
/// `VirtualAlloc` and `VirtualFree` take a range in one call (so at most one
/// host call per run rather than one per page).
fn set_committed(
    e: &mut Engine,
    base: u32,
    start: u32,
    len: u32,
    to: bool,
    apply: fn(&mut crate::Mem, u32, u32),
) {
    let first = ((start - base) / PAGE_BYTES) as usize;
    let end = first + (len / PAGE_BYTES) as usize;
    let region = e.kernel.regions.get_mut(&base).expect("reservation");
    let mut i = first;
    while i < end {
        if region.committed[i] == to {
            i += 1;
            continue;
        }
        let run = i;
        while i < end && region.committed[i] != to {
            region.committed[i] = to;
            i += 1;
        }
        apply(
            &mut e.mem,
            base + run as u32 * PAGE_BYTES,
            (i - run) as u32 * PAGE_BYTES,
        );
    }
}

// Platform: replaces KERNEL32.DLL VirtualAlloc (import)
/// `VirtualAlloc(address, size, type, protect)` with the types the game
/// passes (`ScrapHeapManager`, `MemoryPool`, the CRT small-block heap):
/// `MEM_RESERVE` at address 0 takes a 64 KiB-aligned range in the gap
/// below the heap first ([`RESERVE_GAP`]; not with `NV_RESERVE_GAP=off`), else
/// from the [`crate::Mem`] heap (as [`super::memory_manager_allocate`] does); at a chosen
/// address it succeeds only where nothing is (not the image, the moved
/// families' area 0x10000000..0x20000000 (`typed::moved::MOVED_AREA`), the
/// heap's ranges and the platform's addresses between them,
/// 0x20000000..0xF0000000, the last 64 KB 0xFFFF0000.. (the moved families'
/// poison), another reservation or mapped memory) and otherwise returns 0,
/// which the memory pools' address search relies on. `MEM_COMMIT` commits
/// whole pages inside a reservation (0 if the range is not inside one), or
/// reserves and commits at address 0. Reserved pages that are not
/// committed are unmapped, so touching them faults as on Windows.
/// Returns the (rounded) start, 0 on failure.
pub(super) fn virtual_alloc(
    e: &mut Engine,
    address: u32,
    size: u32,
    kind: u32,
    protect: u32,
) -> u32 {
    if kind == 0 || kind & !(MEM_COMMIT | MEM_RESERVE) != 0 || protect != PAGE_READWRITE {
        panic!(
            "VirtualAlloc({address:08x}, {size:#x}, {kind:#x}, {protect:#x}): only \
             MEM_RESERVE and MEM_COMMIT with PAGE_READWRITE are provided (platform, units/platform.rs)"
        );
    }
    if size == 0 {
        return 0;
    }
    if kind & MEM_RESERVE != 0 || address == 0 {
        let Some(base) = reserve(e, address, size) else {
            return 0;
        };
        if kind & MEM_COMMIT != 0 {
            let len = e.kernel.regions[&base].size;
            commit(e, base, base, len);
        }
        return base;
    }
    let start = address & !(PAGE_BYTES - 1);
    let end = page_up(address as u64 + size as u64);
    match e.kernel.region_containing(start as u64, end) {
        Some(base) => {
            commit(e, base, start, (end - start as u64) as u32);
            start
        }
        None => 0,
    }
}

// Platform: replaces KERNEL32.DLL VirtualFree (import)
/// `VirtualFree(address, size, type)`: `MEM_DECOMMIT` decommits the whole
/// pages of the range (size 0 at a reservation's start: all of it), which
/// must lie in one reservation; `MEM_RELEASE` (size 0, the reservation's
/// start) frees the reservation and its heap block. Returns 1, or 0 for a
/// range Windows would reject.
pub(super) fn virtual_free(e: &mut Engine, address: u32, size: u32, kind: u32) -> i32 {
    match kind {
        MEM_RELEASE => {
            if size != 0 || !e.kernel.regions.contains_key(&address) {
                return 0;
            }
            let len = e.kernel.regions[&address].size;
            decommit(e, address, address, len);
            let region = e.kernel.regions.remove(&address).expect("reservation");
            e.mem.free(region.block);
            1
        }
        MEM_DECOMMIT => {
            let (start, end) = if size == 0 {
                match e.kernel.regions.get(&address) {
                    Some(r) => (address, address as u64 + r.size as u64),
                    None => return 0,
                }
            } else {
                (
                    address & !(PAGE_BYTES - 1),
                    page_up(address as u64 + size as u64),
                )
            };
            match e.kernel.region_containing(start as u64, end) {
                Some(base) => {
                    decommit(e, base, start, (end - start as u64) as u32);
                    1
                }
                None => 0,
            }
        }
        _ => panic!(
            "VirtualFree({address:08x}, {size:#x}, {kind:#x}): only MEM_DECOMMIT and \
             MEM_RELEASE are provided (platform, units/platform.rs)"
        ),
    }
}

/// `SYSTEM_INFO.lpMaximumApplicationAddress` of a large-address-aware 32-bit process on 64-bit
/// Windows ([`get_system_info`]). A vanilla preset, once there is one, would answer 0x7ffeffff.
pub const MAXIMUM_APPLICATION_ADDRESS: u32 = 0xfffe_ffff;
const _: () = assert!(crate::mem::HEAP_END <= MAXIMUM_APPLICATION_ADDRESS);

// Platform: replaces KERNEL32.DLL GetSystemInfo (import)
/// Fills the 0x24-byte `SYSTEM_INFO` as 64-bit Windows does for this
/// process, a large-address-aware 32-bit one (the 4 GB patch's FalloutNV.exe;
/// the guest space is the whole 4 GB, `crate::mem`): x86 (architecture 0),
/// 4 KiB pages, application addresses 0x10000-0xfffeffff (Windows' documented
/// user space for such a process: 4 GB less the top 64 KB; was 0x7ffeffff, a
/// plain 32-bit process's, until the heap took the upper half; no caller of
/// the import in the exe reads either address: its six callers, `main`
/// `0086a950`, `00aa1920`, `00cbb960`, `00d2d110`, `00d2d240` read the
/// processor count and `009fb050` the granularity), one mask bit per
/// processor, the machine's number of
/// processors (as Windows reports the real machine; the game's Havok caps it,
/// `hkBaseSystem` at 4, the job thread pool at 5), processor type 586
/// (`PROCESSOR_INTEL_PENTIUM`), 64 KiB allocation granularity, level 6.
pub(super) fn get_system_info(e: &mut Engine, out: Ptr) {
    let processors = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .min(32) as u32;
    let p = out.addr();
    e.mem.set_u32(p, 0); // wProcessorArchitecture, wReserved
    e.mem.set_u32(p + 0x04, PAGE_BYTES);
    e.mem.set_u32(p + 0x08, 0x0001_0000);
    e.mem.set_u32(p + 0x0c, MAXIMUM_APPLICATION_ADDRESS);
    e.mem.set_u32(
        p + 0x10,
        if processors == 32 {
            u32::MAX
        } else {
            (1 << processors) - 1
        },
    );
    e.mem.set_u32(p + 0x14, processors);
    e.mem.set_u32(p + 0x18, 586);
    e.mem.set_u32(p + 0x1c, ALLOCATION_GRANULARITY);
    e.mem.set_u16(p + 0x20, 6);
    e.mem.set_u16(p + 0x22, 0);
}

#[cfg(test)]
mod tests;
