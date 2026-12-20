//! `BSCore/memorymanager` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use super::memorypool::{MemoryPool, POOLS_BY_ADDRESS};
use engine_core::prelude::*;
use engine_core::units::platform::MEMORY_MANAGER;

// Typed from 00aa4030
/// Pass only the requested byte count to the allocator.
pub fn allocate_with_context(
    e: &mut Engine,
    this: Ptr,
    size: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) -> Ptr {
    e.call(0x00aa_3e40, &args![this, size]).ptr()
}

/// The CRT `free` (`_free`, `00ecd291`, cdecl, one word).
const CRT_FREE: u32 = 0x00ec_d291;

// Typed from 00aa42c0
/// Forward the block to CRT free and ignore the extra word.
pub fn fn_00aa42c0(e: &mut Engine, _this: Ptr, block: Ptr, _unused_2: u32) {
    e.call(CRT_FREE, &args![block]);
}

crate::image! {
    /// `MemoryManager` (Xbox PDB, 0x34c bytes there). The PC build has no `m_rlog`,
    /// `pSysmemBlockList`, `pAllocationLog`, `pUsageTracker` or `kContextTracker`, so every
    /// field below sits 0x40 (`bInitialized`) or 0x20c (the rest) lower than in the PDB, as
    /// the PC code's offsets show; the size is the PDB's less 0x20c (not confirmed on the PC).
    pub struct MemoryManager / MemoryManagerImage: 0x140 {
0x000 bInitialized: u8,
0x1 reserved_1: [u8; 1],
0x002 iNumHeaps: u16,
0x004 iNumPhysicalHeaps: u16,
0x6 reserved_6: [u8; 2],
0x008 ppHeaps: u32,
0xc reserved_c: [u8; 280],
0x124 ppPhysicalHeaps: u32,
0x128 reserved_128: [u8; 1],
0x129 bAllowPoolUse: u8,
0x12a reserved_12a: [u8; 22],
}
}

/// `pHeapsByContextA` (Xbox PDB): the 0x108 bytes at `+0xc` the teardown clears.
const HEAPS_BY_CONTEXT: u32 = 0x00c;
const HEAPS_BY_CONTEXT_BYTES: u32 = 0x108;
/// `kThreadScrapHeapMap` (Xbox PDB, a `BSMap<unsigned long,ScrapHeap *>`): its hash size at
/// `+4` and bucket array at `+8`.
const THREAD_SCRAP_HEAP_MAP: u32 = 0x114;
/// The thread block's word at `+0x2b4` (the allocation context the memory manager saves, sets
/// and restores).
const TLS_CONTEXT: u32 = 0x2b4;

/// `MemoryManager::Allocate` (`00aa3e40`, thiscall, one word) and `Deallocate` (`00aa4060`,
/// thiscall, one word), both platform stand-ins.
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;

/// `MemoryPool::InitPools` (`00aa6840`), `MemoryManager::SpecifyMemoryLayout` (`00866e00`,
/// thiscall) and `MemoryManager::SpecifyPools` (`00866770`, thiscall), the map's names.
const MEMORY_POOL_INIT_POOLS: u32 = 0x00aa_6840;
const SPECIFY_MEMORY_LAYOUT: u32 = 0x0086_6e00;
const SPECIFY_POOLS: u32 = 0x0086_6770;

