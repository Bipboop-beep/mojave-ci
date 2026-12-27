//! Allocate, measure, resize and release guest CRT blocks. The translated malloc body
//! selects a heap and retries through the new handler.

use super::{ERRNO, FF_MSGBANNER, FREE_CRT, LOCKS_READY, MALLOC_BODY, NMSG_WRITE};
use crate::prelude::*;

#[cfg(test)]
mod tests;

/// A block from the platform allocator for the CRT's heap, its asked-for size kept for `_msize`
/// (`HeapSize` answers the size `HeapAlloc` was asked for; 0 is asked as 1, as the exe's
/// `malloc` body does on the system heap).
pub(crate) fn crt_alloc(e: &mut Engine, n: u32) -> u32 {
    e.mem.alloc_asked(n)
}

// Platform: replaces 00ed0cdf (malloc, LIBCMT)
pub fn malloc(e: &mut Engine, n: u32) -> Ptr {
    Ptr::new(crt_alloc(e, n))
}

// Platform: replaces 00ecd291 (free, LIBCMT)
pub fn free(e: &mut Engine, p: Ptr) {
    if let (Some(hook), true) = (e.free_hook, p.addr() != 0) {
        hook(e, p.addr());
    }
    e.mem.free_asked(p.addr())
}

// Platform: replaces 00ed0d24 (__calloc_crt, LIBCMT)
pub fn calloc_crt(e: &mut Engine, count: u32, size: u32) -> Ptr {
    Ptr::new(crt_alloc(e, count.saturating_mul(size)))
}

/// `_callnewh` (`00ede20b`, the call at 00ecd137 in the exe's `realloc`).
const CALLNEWH: u32 = CALL_NEW_HANDLER;

// Platform: replaces 00eccf5d (realloc, LIBCMT)
/// `realloc(block, size)` on the platform allocator, with the exe's observable edges (read from
/// 00eccf5d): a null block is `malloc(size)`; size 0 frees the block and answers null; a size
/// above 0xFFFFFFE0 calls the new handler (`__callnewh(size)`), sets `errno` `ENOMEM` (0xc) and
/// answers null, the block kept. Otherwise a block of the new size holds the old one's bytes up
/// to the smaller size and replaces it (the system heap's `HeapReAlloc`, the path the exe takes
/// with `__active_heap` 1; the allocator never fails, so the exe's retry through `_newmode` and
/// `__callnewh` and its `errno` from `GetLastError` are not reached). A block the CRT's heap did
/// not hand out is not provided.
pub fn realloc(e: &mut Engine, block: Ptr, size: u32) -> Ptr {
    if block.is_null() {
        return e.call(MALLOC_BODY, &[size]).ptr();
    }
    if size == 0 {
        e.call(FREE_CRT, &args![block]);
        return Ptr::new(0);
    }
    if size > 0xffff_ffe0 {
        e.call(CALLNEWH, &[size]);
        let slot = e.call(ERRNO, &[]).ptr::<()>();
        e.mem.set_u32(slot.addr(), 0xc);
        return Ptr::new(0);
    }
    let Some(old) = e.mem.asked_size(block.addr()) else {
        panic!(
            "realloc of {:08x}, which the CRT's heap did not hand out: not provided",
            block.addr()
        );
    };
    let new = crt_alloc(e, size);
    let bytes = e.mem.bytes(block.addr(), old.min(size));
    e.mem.write(new, &bytes);
    self::free(e, block);
    Ptr::new(new)
}

// Platform: replaces 00ecd31f (_msize, LIBCMT)
/// `_msize(block)` on the platform allocator, with the exe's edges (read from 00ecd31f): a null
/// block sets `errno` `EINVAL` (0x16), calls the invalid-parameter handler (five zeros) and
/// answers -1; otherwise the block's size as `HeapSize` gives it on the system heap (the path
/// the exe takes with `__active_heap` 1): the size it was asked for. A block the CRT's heap did
/// not hand out is not provided.
pub fn msize(e: &mut Engine, block: Ptr) -> u32 {
    if block.is_null() {
        let slot = e.call(ERRNO, &[]).ptr::<()>();
        e.mem.set_u32(slot.addr(), 0x16);
        e.call(0x00ec_7c30, &[0, 0, 0, 0, 0]);
        return 0xffff_ffff;
    }
    match e.mem.asked_size(block.addr()) {
        Some(size) => size,
        None => panic!(
            "_msize of {:08x}, which the CRT's heap did not hand out: not provided",
            block.addr()
        ),
    }
}

