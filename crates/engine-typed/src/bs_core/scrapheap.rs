//! `BSCore/scrapheap` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! `ScrapHeap` is a stack-like allocator over one reserved 8 MiB address range
//! that it commits as needed; every block carries an 8-byte header (size and
//! previous block) and freeing marks the block, then pops the freed blocks off
//! the top. `ScrapHeapManager` keeps up to 64 committed ranges that heaps have
//! given back, so the next heap can reuse them.
//!
//! Several functions in this unit call the manager singleton accessor
//! (`00866d10`, `ScrapHeapManager::Instance` (Xbox PDB), another unit) and
//! `VirtualAlloc`/`VirtualFree` through their import slots.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::units::platform::MEMORY_MANAGER;

/// `ScrapHeapManager::Instance` (Xbox PDB), `00866d10`, no arguments: returns
/// the manager, creating it first when `011f63b4` is empty.
const MANAGER_INSTANCE: u32 = 0x0086_6d10;
/// The global holding the manager singleton.
const MANAGER_GLOBAL: u32 = 0x011f_63b4;
/// `00866a90`, `thiscall` on the memory manager (`011f6238`) with three
/// stack words (a zero, the retry count, the address of a flag byte): called
/// when a commit failed; returns the new retry count.
const COMMIT_FAILED: u32 = 0x0086_6a90;
/// `MemoryManager::Allocate` (`00aa3e40`) and `Deallocate` (`00aa4060`).
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
/// Import slots of `VirtualAlloc` and `VirtualFree` (`kernel32`, stdcall).
const VIRTUAL_ALLOC: u32 = 0x00fd_f114;
const VIRTUAL_FREE: u32 = 0x00fd_f10c;

/// `MEM_COMMIT`, `MEM_RESERVE`, `MEM_DECOMMIT`, `MEM_RELEASE`,
/// `PAGE_READWRITE` (Windows constants the calls pass).
const MEM_COMMIT: u32 = 0x1000;
const MEM_RESERVE: u32 = 0x2000;
const MEM_DECOMMIT: u32 = 0x4000;
const MEM_RELEASE: u32 = 0x8000;
const PAGE_READWRITE: u32 = 4;

/// Bytes a heap reserves (`0x800000`), and so the largest it can grow to.
const RESERVED_BYTES: u32 = 0x0080_0000;
/// The size `ScrapHeap::ScrapHeap` initializes a heap with.
const DEFAULT_HEAP_SIZE: u32 = 0x1_0000;
/// Heaps no larger than this are never shrunk.
const SHRINK_FLOOR: u32 = 0x1_0000;
/// Bit 31 of a block header's size word: the block has been freed.
const FREED_FLAG: u32 = 0x8000_0000;
/// Size of a block header (`ScrapHeap::Header`).
const HEADER_BYTES: u32 = 8;
/// Committed ranges the manager can keep (`0x40`).
const MAX_BUFFERS: u32 = 0x40;

/// Names the callers pass to the lock (never read by it).
const NAME_REQUEST_BUFFER: u32 = 0x010a_2724;
const NAME_RELEASE_BUFFER: u32 = 0x010a_2748;
const NAME_FREE_ALL_BUFFERS: u32 = 0x010a_276c;
const NAME_FREE_BUFFERS: u32 = 0x010a_2790;

