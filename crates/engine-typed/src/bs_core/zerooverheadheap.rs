//! `BSCore/zerooverheadheap` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! `ZeroOverheadHeap`: a bump allocator over one block (`pHeap`, `iSize`)
//! whose allocations each carry a one-word size header and are never
//! freed. The layout is the one `run_00aa7030.rs` declares with the
//! class's constructor.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
crate::image! {
    /// `ZeroOverheadHeap` (Xbox PDB), as far as the PC constructor writes it.
    pub struct ZeroOverheadHeap / ZeroOverheadHeapImage: 0x28 {
0x00 vtable: u32,
0x04 iSize: u32,
0x08 pName: u32,
0x0C pHeap: u32,
0x10 pCurrentFree: u32,
0x14 iAllocations: u32,
0x18 reserved_18: [u8; 8],
0x20 lockOwner: u32,
0x24 lockCount: u32,
}
}

/// `ZeroOverheadHeap`'s vtable and `IMemoryHeap`'s (RTTI locators).
const ZERO_OVERHEAD_HEAP_VTABLE: u32 = 0x010a_2884;
const I_MEMORY_HEAP_VTABLE: u32 = 0x010a_28c8;
/// The `MemoryManager` singleton, its block free (`00aa42c0`,
/// `thiscall(manager, block, 1)`) and its deallocation (`00aa4060`,
/// `thiscall(manager, block)`).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;

// Typed from 00aa74c0
/// Return the zero-overhead heap's backing allocation.
// Translation incomplete: 00aa74c0 - the FS:[0] exception frame (restores the IMemoryHeap vtable if the free throws) is not translated
pub fn zero_overhead_heap_destruct(e: &mut Engine, this: Ptr<ZeroOverheadHeap>) {
    e.set(this, ZeroOverheadHeap::vtable, ZERO_OVERHEAD_HEAP_VTABLE);
    let heap = e.get(this, ZeroOverheadHeap::pHeap);
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_42c0,
        crate::bs_core::memorymanager::fn_00aa42c0(
            e,
            crate::word_as(MEMORY_MANAGER),
            crate::word_as(heap),
            crate::word_as(1u32)
        )
    );
    e.set(this, ZeroOverheadHeap::vtable, I_MEMORY_HEAP_VTABLE);
}

// Typed from 00aa7530
/// Bump the free pointer only if the block and header fit below the end.
pub fn zero_overhead_heap_allocate(
    e: &mut Engine,
    this: Ptr<ZeroOverheadHeap>,
    size: u32,
    _unused_2: u32,
) -> u32 {
    if e.get(this, ZeroOverheadHeap::pHeap) == 0 {
        return 0;
    }
    let mut block = 0;
    let end_of_block = e
        .get(this, ZeroOverheadHeap::pCurrentFree)
        .wrapping_add(size)
        .wrapping_add(4);
    let end_of_heap = e
        .get(this, ZeroOverheadHeap::pHeap)
        .wrapping_add(e.get(this, ZeroOverheadHeap::iSize));
    if end_of_block < end_of_heap {
        let lock = this.addr() + 0x20;
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_fbf0,
            crate::dispatch::refs::lock(e, crate::word_as(lock), crate::word_as(0u32))
        );
        let header = e.get(this, ZeroOverheadHeap::pCurrentFree);
        e.mem.set_u32(header, size);
        block = e.get(this, ZeroOverheadHeap::pCurrentFree).wrapping_add(4);
        e.set(
            this,
            ZeroOverheadHeap::pCurrentFree,
            block.wrapping_add(size),
        );
        let count = e.get(this, ZeroOverheadHeap::iAllocations).wrapping_add(1);
        e.set(this, ZeroOverheadHeap::iAllocations, count);
        // The inlined spin-lock release.
        let depth = e.get(this, ZeroOverheadHeap::lockCount).wrapping_sub(1);
        e.set(this, ZeroOverheadHeap::lockCount, depth);
        if e.get(this, ZeroOverheadHeap::lockCount) == 0 {
            e.set(this, ZeroOverheadHeap::lockOwner, 0);
        }
    }
    block
}

// Typed from 00aa75e0
/// Ignore individual frees on this monotonic heap.
pub fn fn_00aa75e0(_e: &mut Engine, _this: Ptr<ZeroOverheadHeap>, _unused_1: u32, _unused_2: u32) {}

// Typed from 00aa75f0
/// Test the pointer against the heap's strict lower boundary and upper limit.
pub fn zero_overhead_heap_pointer_in_heap(
    e: &mut Engine,
    this: Ptr<ZeroOverheadHeap>,
    pointer: u32,
) -> bool {
    if pointer <= e.get(this, ZeroOverheadHeap::pHeap) {
        return false;
    }
    let end = e
        .get(this, ZeroOverheadHeap::pHeap)
        .wrapping_add(e.get(this, ZeroOverheadHeap::iSize));
    pointer < end
}

