//! What a DLL hears about the address space (`VirtualQuery`), the memory it gets without naming an
//! address, and what is known of memory it wants at an address of its own choice (`VirtualAlloc`)
//! or gives back (`VirtualFree`; `win.rs` asks the engine for the rest).
//!
//! Libraries that put jumps into the game's code look for free memory near it: they ask for the
//! allocation at an address and step over it to the next (Microsoft's Detours goes down by the
//! allocation's base, or up by the region's end). An answer that names the same place again keeps
//! them there for ever.

use super::win::error;
use super::x86::{self, note, Call, BIG, OWN, PAGES, TEXT};
use engine_core::prelude::*;
use engine_core::real_threads::kernel_guard;
use engine_core::typed::moved::MOVED_AREA;
use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::{Mutex, MutexGuard, PoisonError};

const PAGE: u32 = 0x1000;
/// Allocations start at a multiple of this.
const STEP: u32 = 0x1_0000;
/// `MEM_COMMIT` and `MEM_RESERVE`.
pub const COMMIT: u32 = 0x1000;
pub const RESERVE: u32 = 0x2000;
const MEM_DECOMMIT: u32 = 0x4000;
const MEM_RELEASE: u32 = 0x8000;
const MEM_FREE: u32 = 0x1_0000;
const MEM_PRIVATE: u32 = 0x2_0000;
const PAGE_NOACCESS: u32 = 1;
const PAGE_EXECUTE_READWRITE: u32 = 0x40;
const ERROR_INVALID_PARAMETER: u32 = 87;
const ERROR_INVALID_ADDRESS: u32 = 487;

/// The end of what a process may use (`MAXIMUM_APPLICATION_ADDRESS` and one).
const END: u32 = 0xffff_0000;
/// The game's image. What the bridge took behind it starts before the original's last pages.
const IMAGE: Range<u32> = TEXT.start..OWN[0].start;
/// The engine's: the moved objects' addresses, then its heap and its devices. Nobody else gets
/// memory there. It is told in pieces, so that no answer looks at more than one.
const ENGINE: Range<u32> = MOVED_AREA.start..engine_core::mem::HEAP_END;
const PIECE: u32 = 0x100_0000;

/// The allocations in [`PAGES`] and [`BIG`], the room that the bridge took for the DLLs. What lies
/// in none of them is free.
struct Given {
    /// End by start.
    all: BTreeMap<u32, u32>,
    /// Up to where [`PAGES`] and [`BIG`] were ever handed out: behind it nothing was written.
    used: [u32; 2],
}
static GIVEN: Mutex<Given> = Mutex::new(Given {
    all: BTreeMap::new(),
    used: [PAGES.start, BIG.start],
});
/// The lock. Nothing else is locked and no code of a DLL runs while it is held.
fn given() -> MutexGuard<'static, Given> {
    GIVEN.lock().unwrap_or_else(PoisonError::into_inner)
}
impl Given {
    /// The first place of `area` with `n` free bytes.
    fn fit(&self, area: &Range<u32>, n: u32) -> Option<u32> {
        let mut at = area.start;
        for (&start, &end) in self.all.range(area.clone()) {
            if start - at >= n {
                return Some(at);
            }
            at = end.next_multiple_of(STEP);
        }
        (area.end - at >= n).then_some(at)
    }
    /// Hands out free pages, which read as zero.
    fn give(&mut self, r: Range<u32>) {
        let used = &mut self.used[usize::from(BIG.contains(&r.start))];
        zero(r.start..r.end.min(*used));
        *used = r.end.max(*used);
        self.all.insert(r.start, r.end);
    }
    /// The allocation that `at` lies in.
    fn around(&self, at: u32) -> Option<Range<u32>> {
        let (&start, &end) = self.all.range(..=at).next_back()?;
        (at < end).then_some(start..end)
    }
}
/// Zeroes pages of [`PAGES`] or [`BIG`].
fn zero(r: Range<u32>) {
    if !r.is_empty() {
        // SAFETY: both ranges are mapped from the start on, and the caller has the list's lock and
        // knows these pages to be in no allocation, or in one whose owner drops them.
        unsafe {
            super::jit::base()
                .add(r.start as usize)
                .write_bytes(0, r.len())
        }
    }
}

/// New zeroed pages, 0 when there is no room for them (as Windows answers).
pub fn pages(n: u32) -> u32 {
    let whole = n.checked_next_multiple_of(PAGE).filter(|&n| n != 0);
    let Some(size) = whole else {
        return 0;
    };
    let areas = if size < 0x10_0000 {
        [PAGES, BIG]
    } else {
        [BIG, PAGES]
    };
    let mut given = given();
    if let Some(at) = areas.iter().find_map(|area| given.fit(area, size)) {
        given.give(at..at + size);
        return at;
    }
    drop(given);
    note(format!("no room for {n:#x} bytes"));
    0
}

#[derive(Clone, Copy, PartialEq)]
enum Held {
    Free,
    /// Every page is there.
    Whole,
    /// Some pages may only be reserved.
    Parts,
}