crate::image! {
    /// `ScrapHeap` (Xbox PDB), 0x14 bytes (`iThreadLock` at +0x10 is not
    /// touched by this unit; 0x14 is also the size `BSScrapMap` gives it).
    /// The pointer fields are kept as `u32` addresses, since the code does
    /// arithmetic on them.
    pub struct ScrapHeap / ScrapHeapImage: 0x14 {
0x00 pMemHeap: u32,
0x04 pCurrentStackLoc: u32,
0x08 pEndHeap: u32,
0x0C pLastBlock: u32,
0x10 reserved_10: [u8; 4],
}

    /// `ScrapHeap::Header` (Xbox PDB): in front of every block.
    pub struct ScrapHeapHeader / ScrapHeapHeaderImage: 0x08 {
0x00 iSize: u32,
0x04 pPrev: u32,
}

    /// `ScrapHeapBuffer` (Xbox PDB): one committed range kept by the manager.
    pub struct ScrapHeapBuffer / ScrapHeapBufferImage: 0x08 {
0x00 pBuffer: u32,
0x04 iCommittedSize: u32,
}

    /// `ScrapHeapManager` (Xbox PDB), 0x240 bytes on the PC (the creation
    /// allocates 0x240): 64 buffers of 8 bytes, then these. The PDB's layout
    /// differs (512-byte table, `BufferLock` at +0x208); the offsets here are
    /// the PC code's.
    pub struct ScrapHeapManager / ScrapHeapManagerImage: 0x240 {
0x0 reserved_0: [u8; 512],
0x200 iBufferCount: u32,
0x204 iBufferTotalSize: u32,
0x208 reserved_208: [u8; 24],
0x220 uiOwningThread: u32,
0x224 uiLockCount: u32,
0x228 reserved_228: [u8; 24],
}
}

/// The singleton manager (`ScrapHeapManager::Instance`, another unit).
fn instance(e: &mut Engine) -> Ptr<ScrapHeapManager> {
    e.call(MANAGER_INSTANCE, &args![]).ptr()
}

/// Entry `index` of the manager's buffer table.
fn buffer_entry(manager: Ptr<ScrapHeapManager>, index: u32) -> Ptr<ScrapHeapBuffer> {
    manager.cast::<ScrapHeapBuffer>().index(index, 8)
}

/// The manager's lock: the address `BufferLock` sits at.
fn buffer_lock(manager: Ptr<ScrapHeapManager>) -> Ptr {
    manager.byte_add(0x220)
}

/// Takes the buffer lock (`0040fbf0`) under the given call-site name.
fn lock_buffers(e: &mut Engine, manager: Ptr<ScrapHeapManager>, name: u32) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(
            e,
            crate::word_as(buffer_lock(manager)),
            crate::word_as(name)
        )
    );
}

/// The lock release the compiler inlined at the end of every locked
/// function: decrements the count and clears the owner when it reaches 0.
fn unlock_buffers(e: &mut Engine, manager: Ptr<ScrapHeapManager>) {
    let count = e
        .get(manager, ScrapHeapManager::uiLockCount)
        .wrapping_sub(1);
    e.set(manager, ScrapHeapManager::uiLockCount, count);
    if count == 0 {
        // The compiler inlined BSSpinLock's final x86 store here (for example
        // 00aa5bea and 00aa5c68). It must publish the buffer table before
        // another native thread claims the lock, just as 0040fba0 must.
        if e.mem.is_shared() {
            if let Some(owner) = e.mem.atomic_u32(buffer_lock(manager).addr()) {
                owner.store(0, std::sync::atomic::Ordering::Release);
                return;
            }
            std::sync::atomic::fence(std::sync::atomic::Ordering::Release);
        }
        e.set(manager, ScrapHeapManager::uiOwningThread, 0);
    }
}

// Typed from 00aa53f0
/// Create a scrap heap with a 64 KiB starting buffer.
pub fn scrap_heap_scrap_heap(e: &mut Engine, this: Ptr<ScrapHeap>) -> Ptr<ScrapHeap> {
    typed_call!(
        FAMILY,
        0x00aa_57b0,
        scrap_heap_init(e, this, DEFAULT_HEAP_SIZE)
    );
    this
}

// Typed from 00aa5410
/// Round the requested scrap heap capacity up to 64 KiB units.
pub fn fn_00aa5410(e: &mut Engine, this: Ptr<ScrapHeap>, size: u32) -> Ptr<ScrapHeap> {
    let size = if size & 0xffff != 0 {
        size.wrapping_add(0x1_0000) & 0xffff_0000
    } else {
        size
    };
    typed_call!(FAMILY, 0x00aa_57b0, scrap_heap_init(e, this, size));
    this
}

