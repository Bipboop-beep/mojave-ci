//! `BSCore/run_00aa8ca0` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! `AbstractHeap`'s constructor, destructor, heap set-up and tear-down (the
//! class by its vtable `010a2bbc`, RTTI `.?AVAbstractHeap@@`). The class's
//! own unit is `BSCore/abstractheap`, so its fields are read and
//! written at their offsets, named after the Xbox PDB members; the PC
//! offsets match the PDB's up to the critical section at +0x20d8.

use engine_core::prelude::*;

/// `IMemoryHeap`'s vtable (RTTI `.?AVIMemoryHeap@@`) and `AbstractHeap`'s
/// (RTTI `.?AVAbstractHeap@@`).
const I_MEMORY_HEAP_VTABLE: u32 = 0x010a_28c8;
const ABSTRACT_HEAP_VTABLE: u32 = 0x010a_2bbc;
/// Import slots of `InitializeCriticalSection` and `DeleteCriticalSection`.
const INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;

/// `AbstractHeap` field offsets (Xbox PDB names, the PC offsets).
const NAME: u32 = 0x04; // pName
const DEFAULT_ALIGNMENT: u32 = 0x08; // iDefaultAlignment
const MIN_FREE_BLOCK_SIZE: u32 = 0x0c; // MinFreeBlockSize
const PAGE_SIZE: u32 = 0x10; // iPageSize
const MEM_HEAP_SIZE: u32 = 0x14; // MemHeapSize
const INITIAL_SIZE: u32 = 0x18; // iInitialSize
const CURRENT_SIZE: u32 = 0x1c; // iCurrentSize
const MEM_HEAP: u32 = 0x30; // pMemHeap
const SMALL_FREE_LISTS: u32 = 0x44; // pSmallFreeList: 0x400 lists of 8 bytes
const LAST_SMALL_LIST: u32 = 0x2044; // pLastSmallList
const LARGE_FREE_LIST: u32 = 0x2048; // LargeFreeList (8 bytes)
const DELAYED_FREE_BLOCKS: u32 = 0x2050; // pDelayedFreeBlocksA
const NEXT_DELAYED_FREE_INDEX: u32 = 0x2054; // iNextDelayedFreeIndex
const SUB_BUCKETS: u32 = 0x2058; // pSubBuckets: 16 of 8 bytes
const CRITICAL_SECTION: u32 = 0x20d8; // CriticalSectionO

// Typed from 00aa8ca0
/// Initialize heap sizing, name and synchronization state.
pub fn abstract_heap_construct(
    e: &mut Engine,
    this: Ptr,
    size: u32,
    initial_size: u32,
    name: u32,
    page_size: u32,
) -> Ptr {
    let at = this.addr();
    e.mem.set_u32(at, I_MEMORY_HEAP_VTABLE);
    e.mem.set_u32(at, ABSTRACT_HEAP_VTABLE);
    e.mem.set_u32(at + NAME, name);
    e.mem.set_u32(at + DEFAULT_ALIGNMENT, 4);
    e.mem.set_u32(at + PAGE_SIZE, page_size);
    e.mem.set_u32(at + MEM_HEAP_SIZE, size);
    e.mem.set_u32(at + INITIAL_SIZE, initial_size);
    e.mem.set_u32(at + CURRENT_SIZE, initial_size);
    for offset in (0x20..=0x40).step_by(4) {
        e.mem.set_u32(at + offset, 0);
    }
    e.call(INITIALIZE_CRITICAL_SECTION, &args![at + CRITICAL_SECTION]);
    e.mem.set_u32(at + MIN_FREE_BLOCK_SIZE, 8 + 8);
    e.mem.set_u32(at + DELAYED_FREE_BLOCKS, 0);
    e.mem.set_u32(at + NEXT_DELAYED_FREE_INDEX, 0);
    this
}

// Typed from 00aa8da0
/// Delete the heap lock during destruction.
pub fn abstract_heap_destruct(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    e.mem.set_u32(at, ABSTRACT_HEAP_VTABLE);
    e.call(DELETE_CRITICAL_SECTION, &args![at + CRITICAL_SECTION]);
    e.mem.set_u32(at, I_MEMORY_HEAP_VTABLE);
}

// Typed from 00aa8dd0
/// Request backing memory from the heap implementation.
pub fn fn_00aa8dd0(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    let size = e.mem.u32(at + MEM_HEAP_SIZE);
    let current = e.mem.u32(at + CURRENT_SIZE);
    let memory = e.vcall(at, 0x30, &args![size, current]).u32();
    e.mem.set_u32(at + MEM_HEAP, memory);
    if e.mem.u32(at + MEM_HEAP) == 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_cec5,
            crate::crt::glue::exit(e, crate::word_as(0u32))
        );
    }
    e.mem
        .set_u32(at + LAST_SMALL_LIST, at + SMALL_FREE_LISTS + 0x3ff * 8);
    let lists_per_bucket: u32 = 0x40;
    for bucket in 0..0x10u32 {
        e.mem.set_u32(at + SUB_BUCKETS + bucket * 8, 0);
        let first_list = at + SMALL_FREE_LISTS + bucket * lists_per_bucket * 8;
        e.mem.set_u32(at + SUB_BUCKETS + bucket * 8 + 4, first_list);
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(
            e,
            crate::word_as(at + SMALL_FREE_LISTS),
            crate::word_as(0u32),
            crate::word_as(0x2000u32)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(
            e,
            crate::word_as(at + LARGE_FREE_LIST),
            crate::word_as(0u32),
            crate::word_as(8u32)
        )
    );
}

// Typed from 00aa8ea0
/// Drain all 1024 small free lists during heap shutdown.
pub fn fn_00aa8ea0(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    for index in 0..0x400u32 {
        let list = at + SMALL_FREE_LISTS + index * 8;
        while e.mem.u32(list + 4) != 0 {
            let block = e.mem.u32(list + 4);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00aa_9e50,
                crate::dispatch::unplaced_b_g4_a::fn_00aa9e50(
                    e,
                    this,
                    Ptr::new(list),
                    Ptr::new(block)
                )
            );
        }
    }
    while e.mem.u32(at + LARGE_FREE_LIST + 4) != 0 {
        let block = e.mem.u32(at + LARGE_FREE_LIST + 4);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_9e50,
            crate::dispatch::unplaced_b_g4_a::fn_00aa9e50(
                e,
                this,
                Ptr::new(at + LARGE_FREE_LIST),
                Ptr::new(block)
            )
        );
    }
    let memory = e.mem.u32(at + MEM_HEAP);
    e.vcall(at, 0x34, &args![memory]);
    e.mem.set_u32(at + MEM_HEAP, 0);
    e.mem.set_u32(at + MEM_HEAP_SIZE, 0);
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_8ca0, abstract_heap_construct(Ptr, u32, u32, u32, u32)-> Ptr),
        entry!(0x00aa_8da0, abstract_heap_destruct(Ptr)),
        entry!(0x00aa_8dd0, fn_00aa8dd0(Ptr)),
        entry!(0x00aa_8ea0, fn_00aa8ea0(Ptr)),
    ]
}
