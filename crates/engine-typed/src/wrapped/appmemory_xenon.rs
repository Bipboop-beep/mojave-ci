use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};
/// `"Default Heap"`, `"Static Heap"`, `"File Heap"`.
const DEFAULT_HEAP_NAME: u32 = 0x0108_24fc;
const STATIC_HEAP_NAME: u32 = 0x0108_24f0;
const FILE_HEAP_NAME: u32 = 0x0108_24e4;

/// `new` of `size` bytes, then `construct` on it unless it is null (the
/// result, or 0).
fn new_then(e: &mut Engine, size: u32, construct: impl FnOnce(&mut Engine, u32) -> u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .into_ret()
    .u32();
    if block == 0 {
        0
    } else {
        construct(e, block)
    }
}

// Typed from 00866e00
/// `MemoryManager::SpecifyMemoryLayout`: makes the default, static and file heaps and gives each its contexts.
pub fn memory_manager_specify_memory_layout(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(at + 0xc),
            crate::word_as(0u32),
            crate::word_as(0x108u32)
        )
    );
    e.mem.set_u16(at + 2, 3);
    let count = e.mem.u16(at + 2) as u32;
    // `MUL` by 4; `SETO`/`NEG`/`OR` make an overflowing size all ones.
    let size = count.saturating_mul(4);
    let heaps = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .into_ret()
    .u32();
    e.mem.set_u32(at + 8, heaps);

    let default_heap = new_then(e, 0x20f4, |e, block| {
        typed_call!(
            crate::bs_core::FAMILY,
            0x00aa_78a0,
            crate::bs_core::memory_heap::memory_heap_construct(
                e,
                crate::word_as(block),
                crate::word_as(0x0c80_0000u32),
                crate::word_as(0x0550_0000u32),
                crate::word_as(DEFAULT_HEAP_NAME),
                crate::word_as(0u32)
            )
        )
        .addr()
    });
    let heaps = e.mem.u32(at + 8);
    e.mem.set_u32(heaps, default_heap);
    let heaps = e.mem.u32(at + 8);
    let first = e.mem.u32(heaps);
    e.mem.set_u32(at + 0x110, first);

    let static_heap = new_then(e, 0x40, |e, block| {
        typed_call!(
            crate::bs_core::FAMILY,
            0x00aa_7400,
            crate::bs_core::pool_table::fn_00aa7400(
                e,
                crate::word_as(block),
                crate::word_as(0x0018_3800u32),
                crate::word_as(STATIC_HEAP_NAME)
            )
        )
        .addr()
    });
    let heaps = e.mem.u32(at + 8);
    e.mem.set_u32(heaps + 4, static_heap);
    for slot in [0xc, 0x30, 0x18] {
        let heaps = e.mem.u32(at + 8);
        let second = e.mem.u32(heaps + 4);
        e.mem.set_u32(at + slot, second);
    }

    let file_heap = new_then(e, 0x20f4, |e, block| {
        typed_call!(
            crate::bs_core::FAMILY,
            0x00aa_78a0,
            crate::bs_core::memory_heap::memory_heap_construct(
                e,
                crate::word_as(block),
                crate::word_as(0x0400_0000u32),
                crate::word_as(0x0020_0000u32),
                crate::word_as(FILE_HEAP_NAME),
                crate::word_as(0u32)
            )
        )
        .addr()
    });
    let heaps = e.mem.u32(at + 8);
    e.mem.set_u32(heaps + 8, file_heap);
    let heaps = e.mem.u32(at + 8);
    let third = e.mem.u32(heaps + 8);
    e.mem.set_u32(at + 0x68, third);
    e.mem.set_u16(at + 4, 0);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0086_6e00,
        memory_manager_specify_memory_layout(Ptr)
    )]
}
