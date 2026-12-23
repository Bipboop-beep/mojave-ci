use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The pools `00866770` specifies, in call order: block size, limit in bytes,
/// address of the name string (`"Pool 596"` ... `"Pool 12"`).
const POOLS: [(u32, u32, u32); 37] = [
    (0x8, 0x60_0000, 0x0108_24dc),
    (0xc, 0x50_0000, 0x0108_24d4),
    (0x10, 0x40_0000, 0x0108_24cc),
    (0x14, 0x40_0000, 0x0108_24c4),
    (0x18, 0x80_0000, 0x0108_24bc),
    (0x1c, 0x40_0000, 0x0108_24b4),
    (0x20, 0x80_0000, 0x0108_24ac),
    (0x24, 0x30_0000, 0x0108_24a4),
    (0x28, 0x20_0000, 0x0108_249c),
    (0x2c, 0x40_0000, 0x0108_2494),
    (0x30, 0x20_0000, 0x0108_248c),
    (0x34, 0x30_0000, 0x0108_2484),
    (0x38, 0x10_0000, 0x0108_247c),
    (0x40, 0x20_0000, 0x0108_2474),
    (0x48, 0xd0_0000, 0x0108_246c),
    (0x4c, 0x10_0000, 0x0108_2464),
    (0x50, 0x30_0000, 0x0108_245c),
    (0x5c, 0x20_0000, 0x0108_2454),
    (0x60, 0xf0_0000, 0x0108_244c),
    (0x64, 0x10_0000, 0x0108_2440),
    (0x68, 0x40_0000, 0x0108_2434),
    (0x78, 0x40_0000, 0x0108_2428),
    (0x80, 0x10_0000, 0x0108_241c),
    (0xa0, 0x20_0000, 0x0108_2410),
    (0xc0, 0x20_0000, 0x0108_2404),
    (0xc8, 0x30_0000, 0x0108_23f8),
    (0xd0, 0x30_0000, 0x0108_23ec),
    (0xf0, 0x30_0000, 0x0108_23e0),
    (0x100, 0x10_0000, 0x0108_23d4),
    (0x110, 0x20_0000, 0x0108_23c8),
    (0x120, 0x30_0000, 0x0108_23bc),
    (0x190, 0x10_0000, 0x0108_23b0),
    (0x1c0, 0x10_0000, 0x0108_23a4),
    (0x1e0, 0x40_0000, 0x0108_2398),
    (0x1fc, 0x40_0000, 0x0108_238c),
    (0x240, 0x20_0000, 0x0108_2380),
    (0x254, 0x10_0000, 0x0108_2374),
];
/// The scrap heap manager singleton (`ScrapHeapManager::Instance`).
const SCRAP_HEAP_MANAGER: u32 = 0x011f_63b4;
/// Size of a `ScrapHeapManager` (`00aa5860` constructs it in place).
const SCRAP_HEAP_MANAGER_SIZE: u32 = 0x240;

// Typed from 00866770
/// `MemoryManager::SpecifyPools`: registers each entry of [`POOLS`] with the pool allocator.
pub fn memory_manager_specify_pools(e: &mut Engine, this: Ptr) {
    for (block_size, limit, name) in POOLS {
        typed_call!(
            crate::bs_core::FAMILY,
            0x00aa_3cc0,
            crate::bs_core::memorymanager::fn_00aa3cc0(
                e,
                crate::word_as(this),
                crate::word_as(block_size),
                crate::word_as(limit),
                crate::word_as(name)
            )
        );
    }
}

// Typed from 00866d10
/// `ScrapHeapManager::Instance`: the one manager, built on the first call.
pub fn scrap_heap_manager_instance(e: &mut Engine) -> Ptr {
    if e.global::<u32>(SCRAP_HEAP_MANAGER) == 0 {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(SCRAP_HEAP_MANAGER_SIZE))
        )
        .into_ret()
        .u32();
        let manager = if block != 0 {
            typed_call!(
                crate::bs_core::FAMILY,
                0x00aa_5860,
                crate::bs_core::scrapheap::fn_00aa5860(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        e.set_global(SCRAP_HEAP_MANAGER, manager);
    }
    Ptr::new(e.global::<u32>(SCRAP_HEAP_MANAGER))
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0086_6770, memory_manager_specify_pools(Ptr)),
        entry!(0x0086_6d10, scrap_heap_manager_instance() -> Ptr),
    ]
}