// Typed from 00aa5460
/// Return the entire scrap buffer to its manager.
pub fn fn_00aa5460(e: &mut Engine, this: Ptr<ScrapHeap>) {
    let start = e.get(this, ScrapHeap::pMemHeap);
    let end = e.get(this, ScrapHeap::pEndHeap);
    let manager = instance(e);
    typed_call!(
        FAMILY,
        0x00aa_5b70,
        scrap_heap_manager_release_buffer(e, manager, start, end.wrapping_sub(start))
    );
    e.set(this, ScrapHeap::pMemHeap, 0);
    e.set(this, ScrapHeap::pCurrentStackLoc, 0);
}

// Typed from 00aa54a0
/// Advance the heap top for an aligned allocation.
pub fn scrap_heap_allocate(e: &mut Engine, this: Ptr<ScrapHeap>, size: u32, alignment: u32) -> u32 {
    let start = e.get(this, ScrapHeap::pMemHeap);
    let top = e.get(this, ScrapHeap::pCurrentStackLoc);
    let mut data = top.wrapping_add(HEADER_BYTES);
    let misalignment = if alignment != 0 {
        alignment.wrapping_sub(1) & data
    } else {
        0
    };
    let header = if misalignment != 0 {
        data = alignment.wrapping_sub(misalignment).wrapping_add(data);
        data.wrapping_sub(HEADER_BYTES)
    } else {
        top
    };
    let block_end = data.wrapping_add(size);

    let heap_end = e.get(this, ScrapHeap::pEndHeap);
    let committed = heap_end.wrapping_sub(start);
    if block_end >= heap_end && committed < RESERVED_BYTES {
        let needed = block_end.wrapping_sub(heap_end);
        let mut doubled = committed.wrapping_add(committed);
        let mut extra = committed;
        while extra < needed {
            doubled = doubled.wrapping_shl(1);
            extra = doubled.wrapping_sub(committed);
        }
        let manager = instance(e);
        typed_call!(
            FAMILY,
            0x00aa_5e30,
            scrap_heap_manager_expand_buffer(e, manager, start, committed, extra)
        );
        let heap_end = e.get(this, ScrapHeap::pEndHeap);
        e.set(this, ScrapHeap::pEndHeap, heap_end.wrapping_add(extra));
    }

    let heap_end = e.get(this, ScrapHeap::pEndHeap);
    if block_end < heap_end {
        let header: Ptr<ScrapHeapHeader> = Ptr::new(header);
        e.set(header, ScrapHeapHeader::iSize, size);
        let last = e.get(this, ScrapHeap::pLastBlock);
        e.set(header, ScrapHeapHeader::pPrev, last);
        e.set(this, ScrapHeap::pLastBlock, header.addr());
        e.set(this, ScrapHeap::pCurrentStackLoc, block_end);
        data
    } else {
        0
    }
}

// Typed from 00aa55e0
/// Extract the byte count and alignment from the allocation arguments.
pub fn fn_00aa55e0(
    e: &mut Engine,
    this: Ptr<ScrapHeap>,
    size: u32,
    _unused_1: u32,
    _unused_2: u32,
    alignment: u32,
) -> u32 {
    e.call(0x00aa_54a0, &args![this, size, alignment]).u32()
}