/// The allocation that `at` lies in, or the free room between two.
fn allocation(e: &Engine, at: u32) -> (Range<u32>, Held) {
    let mut room = 0..END;
    // Whether `r` holds `at`; if not, the room ends there.
    let mut holds = |r: &Range<u32>| {
        if r.end <= at {
            room.start = room.start.max(r.end);
        } else if r.start > at {
            room.end = room.end.min(r.start);
        }
        r.contains(&at)
    };
    // First what lies inside the larger ranges below.
    for m in x86::modules() {
        let r = m.base..m.end;
        if holds(&r) {
            return (r, Held::Whole);
        }
    }
    {
        let _guard = kernel_guard(e);
        for (&base, region) in &e.kernel.regions {
            let r = base..base + region.size();
            if holds(&r) {
                return (r, Held::Parts);
            }
        }
    }
    for (&start, &end) in &given().all {
        let r = start..end;
        if holds(&r) {
            return (r, Held::Whole);
        }
    }
    let mut found = None;
    for r in OWN.iter().filter(|&r| *r != PAGES && *r != BIG) {
        if holds(r) {
            // Each thread has a stack and a block of its own.
            let step = match r.start {
                x86::STACKS => x86::STACK,
                x86::TEBS => x86::TEB,
                _ => r.end - r.start,
            };
            let start = at - (at - r.start) % step;
            found = Some((start..start + step, Held::Whole));
        }
    }
    if holds(&IMAGE) {
        found = Some((IMAGE, Held::Parts));
    }
    if holds(&ENGINE) {
        let piece = at & !(PIECE - 1);
        found = Some((piece..piece + PIECE, Held::Parts));
    }
    match found {
        Some((r, held)) => (r.start.max(room.start)..r.end.min(room.end), held),
        None => (room, Held::Free),
    }
}

/// The game's code is there without being the engine's memory.
fn is_there(e: &Engine, page: u32) -> bool {
    TEXT.contains(&page) || e.mem.is_mapped(page)
}

/// `VirtualQuery(address, buffer, length)`: the real allocation and how far its pages are alike.
/// Every page that is there may be read, written and run ([`super::win`]'s `VirtualProtect`).
pub fn query(e: &mut Engine, c: &Call) -> u32 {
    let (at, to) = (c.arg(e, 0), c.arg(e, 1));
    if at >= END {
        error(e, ERROR_INVALID_PARAMETER);
        return 0;
    }
    let page = at & !(PAGE - 1);
    let (all, held) = allocation(e, at);
    let there = held == Held::Whole || held == Held::Parts && is_there(e, page);
    let end = match held {
        Held::Parts => (page..all.end)
            .step_by(PAGE as usize)
            .find(|&p| is_there(e, p) != there)
            .unwrap_or(all.end),
        _ => all.end,
    };
    let (base, state, protect) = match held {
        Held::Free => (0, MEM_FREE, PAGE_NOACCESS),
        _ if there => (all.start, COMMIT, PAGE_EXECUTE_READWRITE),
        _ => (all.start, RESERVE, 0),
    };
    let words = [
        page,
        base,
        PAGE_EXECUTE_READWRITE,
        end - page,
        state,
        protect,
        MEM_PRIVATE,
    ];
    for (i, word) in words.into_iter().enumerate() {
        e.mem.set_u32(to + 4 * i as u32, word);
    }
    4 * words.len() as u32
}

/// What `VirtualAlloc(address, size, type)` answers without the engine, if that is known: nothing
/// for a size of 0 or past the end, all of [`PAGES`] and [`BIG`], and the first page for pages that
/// are there already. They may be committed again: what a call without an address gave always is.
pub fn without_the_engine(e: &Engine, at: u32, size: u32, kind: u32) -> Option<u32> {
    let page = at & !(PAGE - 1);
    let end = at.checked_add(size).filter(|_| size != 0);
    let Some(end) = end.and_then(|end| end.checked_next_multiple_of(PAGE)) else {
        return Some(0);
    };
    let start = if kind & RESERVE != 0 {
        at & !(STEP - 1)
    } else {
        page
    };
    if let Some(area) = [PAGES, BIG].iter().find(|a| start < a.end && a.start < end) {
        let mut given = given();
        if kind & RESERVE == 0 {
            let inside = given.around(start).is_some_and(|r| end <= r.end);
            return Some(if inside { start } else { 0 });
        }
        let free = !given.all.iter().any(|(&s, &e)| start < e && s < end);
        if !free || start < area.start || area.end < end {
            return Some(0);
        }
        given.give(start..end);
        return Some(start);
    }
    if kind & RESERVE != 0 {
        return None;
    }
    if (page..end).step_by(PAGE as usize).all(|p| is_there(e, p)) {
        return Some(page);
    }
    (kind & COMMIT == 0).then_some(0)
}

/// `VirtualFree(address, size, type)`: whether it is done, else the engine is to do it, or the
/// error. Decommitted pages can still be read, as zeros, and `VirtualQuery` calls them committed.
pub fn free(e: &mut Engine, at: u32, size: u32, kind: u32) -> Result<bool, u32> {
    if !(kind == MEM_RELEASE && size == 0 || kind == MEM_DECOMMIT) {
        return Err(ERROR_INVALID_PARAMETER);
    }
    let own = given().around(at);
    let all = own.clone().or_else(|| {
        let _guard = kernel_guard(e);
        let (&start, region) = e.kernel.regions.range(..=at).next_back()?;
        (at - start < region.size()).then(|| start..start + region.size())
    });
    let all = all.ok_or(ERROR_INVALID_ADDRESS)?;
    let part = if size == 0 {
        // All of it, by its first address only.
        (at == all.start).then(|| all.clone())
    } else {
        let end = at.checked_add(size);
        let end = end.and_then(|end| end.checked_next_multiple_of(PAGE));
        end.filter(|&end| end <= all.end)
            .map(|end| at & !(PAGE - 1)..end)
    };
    let part = part.ok_or(ERROR_INVALID_ADDRESS)?;
    // Whoever gets these pages next may put other code there.
    x86::drop_code(e, part.clone());
    if own.is_none() {
        return Ok(false);
    }
    let mut given = given();
    if given.around(at) != own {
        return Err(ERROR_INVALID_ADDRESS); // another thread was first
    }
    if kind == MEM_RELEASE {
        given.all.remove(&at);
    } else {
        zero(part);
    }
    Ok(true)
}