// Typed from 00aa77e0
/// Release the backing heap before optionally freeing the object.
pub fn zero_overhead_heap_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<ZeroOverheadHeap>,
    flags: u32,
) -> Ptr<ZeroOverheadHeap> {
    typed_call!(FAMILY, 0x00aa_74c0, zero_overhead_heap_destruct(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

/// Writes one zero word through `stream`'s virtual slot +8 (`(buffer, 4)`) for a non-null
/// stream, answering what it answers; 0 for a null stream (`00aa7700`, `00aa7740`).
fn write_zero_word(e: &mut Engine, stream: u32) -> u32 {
    if stream == 0 {
        return 0;
    }
    e.with_stack(4, |e, word| {
        e.mem.set_u32(word.addr(), 0);
        e.vcall(stream, 8, &args![word, 4u32]).u32()
    })
}

// Typed from 00aa7630
/// Populate fourteen statistics words when an output buffer is present.
pub fn zero_overhead_heap_get_heap_stats(
    e: &mut Engine,
    this: Ptr<ZeroOverheadHeap>,
    stats: u32,
    _unused_2: u32,
) {
    if stats == 0 {
        return;
    }
    let name = e.vcall(this.addr(), 4, &args![]).u32();
    e.mem.set_u32(stats, name);
    let size = e.get(this, ZeroOverheadHeap::iSize);
    e.mem.set_u32(stats + 4, size);
    let size = e.get(this, ZeroOverheadHeap::iSize);
    e.mem.set_u32(stats + 8, size);
    let used = e
        .get(this, ZeroOverheadHeap::pCurrentFree)
        .wrapping_sub(e.get(this, ZeroOverheadHeap::pHeap));
    e.mem.set_u32(stats + 0xc, used);
    let allocations = e.get(this, ZeroOverheadHeap::iAllocations);
    e.mem.set_u32(stats + 0x10, allocations);
    e.mem.set_u32(stats + 0x14, 0);
    e.mem.set_u32(stats + 0x18, 0);
    let used = e
        .get(this, ZeroOverheadHeap::pCurrentFree)
        .wrapping_sub(e.get(this, ZeroOverheadHeap::pHeap));
    e.mem.set_u32(stats + 0x1c, used);
    e.mem.set_u32(stats + 0x20, 0);
    e.mem.set_u32(stats + 0x24, 0);
    e.mem.set_u32(stats + 0x28, 0x40);
    e.mem.set_u32(stats + 0x2c, 0);
    let allocations = e.get(this, ZeroOverheadHeap::iAllocations);
    e.mem.set_u32(stats + 0x30, allocations << 2);
    e.mem.set_u32(stats + 0x34, 0);
}

// Typed from 00aa7700
/// Emit a zero bucket count to a valid stream.
pub fn fn_00aa7700(e: &mut Engine, _this: Ptr<ZeroOverheadHeap>, stream: u32) -> u32 {
    write_zero_word(e, stream)
}

// Typed from 00aa7740
/// Write the empty block report regardless of the extra flag.
pub fn fn_00aa7740(
    e: &mut Engine,
    _this: Ptr<ZeroOverheadHeap>,
    stream: u32,
    _unused_2: u32,
) -> u32 {
    write_zero_word(e, stream)
}

// Typed from 00aa7780
/// Read the size word immediately preceding the payload.
pub fn zero_overhead_heap_size(
    e: &mut Engine,
    _this: Ptr<ZeroOverheadHeap>,
    block: u32,
    _unused_2: u32,
) -> u32 {
    e.mem.u32(block.wrapping_sub(4))
}

// Typed from 00aa77b0
/// Add four header bytes to the virtual size result.
pub fn zero_overhead_heap_total_size(
    e: &mut Engine,
    this: Ptr<ZeroOverheadHeap>,
    block: u32,
) -> u32 {
    e.vcall(this.addr(), 0x24, &args![block, 0u32])
        .u32()
        .wrapping_add(4)
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00aa_7630,
            zero_overhead_heap_get_heap_stats(Ptr<ZeroOverheadHeap>, u32, u32)
        ),
        entry!(0x00aa_7700, fn_00aa7700(Ptr<ZeroOverheadHeap>, u32) -> u32),
        entry!(
            0x00aa_7740,
            fn_00aa7740(Ptr<ZeroOverheadHeap>, u32, u32) -> u32
        ),
        entry!(
            0x00aa_7780,
            zero_overhead_heap_size(Ptr<ZeroOverheadHeap>, u32, u32) -> u32
        ),
        entry!(
            0x00aa_77b0,
            zero_overhead_heap_total_size(Ptr<ZeroOverheadHeap>, u32) -> u32
        ),
        entry!(
            0x00aa_74c0,
            zero_overhead_heap_destruct(Ptr<ZeroOverheadHeap>)
        ),
        entry!(
            0x00aa_7530,
            zero_overhead_heap_allocate(Ptr<ZeroOverheadHeap>, u32, u32) -> u32
        ),
        entry!(0x00aa_75e0, fn_00aa75e0(Ptr<ZeroOverheadHeap>, u32, u32)),
        entry!(
            0x00aa_75f0,
            zero_overhead_heap_pointer_in_heap(Ptr<ZeroOverheadHeap>, u32) -> bool
        ),
        entry!(
            0x00aa_77e0,
            zero_overhead_heap_scalar_deleting_destructor(
                Ptr<ZeroOverheadHeap>,
                u32,
            ) -> Ptr<ZeroOverheadHeap>
        ),
    ]
}