// Typed from 00aa5610
/// Mark the block free and unwind consecutive free blocks at the top.
pub fn scrap_heap_deallocate(e: &mut Engine, this: Ptr<ScrapHeap>, block: u32) {
    if block == 0 {
        return;
    }
    let header: Ptr<ScrapHeapHeader> = Ptr::new(block.wrapping_sub(HEADER_BYTES));
    let size_word = e.get(header, ScrapHeapHeader::iSize);
    if size_word & FREED_FLAG != 0 {
        return;
    }
    e.set(header, ScrapHeapHeader::iSize, size_word | FREED_FLAG);

    loop {
        let last = e.get(this, ScrapHeap::pLastBlock);
        if last == 0 {
            let start = e.get(this, ScrapHeap::pMemHeap);
            e.set(this, ScrapHeap::pCurrentStackLoc, start);
            break;
        }
        let last: Ptr<ScrapHeapHeader> = Ptr::new(last);
        let last_size = e.get(last, ScrapHeapHeader::iSize);
        if last_size & FREED_FLAG == 0 {
            let end_of_block = last
                .addr()
                .wrapping_add(last_size)
                .wrapping_add(HEADER_BYTES);
            e.set(this, ScrapHeap::pCurrentStackLoc, end_of_block);
            break;
        }
        let previous = e.get(last, ScrapHeapHeader::pPrev);
        e.set(this, ScrapHeap::pLastBlock, previous);
    }

    let start = e.get(this, ScrapHeap::pMemHeap);
    let heap_end = e.get(this, ScrapHeap::pEndHeap);
    let top = e.get(this, ScrapHeap::pCurrentStackLoc);
    let committed = heap_end.wrapping_sub(start);
    let half = committed >> 1;
    if half < heap_end.wrapping_sub(top) && committed > SHRINK_FLOOR {
        let manager = instance(e);
        typed_call!(
            FAMILY,
            0x00aa_5e90,
            scrap_heap_manager_decommit_tail(e, manager, start, committed, half)
        );
        let heap_end = e.get(this, ScrapHeap::pEndHeap);
        e.set(this, ScrapHeap::pEndHeap, heap_end.wrapping_sub(half));
    }
}

// Typed from 00aa5710
/// Strip the freed bit when reporting a non-null block's size.
pub fn fn_00aa5710(e: &mut Engine, _this: Ptr<ScrapHeap>, block: u32) -> u32 {
    if block == 0 {
        return 0;
    }
    let header: Ptr<ScrapHeapHeader> = Ptr::new(block.wrapping_sub(HEADER_BYTES));
    e.get(header, ScrapHeapHeader::iSize) & !FREED_FLAG
}

// Typed from 00aa5740
/// Rewind the heap and forget the latest block.
pub fn fn_00aa5740(e: &mut Engine, this: Ptr<ScrapHeap>, _unused_1: u32) {
    let start = e.get(this, ScrapHeap::pMemHeap);
    e.set(this, ScrapHeap::pCurrentStackLoc, start);
    e.set(this, ScrapHeap::pLastBlock, 0);
}

// Typed from 00aa5770
/// Follow the allocation chain backward from the heap top.
pub fn fn_00aa5770(e: &mut Engine, this: Ptr<ScrapHeap>) {
    let start = e.get(this, ScrapHeap::pMemHeap);
    let top = e.get(this, ScrapHeap::pCurrentStackLoc);
    if top != start {
        let mut block = e.get(this, ScrapHeap::pLastBlock);
        while block != 0 {
            block = e.get(Ptr::<ScrapHeapHeader>::new(block), ScrapHeapHeader::pPrev);
        }
    }
}

// Typed from 00aa57b0
/// Acquire a buffer and use the capacity granted by its manager.
pub fn scrap_heap_init(e: &mut Engine, this: Ptr<ScrapHeap>, size: u32) {
    let manager = instance(e);
    // The size is the function's own stack argument, which `RequestBuffer`
    // is given the address of and may overwrite.
    let (start, size) = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), size);
        let start = typed_call!(
            FAMILY,
            0x00aa_59b0,
            scrap_heap_manager_request_buffer(e, manager, slot)
        );
        (start, e.mem.u32(slot.addr()))
    });
    e.set(this, ScrapHeap::pMemHeap, start);
    e.set(this, ScrapHeap::pCurrentStackLoc, start);
    e.set(this, ScrapHeap::pEndHeap, start.wrapping_add(size));
    e.set(this, ScrapHeap::pLastBlock, 0);
}