/// `HeapAlloc` (import slot).
const IMPORT_HEAP_ALLOC: u32 = 0x00fd_f1a0;
/// `__active_heap` (1 the system heap, 3 the small-block heap) and
/// `_newmode`.
const ACTIVE_HEAP: u32 = 0x0127_0948;
const NEW_MODE: u32 = 0x0127_0730;
/// `__sbh_alloc_block`-style small-block allocation (`00ecd178`, cdecl:
/// size) and `_callnewh` (`00ede20b`, cdecl: size).
const SMALL_BLOCK_ALLOC: u32 = 0x00ec_d178;
const CALL_NEW_HANDLER: u32 = 0x00ed_e20b;

// Translated from 00ecd1c7 (decompiled, FalloutNV.exe 1.4.0.525)
/// The body of `_malloc` (engine map; cdecl: size). Above 0xFFFFFFE0 bytes
/// it calls the new handler, sets `ENOMEM` and returns 0. Otherwise, with
/// the CRT heap (`_crtheap`; none: banner, message 0x1E, exit 0xFF): from
/// the system heap (`HeapAlloc`, at least one byte) when `__active_heap` is
/// 1; else the small-block heap first when it is 3, then the system heap
/// with the size rounded up to 16. A failure retries while `_newmode` is
/// set and the new handler succeeds; otherwise `ENOMEM` and 0.
pub fn malloc_body(e: &mut Engine, size: u32) -> u32 {
    if size > 0xffff_ffe0 {
        e.call(CALL_NEW_HANDLER, &[size]);
        let slot = e.call(ERRNO, &[]).ptr::<()>();
        e.mem.set_u32(slot.addr(), 0xc);
        return 0;
    }
    let mut request = size;
    loop {
        if e.mem.u32(LOCKS_READY) == 0 {
            e.call(FF_MSGBANNER, &[]);
            e.call(NMSG_WRITE, &[0x1e]);
            e.call(0x00ec_cca9, &[0xff]);
        }
        let mode = e.mem.u32(ACTIVE_HEAP);
        let mut block = 0;
        let mut allocated = false;
        if mode == 1 {
            let bytes = if request != 0 { request } else { 1 };
            let heap = e.mem.u32(LOCKS_READY);
            block = e.call(IMPORT_HEAP_ALLOC, &[heap, 0, bytes]).u32();
            allocated = true;
        } else if mode == 3 {
            block = e.call(SMALL_BLOCK_ALLOC, &[request]).u32();
            allocated = block != 0;
        }
        if !allocated {
            if request == 0 {
                request = 1;
            }
            request = request.wrapping_add(0xf) & 0xffff_fff0;
            let heap = e.mem.u32(LOCKS_READY);
            block = e.call(IMPORT_HEAP_ALLOC, &[heap, 0, request]).u32();
        }
        if block != 0 {
            return block;
        }
        if e.mem.u32(NEW_MODE) == 0 {
            let slot = e.call(ERRNO, &[]).ptr::<()>();
            e.mem.set_u32(slot.addr(), 0xc);
        } else if e.call(CALL_NEW_HANDLER, &[size]).u32() != 0 {
            request = size;
            continue;
        }
        let slot = e.call(ERRNO, &[]).ptr::<()>();
        e.mem.set_u32(slot.addr(), 0xc);
        return 0;
    }
}

// Translated from 00ec8e14 (decompiled, FalloutNV.exe 1.4.0.525)
/// `__freea` (engine map; cdecl: buffer): frees a non-null `_malloca`
/// buffer whose marker (8 bytes before it) is 0xDDDD (a heap block); a
/// stack block (0xCCCC) is left alone.
pub fn freea(e: &mut Engine, buffer: u32) {
    if buffer != 0 {
        let block = buffer.wrapping_sub(8);
        if e.mem.u32(block) == 0xdddd {
            e.call(FREE_CRT, &args![Ptr::<()>::new(block)]);
        }
    }
}
