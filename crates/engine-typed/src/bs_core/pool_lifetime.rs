//! `BSCore/run_00aa6680` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! `MemoryPool`'s constructor and destructor body and the release of its
//! address range (the layout of `memorypool.rs`). Two PC-only words the
//! constructor fills, +0x5c and +0x60, are written at their offsets.

use super::memorypool::MemoryPool;
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

/// The `MemoryManager` singleton, its allocation (`00aa3e40`,
/// `thiscall(manager, size)`) and its deallocation (`00aa4060`).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
/// Import slot of `VirtualFree`, and `MEM_RELEASE`.
const VIRTUAL_FREE: u32 = 0x00fd_f10c;
const MEM_RELEASE: u32 = 0x8000;
/// The PC-only words: the blocks of a page split into a sixth (+0x5c) and
/// the rest (+0x60).
const SIXTH_OF_PAGE_BLOCKS: u32 = 0x5c;
const REST_OF_PAGE_BLOCKS: u32 = 0x60;

// Typed from 00aa6680
/// Give back the pool's entire reserved address range.
pub fn fn_00aa6680(e: &mut Engine, this: Ptr<MemoryPool>) -> u32 {
    let heap = e.get(this, MemoryPool::pHeap);
    e.call(VIRTUAL_FREE, &args![heap, 0u32, MEM_RELEASE]).u32()
}

// Typed from 00aa66a0
/// Configure pool geometry and description for a fixed block size.
pub fn memory_pool_construct(
    e: &mut Engine,
    this: Ptr<MemoryPool>,
    block_size: u32,
    pool_size: u32,
    description: u32,
) -> Ptr<MemoryPool> {
    e.set(this, MemoryPool::pDescription, description);
    e.set(this, MemoryPool::pHeap, 0);
    e.set(this, MemoryPool::pFreeHead, 0);
    e.set(this, MemoryPool::uiOwningThread, 0);
    e.set(this, MemoryPool::uiLockCount, 0);
    e.set(this, MemoryPool::iHighCommitedPages, 0);
    e.set(this, MemoryPool::pPageRefCount, 0);
    e.set(this, MemoryPool::iPoolSize, pool_size);
    e.set(this, MemoryPool::iNumFreeBlocks, 0);
    e.set(this, MemoryPool::iNumCommittedPages, 0);
    e.set(this, MemoryPool::iNumPages, pool_size >> 12);
    e.set(this, MemoryPool::iAlignedBlockSize, block_size);
    if e.get(this, MemoryPool::iAlignedBlockSize) != 0 {
        let aligned = e.get(this, MemoryPool::iAlignedBlockSize).wrapping_add(3) & 0xffff_fffc;
        e.set(this, MemoryPool::iAlignedBlockSize, aligned);
    }
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_65b0,
        crate::bs_core::pool_reserve::fn_00aa65b0(e, crate::word_as(this))
    );
    if e.get(this, MemoryPool::pHeap) == 0 {
        return this;
    }
    // `MUL` by 2; `SETO`/`NEG`/`OR` make an overflowing size all ones.
    let bytes = (pool_size >> 12).saturating_mul(2);
    let counts = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, bytes])
        .u32();
    e.set(this, MemoryPool::pPageRefCount, counts);
    // `DIV`: a zero block size faults here in the game, as it panics here.
    let per_page = 0x1000 / e.get(this, MemoryPool::iAlignedBlockSize);
    e.mem
        .set_u32(this.addr() + SIXTH_OF_PAGE_BLOCKS, per_page / 6);
    let sixth = e.mem.u32(this.addr() + SIXTH_OF_PAGE_BLOCKS);
    e.mem.set_u32(
        this.addr() + REST_OF_PAGE_BLOCKS,
        per_page.wrapping_sub(sixth),
    );
    let mut page = 0;
    while page < e.get(this, MemoryPool::iNumPages) {
        let counts = e.get(this, MemoryPool::pPageRefCount);
        e.mem
            .set_u16(counts.wrapping_add(page.wrapping_mul(2)), 0xffff);
        page += 1;
    }
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6980,
        crate::bs_core::memorypool::fn_00aa6980(e, crate::word_as(this))
    );
    this
}

// Typed from 00aa6800
/// Release any backing range held by the pool.
pub fn fn_00aa6800(e: &mut Engine, this: Ptr<MemoryPool>) {
    if e.get(this, MemoryPool::pHeap) != 0 {
        typed_call!(FAMILY, 0x00aa_6680, fn_00aa6680(e, this));
        engine_core::typed_call!(
            crate::bs_core::FAMILY,
            0x00aa_6a10,
            crate::bs_core::memorypool::fn_00aa6a10(e, crate::word_as(this))
        );
    }
    let counts = e.get(this, MemoryPool::pPageRefCount);
    e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, counts]);
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_6680, fn_00aa6680(Ptr<MemoryPool>) -> u32),
        entry!(
            0x00aa_66a0,
            memory_pool_construct(Ptr<MemoryPool>, u32, u32, u32) -> Ptr<MemoryPool>
        ),
        entry!(0x00aa_6800, fn_00aa6800(Ptr<MemoryPool>)),
    ]
}