// Typed from 00aa5800
/// Count live allocations along the backward block chain.
pub fn fn_00aa5800(e: &mut Engine, this: Ptr<ScrapHeap>) -> i32 {
    let mut live = 0;
    let start = e.get(this, ScrapHeap::pMemHeap);
    let top = e.get(this, ScrapHeap::pCurrentStackLoc);
    if top != start {
        let mut block = e.get(this, ScrapHeap::pLastBlock);
        while block != 0 {
            let header: Ptr<ScrapHeapHeader> = Ptr::new(block);
            if e.get(header, ScrapHeapHeader::iSize) & FREED_FLAG == 0 {
                live += 1;
            }
            block = e.get(header, ScrapHeapHeader::pPrev);
        }
    }
    live
}

// Typed from 00aa5860
/// `ScrapHeapManager` constructor: no buffers, no total, lock free.
pub fn fn_00aa5860(e: &mut Engine, this: Ptr<ScrapHeapManager>) -> Ptr<ScrapHeapManager> {
    e.set(this, ScrapHeapManager::iBufferCount, 0);
    e.set(this, ScrapHeapManager::iBufferTotalSize, 0);
    e.set(this, ScrapHeapManager::uiOwningThread, 0);
    e.set(this, ScrapHeapManager::uiLockCount, 0);
    this
}

// Typed from 00aa58b0
/// Frees every buffer of the manager (`FreeAllBuffers`).
pub fn fn_00aa58b0(e: &mut Engine, this: Ptr<ScrapHeapManager>) {
    e.call(0x00aa_5c80, &args![this]);
}

// Typed from 00aa58d0
// Translation incomplete: 00aa58d0 - the compiler's exception frame (FS:[0] chain with the /GS cookie value) is not translated.
/// Allocate and initialize the shared scrap buffer manager.
pub fn fn_00aa58d0(e: &mut Engine) {
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, 0x240u32])
        .ptr::<ScrapHeapManager>();
    let manager = if block.is_null() {
        block
    } else {
        typed_call!(FAMILY, 0x00aa_5860, fn_00aa5860(e, block))
    };
    e.set_global(MANAGER_GLOBAL, manager.addr());
}

// Typed from 00aa5950
/// Release retained buffers and clear the manager singleton.
pub fn fn_00aa5950(e: &mut Engine) {
    let manager: Ptr<ScrapHeapManager> = Ptr::new(e.global(MANAGER_GLOBAL));
    if !manager.is_null() {
        typed_call!(FAMILY, 0x00aa_58b0, fn_00aa58b0(e, manager));
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, manager]);
    }
    e.set_global(MANAGER_GLOBAL, 0u32);
}