// Typed from 00aa39c0
/// Initialize pool layout and reset the thread allocation context.
pub fn memory_manager_initialize(e: &mut Engine, this: Ptr<MemoryManager>) {
    e.call(MEMORY_POOL_INIT_POOLS, &args![]);
    e.call(SPECIFY_MEMORY_LAYOUT, &args![this]);
    e.set(this, MemoryManager::bInitialized, 1);
    e.call(SPECIFY_POOLS, &args![this]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    let tls = e.tls();
    e.mem.set_u32(tls + TLS_CONTEXT, 0);
}

const SCRAP_HEAP_DTOR: u32 = 0x00aa_5460;

/// Deletes each non-null heap of the array at `array_field` (as many as the `u16` at
/// `count_field`, read for every step) through its vtable slot 0 with 1, clears each entry
/// (the array pointer read again for every access), then hands the array to `Deallocate` on
/// the singleton. Nothing happens when the array pointer is null.
fn delete_heaps(
    e: &mut Engine,
    this: Ptr<MemoryManager>,
    array_field: Field<MemoryManager, u32>,
    count_field: Field<MemoryManager, u16>,
) {
    if e.get(this, array_field) == 0 {
        return;
    }
    let mut index: u16 = 0;
    while index < e.get(this, count_field) {
        let heap = e.mem.u32(e.get(this, array_field) + index as u32 * 4);
        if heap != 0 {
            e.vcall(heap, 0, &args![1u32]);
        }
        let slot = e.get(this, array_field) + index as u32 * 4;
        e.mem.set_u32(slot, 0);
        index = index.wrapping_add(1);
    }
    let array = e.get(this, array_field);
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, array]);
}

// Typed from 00aa3a40
// Translation incomplete: 00aa3a40 - the compiler's exception frame (FS:[0] chain, state at EBP-4, handler 00f1ec47) is not translated
/// Walk the per-thread scrap heaps during manager shutdown.
pub fn fn_00aa3a40(e: &mut Engine, this: Ptr<MemoryManager>) {
    let map = this.addr() + THREAD_SCRAP_HEAP_MAP;
    let mut first = 0;
    let mut bucket = 0u32;
    while bucket < e.mem.u32(map + 4) {
        let entry = e.mem.u32(e.mem.u32(map + 8) + bucket * 4);
        if entry != 0 {
            first = e.mem.u32(e.mem.u32(map + 8) + bucket * 4);
            break;
        }
        bucket += 1;
    }
    e.with_stack(0xc, |e, frame| {
        // EBP-0x10: the position; EBP-0x14: the key; EBP-0x18: the value.
        let (position, key, value) = (frame.addr() + 8, frame.addr() + 4, frame.addr());
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_c850,
                crate::dispatch::tile_graph::next_entry(
                    e,
                    crate::word_as(map),
                    crate::word_as(position),
                    crate::word_as(key),
                    crate::word_as(value)
                )
            );
            let heap = e.mem.u32(value);
            if heap != 0 {
                e.call(SCRAP_HEAP_DTOR, &args![heap]);
                e.call(DEALLOCATE, &args![MEMORY_MANAGER, heap]);
            }
        }
    });
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ae_91f0,
        crate::bs_audio::audio_maps::fn_00ae91f0(e, crate::word_as(map))
    );
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_5950,
        crate::bs_core::scrapheap::fn_00aa5950(e)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_68a0,
        crate::bs_core::memorypool::fn_00aa68a0(e)
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(
            e,
            crate::word_as(this.addr() + HEAPS_BY_CONTEXT),
            crate::word_as(0u32),
            crate::word_as(HEAPS_BY_CONTEXT_BYTES)
        )
    );
    e.set(this, MemoryManager::bInitialized, 0);
    delete_heaps(e, this, MemoryManager::ppHeaps, MemoryManager::iNumHeaps);
    delete_heaps(
        e,
        this,
        MemoryManager::ppPhysicalHeaps,
        MemoryManager::iNumPhysicalHeaps,
    );
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_4a60,
        crate::bs_core::pool_map::fn_00aa4a60(e, crate::word_as(map))
    );
}

