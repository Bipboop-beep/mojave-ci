//! `operator delete` and the getter of the `MemoryManager` singleton it frees through. The
//! translations reach the getter with a plain call, so neither native calls it by address.

use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The `MemoryManager` singleton (`011f6238`).
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// `MemoryManager::Deallocate` (`00aa4060`, `thiscall`, the block; Xbox PDB): the platform layer's heap
/// in its place, and overridable (the heap replacer), so always called by address.
const DEALLOCATE: u32 = 0x00aa_4060;

// Typed from 00401020
/// `cdecl()`: answers the `MemoryManager` singleton's address; reads nothing.
pub fn memory_manager(_e: &mut Engine) -> Ptr {
    Ptr::new(MEMORY_MANAGER)
}

// Typed from 00401030
/// `operator delete` (`cdecl(block)`): the `MemoryManager`'s `Deallocate` with the block, null
/// included (the deallocation decides what a null block does). The getter the exe calls first
/// (`00401020`) does nothing but answer the singleton's address, so this uses that address without
/// the call, as the native `operator new` (`crt_a::operator_new`) does.
pub fn operator_delete(e: &mut Engine, block: Ptr) {
    let manager = Ptr::<()>::new(MEMORY_MANAGER);
    e.call(DEALLOCATE, &args![manager, block]);
}

pub(crate) enum Storage {
    Operator,
    Manager,
    Sized(u32),
}

pub(crate) fn release_after_destruction(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
    storage: Storage,
) -> Ptr {
    const FREE_STORAGE: u32 = 1;
    if flags & FREE_STORAGE != 0 {
        match storage {
            Storage::Operator => typed_call!(super::FAMILY, 0x0040_1030, operator_delete(e, this)),
            Storage::Manager => {
                e.call(DEALLOCATE, &args![MEMORY_MANAGER, this]);
            }
            Storage::Sized(bytes) => typed_call!(
                crate::crt::FAMILY,
                0x00aa_1460,
                crate::crt::ni_file::free_sized(e, this.addr(), bytes)
            ),
        }
    }
    this
}