// Typed from 00aa59b0
/// Reuse or allocate a committed range of sufficient capacity.
pub fn scrap_heap_manager_request_buffer(
    e: &mut Engine,
    this: Ptr<ScrapHeapManager>,
    size: Ptr,
) -> u32 {
    if e.get(this, ScrapHeapManager::iBufferCount) == 0 {
        let wanted = e.mem.u32(size.addr());
        return typed_call!(FAMILY, 0x00aa_5ec0, fn_00aa5ec0(e, this, wanted));
    }
    lock_buffers(e, this, NAME_REQUEST_BUFFER);
    if e.get(this, ScrapHeapManager::iBufferCount) == 0 {
        let wanted = e.mem.u32(size.addr());
        let buffer = typed_call!(FAMILY, 0x00aa_5ec0, fn_00aa5ec0(e, this, wanted));
        unlock_buffers(e, this);
        return buffer;
    }
    let mut largest_size = 0;
    let mut largest_index = 0;
    let mut index = 0;
    while index < e.get(this, ScrapHeapManager::iBufferCount) {
        let entry = buffer_entry(this, index);
        let committed = e.get(entry, ScrapHeapBuffer::iCommittedSize);
        if committed >= e.mem.u32(size.addr()) {
            e.mem.set_u32(size.addr(), committed);
            let buffer = e.get(entry, ScrapHeapBuffer::pBuffer);
            typed_call!(FAMILY, 0x00aa_5f50, fn_00aa5f50(e, this, index));
            unlock_buffers(e, this);
            return buffer;
        }
        if committed > largest_size {
            largest_size = committed;
            largest_index = index;
        }
        index += 1;
    }
    let buffer = e.get(buffer_entry(this, largest_index), ScrapHeapBuffer::pBuffer);
    typed_call!(FAMILY, 0x00aa_5f50, fn_00aa5f50(e, this, largest_index));
    let wanted = e.mem.u32(size.addr());
    typed_call!(
        FAMILY,
        0x00aa_5e30,
        scrap_heap_manager_expand_buffer(
            e,
            this,
            buffer,
            largest_size,
            wanted.wrapping_sub(largest_size)
        )
    );
    unlock_buffers(e, this);
    buffer
}

// Typed from 00aa5b70
/// Cache the returned buffer when space permits.
pub fn scrap_heap_manager_release_buffer(
    e: &mut Engine,
    this: Ptr<ScrapHeapManager>,
    buffer: u32,
    size: u32,
) {
    if e.get(this, ScrapHeapManager::iBufferCount) >= MAX_BUFFERS {
        typed_call!(
            FAMILY,
            0x00aa_5f30,
            scrap_heap_manager_free_buffer(e, this, buffer, size)
        );
    }
    lock_buffers(e, this, NAME_RELEASE_BUFFER);
    let count = e.get(this, ScrapHeapManager::iBufferCount);
    if count >= MAX_BUFFERS {
        typed_call!(
            FAMILY,
            0x00aa_5f30,
            scrap_heap_manager_free_buffer(e, this, buffer, size)
        );
    } else {
        let entry = buffer_entry(this, count);
        e.set(entry, ScrapHeapBuffer::pBuffer, buffer);
        e.set(entry, ScrapHeapBuffer::iCommittedSize, size);
        e.set(this, ScrapHeapManager::iBufferCount, count.wrapping_add(1));
        let total = e.get(this, ScrapHeapManager::iBufferTotalSize);
        e.set(
            this,
            ScrapHeapManager::iBufferTotalSize,
            total.wrapping_add(size),
        );
    }
    unlock_buffers(e, this);
}

// Typed from 00aa5c80
/// Release all cached ranges while holding the manager lock.
pub fn scrap_heap_manager_free_all_buffers(e: &mut Engine, this: Ptr<ScrapHeapManager>) {
    if e.get(this, ScrapHeapManager::iBufferCount) == 0 {
        return;
    }
    lock_buffers(e, this, NAME_FREE_ALL_BUFFERS);
    let mut index = 0;
    while index < e.get(this, ScrapHeapManager::iBufferCount) {
        let entry = buffer_entry(this, index);
        let buffer = e.get(entry, ScrapHeapBuffer::pBuffer);
        let size = e.get(entry, ScrapHeapBuffer::iCommittedSize);
        typed_call!(
            FAMILY,
            0x00aa_5f30,
            scrap_heap_manager_free_buffer(e, this, buffer, size)
        );
        index += 1;
    }
    e.set(this, ScrapHeapManager::iBufferCount, 0);
    e.set(this, ScrapHeapManager::iBufferTotalSize, 0);
    unlock_buffers(e, this);
}

