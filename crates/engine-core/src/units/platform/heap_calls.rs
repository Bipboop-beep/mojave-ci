//! Guest blocks owned by the memory manager, COM and Windows heaps.

use super::KernelObject;
use crate::prelude::*;

/// The `MemoryManager` singleton (`011f6238`); [`get_memory_manager`]
/// returns its address.
pub const MEMORY_MANAGER: u32 = 0x011f_6238;

// Translated from 00401020 (decompiled, FalloutNV.exe 1.4.0.525)
/// Returns the address of the `MemoryManager` singleton.
pub fn get_memory_manager(_e: &mut Engine) -> Ptr {
    Ptr::new(MEMORY_MANAGER)
}

// Translated from 00401030 (decompiled, FalloutNV.exe 1.4.0.525)
/// `operator delete`: frees through the `MemoryManager`.
pub fn operator_delete(e: &mut Engine, block: Ptr) {
    let mm: Ptr = get_memory_manager(e);
    e.call(0x00aa_4060, &args![mm, block]);
}

// Platform: replaces 00aa3e40 (MemoryManager::Allocate (Xbox PDB), FalloutNV.exe 1.4.0.525)
/// Allocates from [`crate::Mem`]'s heap instead of the game's pools. The exe's allocator is the
/// one function that acts on the thread's allocation context (the TLS word at +0x2b4): 00aa3ec2
/// reads it and 00aa3f5c uses it to pick the heap from the manager's +0xc table. With one heap
/// here the word picks nothing, so this does not read it; every function that sets it still does.
/// Blocks are 8-byte aligned and zero-filled. With no pools, every block is one the game's
/// manager would hand out from the CRT heap (its `00aa4290` is `_malloc`), so it is a CRT
/// block for `_msize` and `realloc` (`MemoryManager`'s reallocation `00aa4150` sends a block
/// no pool knows to `realloc`).
pub fn memory_manager_allocate(e: &mut Engine, _this: Ptr, size: u32) -> Ptr {
    if e.mem.block_check_on() {
        e.mem.note_path(&e.call_stack);
    }
    Ptr::new(e.mem.alloc_asked(size))
}

// Platform: replaces 00aa4060 (MemoryManager::Deallocate (Xbox PDB), FalloutNV.exe 1.4.0.525)
/// Frees a block from [`memory_manager_allocate`]; null does nothing.
pub fn memory_manager_deallocate(e: &mut Engine, _this: Ptr, block: Ptr) {
    if let (Some(hook), true) = (e.free_hook, block.addr() != 0) {
        hook(e, block.addr());
    }
    if e.mem.block_check_on() {
        e.mem.note_path(&e.call_stack);
    }
    e.mem.free_asked(block.addr());
}

// Platform: replaces OLE32.DLL CoTaskMemAlloc (import)
/// A block of `size` bytes from the platform's heap (COM's task allocator); 0 when it cannot
/// be had. A size of 0 still gives a block, as the task allocator does.
pub(super) fn co_task_mem_alloc(e: &mut Engine, size: u32) -> u32 {
    e.mem.alloc(size.max(1))
}

// Platform: replaces OLE32.DLL CoTaskMemFree (import)
/// Frees a block from [`co_task_mem_alloc`]; null is allowed.
pub(super) fn co_task_mem_free(e: &mut Engine, block: Ptr) {
    e.mem.free(block.addr());
}

// Platform: replaces KERNEL32.DLL HeapCreate (import)
/// `HeapCreate(options, initial, maximum)` for a growable heap (`maximum` 0, options 0 or
/// `HEAP_NO_SERIALIZE` 1), as the CRT's `_heap_init` makes `_crtheap`: a handle (Windows
/// answers a nonzero heap handle for these arguments). Only the handle: the CRT's allocations
/// are the engine's heap (`malloc`, `free`, `__calloc_crt` are platform; [`heap_alloc`] hands
/// out the same blocks); the other heap calls on it are not provided (they stop the run). Other options or a fixed
/// size are not provided.
pub(super) fn heap_create(e: &mut Engine, options: u32, _initial: u32, maximum: u32) -> u32 {
    assert!(
        options <= 1 && maximum == 0,
        "HeapCreate({options:#x}, maximum {maximum:#x}) is not provided"
    );
    e.kernel.insert(KernelObject::Heap)
}

// Platform: replaces KERNEL32.DLL HeapAlloc (import)
/// `HeapAlloc(heap, flags, size)` on the CRT's heap (`_crtheap`, from [`heap_create`]), as the
/// exe's `malloc` body (`00ecd1c7`) asks it with `__active_heap` 1: a block of the platform
/// allocator, the same one `malloc` and `free` use, so `free` and `_msize` take it
/// (`crate::units::crt`). `HEAP_ZERO_MEMORY` (8) clears it. Another heap or other flags are not
/// provided.
pub(super) fn heap_alloc(e: &mut Engine, heap: u32, flags: u32, size: u32) -> u32 {
    assert!(
        matches!(e.kernel.object(heap), Some(KernelObject::Heap)) && flags & !8 == 0,
        "HeapAlloc(heap {heap:#x}, flags {flags:#x}) is not provided"
    );
    let block = crate::units::crt::allocation::crt_alloc(e, size);
    if flags & 8 != 0 {
        e.mem.write(block, &vec![0u8; size as usize]);
    }
    block
}

#[cfg(test)]
mod tests;