// Typed from 00aa3cc0
// Translation incomplete: 00aa3cc0 - the compiler's exception frame (FS:[0] chain, state at EBP-4, handler 00f1ec75) is not translated
/// Switch allocation context while constructing a size-specific pool.
pub fn fn_00aa3cc0(
    e: &mut Engine,
    this: Ptr<MemoryManager>,
    block_size: u32,
    first: u32,
    second: u32,
) {
    let tls = e.tls();
    let saved = e.mem.u32(tls + TLS_CONTEXT);
    let tls = e.tls();
    e.mem.set_u32(tls + TLS_CONTEXT, 3);
    if block_size < 8 {
        let tls = e.tls();
        e.mem.set_u32(tls + TLS_CONTEXT, saved);
        return;
    }
    e.set(this, MemoryManager::bAllowPoolUse, 0);
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x80u32]).u32();
    let pool = if block != 0 {
        engine_core::typed_call!(crate::bs_core::FAMILY, 0x00aa_66a0, crate::bs_core::pool_lifetime::memory_pool_construct(e,crate::word_as(block),crate::word_as(block_size),crate::word_as(first),crate::word_as(second)); registers block, block_size, first, second)
            .u32()
    } else {
        0
    };
    if e.mem.u32(pool.wrapping_add(4)) == 0 && pool != 0 {
        engine_core::typed_call!(
            crate::bs_core::FAMILY,
            0x00aa_6800,
            crate::bs_core::pool_lifetime::fn_00aa6800(e, crate::word_as(pool))
        );
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, pool]);
    }
    e.set(this, MemoryManager::bAllowPoolUse, 1);
    let tls = e.tls();
    e.mem.set_u32(tls + TLS_CONTEXT, saved);
}

/// `_realloc` (`00eccf5d`, cdecl: block, size).
const REALLOC: u32 = 0x00ec_cf5d;

// Typed from 00aa4150
/// Copy the common byte range when resizing a known allocation.
pub fn fn_00aa4150(e: &mut Engine, this: Ptr<MemoryManager>, block: u32, size: u32) -> u32 {
    let mut old_size = e.call(0x00aa_44c0, &args![this, block]).u32();
    if old_size == 0 {
        return e.call(REALLOC, &args![block, size]).u32();
    }
    let new_block = e.call(ALLOCATE, &args![this, size]).u32();
    if old_size > size {
        old_size = size;
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(new_block),
            crate::word_as(block),
            crate::word_as(old_size)
        )
    );
    e.call(DEALLOCATE, &args![this, block]);
    new_block
}

/// `_malloc` (`00ecd1c7`, cdecl, one word).
const MALLOC: u32 = 0x00ec_d1c7;

// Typed from 00aa4290
/// Allocate through CRT malloc using the first argument.
pub fn fn_00aa4290(e: &mut Engine, _this: Ptr, size: u32, _unused_2: u32) -> u32 {
    e.call(MALLOC, &args![size]).u32()
}

/// The import slot of KERNEL32 `GetCurrentThreadId` (`00fdf1d0`).
const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
/// `ScrapHeap::ScrapHeap` (`00aa53f0`, thiscall; the map's name).
const SCRAP_HEAP_CTOR: u32 = 0x00aa_53f0;

// Typed from 00aa42e0
// Translation incomplete: 00aa42e0 - the compiler's exception frame (FS:[0] chain, state at EBP-4, handler 00f1ec9b) is not translated
/// Look up or create the calling thread's scrap heap.
pub fn memory_manager_get_thread_scrap_heap(e: &mut Engine, this: Ptr<MemoryManager>) -> Ptr {
    let thread = e.call(GET_CURRENT_THREAD_ID, &args![]).u32();
    let map = this.addr() + THREAD_SCRAP_HEAP_MAP;
    e.with_stack(4, |e, heap_at| {
        e.mem.set_u32(heap_at.addr(), 0);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a1_e380, crate::dispatch::refs::map_lookup(e,crate::word_as(map),crate::word_as(thread),crate::word_as(heap_at)); registers map, thread, heap_at);
        if e.mem.u32(heap_at.addr()) == 0 {
            let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x10u32]).u32();
            let heap = if block != 0 {
                e.call(SCRAP_HEAP_CTOR, &args![block]).u32()
            } else {
                0
            };
            e.mem.set_u32(heap_at.addr(), heap);
            let heap = e.mem.u32(heap_at.addr());
            engine_core::typed_call!(crate::bs_core::FAMILY, 0x00aa_4860, crate::bs_core::bsblockmemheap::bs_map_base_block_mem_page_set_at(e,crate::word_as(map),crate::word_as(thread),crate::word_as(heap)));
        }
        Ptr::new(e.mem.u32(heap_at.addr()))
    })
}

const MSIZE: u32 = 0x00ec_d31f;