// Typed from 00aa5d40
/// Evict the newest buffers first to meet the byte target.
pub fn scrap_heap_manager_free_buffers(
    e: &mut Engine,
    this: Ptr<ScrapHeapManager>,
    wanted: u32,
) -> u32 {
    if e.get(this, ScrapHeapManager::iBufferCount) == 0 {
        return 0;
    }
    lock_buffers(e, this, NAME_FREE_BUFFERS);
    let mut freed = 0u32;
    while e.get(this, ScrapHeapManager::iBufferCount) != 0 && freed < wanted {
        let last = e.get(this, ScrapHeapManager::iBufferCount).wrapping_sub(1);
        let entry = buffer_entry(this, last);
        let buffer = e.get(entry, ScrapHeapBuffer::pBuffer);
        let size = e.get(entry, ScrapHeapBuffer::iCommittedSize);
        freed = freed.wrapping_add(size);
        typed_call!(
            FAMILY,
            0x00aa_5f30,
            scrap_heap_manager_free_buffer(e, this, buffer, size)
        );
        let count = e.get(this, ScrapHeapManager::iBufferCount);
        e.set(this, ScrapHeapManager::iBufferCount, count.wrapping_sub(1));
    }
    let total = e.get(this, ScrapHeapManager::iBufferTotalSize);
    e.set(
        this,
        ScrapHeapManager::iBufferTotalSize,
        total.wrapping_sub(freed),
    );
    unlock_buffers(e, this);
    freed
}

/// Runs `VirtualAlloc(address, size, MEM_COMMIT, PAGE_READWRITE)` until it
/// succeeds; after each failure calls `00866a90` (which may free memory)
/// with the retry count and takes its result as the new count.
fn commit_until_success(e: &mut Engine, address: u32, size: u32) {
    let mut retries = 0u32;
    e.with_stack(4, |e, flag| loop {
        let committed = e
            .call(
                VIRTUAL_ALLOC,
                &args![address, size, MEM_COMMIT, PAGE_READWRITE],
            )
            .u32();
        if committed != 0 {
            break;
        }
        e.mem.set_u8(flag.addr(), 1);
        retries = e
            .call(COMMIT_FAILED, &args![MEMORY_MANAGER, 0u32, retries, flag])
            .u32();
    });
}

// Typed from 00aa5e30
/// Extend the committed prefix of a reserved buffer.
pub fn scrap_heap_manager_expand_buffer(
    e: &mut Engine,
    _this: Ptr<ScrapHeapManager>,
    base: u32,
    size: u32,
    extra: u32,
) {
    commit_until_success(e, base.wrapping_add(size), extra);
}

// Typed from 00aa5e90
/// Decommit a suffix of the buffer's active range.
pub fn scrap_heap_manager_decommit_tail(
    e: &mut Engine,
    _this: Ptr<ScrapHeapManager>,
    base: u32,
    size: u32,
    amount: u32,
) {
    let tail = base.wrapping_add(size).wrapping_sub(amount);
    e.call(VIRTUAL_FREE, &args![tail, amount, MEM_DECOMMIT]);
}

// Typed from 00aa5ec0
/// Reserve 8 MiB and commit the requested initial portion.
pub fn fn_00aa5ec0(e: &mut Engine, _this: Ptr<ScrapHeapManager>, size: u32) -> u32 {
    let base = e
        .call(
            VIRTUAL_ALLOC,
            &args![0u32, RESERVED_BYTES, MEM_RESERVE, PAGE_READWRITE],
        )
        .u32();
    commit_until_success(e, base, size);
    base
}

// Typed from 00aa5f30
/// Release the reservation using only its base pointer.
pub fn scrap_heap_manager_free_buffer(
    e: &mut Engine,
    _this: Ptr<ScrapHeapManager>,
    buffer: u32,
    _unused_1: u32,
) {
    e.call(VIRTUAL_FREE, &args![buffer, 0u32, MEM_RELEASE]);
}

// Typed from 00aa5f50
/// Remove a cached buffer and deduct its size from the total.
pub fn fn_00aa5f50(e: &mut Engine, this: Ptr<ScrapHeapManager>, index: u32) {
    let count = e.get(this, ScrapHeapManager::iBufferCount).wrapping_sub(1);
    e.set(this, ScrapHeapManager::iBufferCount, count);
    let entry = buffer_entry(this, index);
    let total = e.get(this, ScrapHeapManager::iBufferTotalSize);
    let size = e.get(entry, ScrapHeapBuffer::iCommittedSize);
    e.set(
        this,
        ScrapHeapManager::iBufferTotalSize,
        total.wrapping_sub(size),
    );
    if index < count {
        let last = buffer_entry(this, count);
        let last_buffer = e.get(last, ScrapHeapBuffer::pBuffer);
        let last_size = e.get(last, ScrapHeapBuffer::iCommittedSize);
        e.set(entry, ScrapHeapBuffer::pBuffer, last_buffer);
        e.set(entry, ScrapHeapBuffer::iCommittedSize, last_size);
    }
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00aa_53f0,
            scrap_heap_scrap_heap(Ptr<ScrapHeap>) -> Ptr<ScrapHeap>
        ),
        entry!(
            0x00aa_5410,
            fn_00aa5410(Ptr<ScrapHeap>, u32) -> Ptr<ScrapHeap>
        ),
        entry!(0x00aa_5460, fn_00aa5460(Ptr<ScrapHeap>)),
        entry!(
            0x00aa_54a0,
            scrap_heap_allocate(Ptr<ScrapHeap>, u32, u32) -> u32
        ),
        entry!(
            0x00aa_55e0,
            fn_00aa55e0(Ptr<ScrapHeap>, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00aa_5610, scrap_heap_deallocate(Ptr<ScrapHeap>, u32)),
        entry!(0x00aa_5710, fn_00aa5710(Ptr<ScrapHeap>, u32) -> u32),
        entry!(0x00aa_5740, fn_00aa5740(Ptr<ScrapHeap>, u32)),
        entry!(0x00aa_5770, fn_00aa5770(Ptr<ScrapHeap>)),
        entry!(0x00aa_57b0, scrap_heap_init(Ptr<ScrapHeap>, u32)),
        entry!(0x00aa_5800, fn_00aa5800(Ptr<ScrapHeap>) -> i32),
        entry!(
            0x00aa_5860,
            fn_00aa5860(Ptr<ScrapHeapManager>) -> Ptr<ScrapHeapManager>
        ),
        entry!(0x00aa_58b0, fn_00aa58b0(Ptr<ScrapHeapManager>)),
        entry!(0x00aa_58d0, fn_00aa58d0()),
        entry!(0x00aa_5950, fn_00aa5950()),
        entry!(
            0x00aa_59b0,
            scrap_heap_manager_request_buffer(Ptr<ScrapHeapManager>, Ptr) -> u32
        ),
        entry!(
            0x00aa_5b70,
            scrap_heap_manager_release_buffer(Ptr<ScrapHeapManager>, u32, u32)
        ),
        entry!(
            0x00aa_5c80,
            scrap_heap_manager_free_all_buffers(Ptr<ScrapHeapManager>)
        ),
        entry!(
            0x00aa_5d40,
            scrap_heap_manager_free_buffers(Ptr<ScrapHeapManager>, u32) -> u32
        ),
        entry!(
            0x00aa_5e30,
            scrap_heap_manager_expand_buffer(Ptr<ScrapHeapManager>, u32, u32, u32)
        ),
        entry!(
            0x00aa_5e90,
            scrap_heap_manager_decommit_tail(Ptr<ScrapHeapManager>, u32, u32, u32)
        ),
        entry!(0x00aa_5ec0, fn_00aa5ec0(Ptr<ScrapHeapManager>, u32) -> u32),
        entry!(
            0x00aa_5f30,
            scrap_heap_manager_free_buffer(Ptr<ScrapHeapManager>, u32, u32)
        ),
        entry!(0x00aa_5f50, fn_00aa5f50(Ptr<ScrapHeapManager>, u32)),
    ]
}