// Typed from 00aa44c0
/// Check the address-indexed pool before resolving block size.
pub fn fn_00aa44c0(e: &mut Engine, this: Ptr<MemoryManager>, block: u32) -> u32 {
    let pool: Ptr<MemoryPool> = Ptr::new(e.mem.u32(POOLS_BY_ADDRESS + (block >> 24) * 4));
    if !pool.is_null() {
        let start = e.get(pool, MemoryPool::pHeap);
        let inside = block >= start && {
            let start = e.get(pool, MemoryPool::pHeap);
            let size = e.get(pool, MemoryPool::iPoolSize);
            block < start.wrapping_add(size)
        };
        if inside {
            return e.get(pool, MemoryPool::iAlignedBlockSize);
        }
    }
    let heap = engine_core::typed_call!(crate::bs_core::FAMILY, 0x00aa_45a0, crate::bs_core::heap_lookup::fn_00aa45a0(e,crate::word_as(this),crate::word_as(block)); registers this, block).u32();
    if heap != 0 {
        return e.vcall(heap, 0x24, &args![block, 0u32]).u32();
    }
    let heap = engine_core::typed_call!(crate::bs_core::FAMILY, 0x00aa_4610, crate::bs_core::heap_lookup::fn_00aa4610(e,crate::word_as(this),crate::word_as(block)); registers this, block).u32();
    if heap != 0 {
        return e.vcall(heap, 0x24, &args![block, 0u32]).u32();
    }
    e.call(MSIZE, &args![block]).u32()
}

// Typed from 00aa3a10
/// Clear the thread-local allocation context.
pub fn fn_00aa3a10(e: &mut Engine, this: Ptr) -> Ptr {
    let thread = e.tls();
    e.mem.set_u32(thread + TLS_CONTEXT, 0);
    e.mem.set_u8(this.addr(), 1);
    this
}

// Typed from 00aa41e0
/// Return zero for either pair of input words.
pub fn fn_00aa41e0(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    0
}

// Typed from 00aa41f0
/// Consume three arguments without changing manager state.
pub fn fn_00aa41f0(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32, _unused_3: u32) {}

// Typed from 00aa4200
/// Resize the block using only its pointer and new byte count.
pub fn fn_00aa4200(
    e: &mut Engine,
    this: Ptr<MemoryManager>,
    block: u32,
    size: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let mut old_size = e.call(0x00aa_44c0, &args![this, block]).u32();
    if old_size == 0 {
        return e.call(REALLOC, &args![block, size]).u32();
    }
    let new_block = e.call(ALLOCATE, &args![this, size]).u32();
    if old_size > size {
        old_size = size;
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(new_block),
            crate::word_as(block),
            crate::word_as(old_size)
        )
    );
    e.call(DEALLOCATE, &args![this, block]);
    new_block
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_3a10, fn_00aa3a10(Ptr)-> Ptr),
        entry!(0x00aa_41e0, fn_00aa41e0(Ptr, u32, u32)-> u32),
        entry!(0x00aa_41f0, fn_00aa41f0(Ptr, u32, u32, u32)),
        entry!(
            0x00aa_4200,
            fn_00aa4200(Ptr<MemoryManager>, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00aa_4030, allocate_with_context(Ptr, u32, u32, u32, u32)-> Ptr),
        entry!(0x00aa_42c0, fn_00aa42c0(Ptr, Ptr, u32)),
        entry!(0x00aa_39c0, memory_manager_initialize(Ptr<MemoryManager>)),
        entry!(0x00aa_3a40, fn_00aa3a40(Ptr<MemoryManager>)),
        entry!(0x00aa_3cc0, fn_00aa3cc0(Ptr<MemoryManager>, u32, u32, u32)),
        entry!(
            0x00aa_4150,
            fn_00aa4150(Ptr<MemoryManager>, u32, u32) -> u32
        ),
        entry!(0x00aa_4290, fn_00aa4290(Ptr, u32, u32)-> u32),
        entry!(
            0x00aa_42e0,
            memory_manager_get_thread_scrap_heap(Ptr<MemoryManager>) -> Ptr
        ),
        entry!(0x00aa_44c0, fn_00aa44c0(Ptr<MemoryManager>, u32) -> u32),
    ]
}
