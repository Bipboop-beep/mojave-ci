//! Native implementations for `unplaced-b-016` (37 functions): `AbstractHeap` free-list
//! bookkeeping, FaceGen string vector and file utilities, wildcard matching, Win32 file I/O
//! wrappers, SpeedTree tree construction/teardown, and shader pass/constant-map setup.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

use crate::facegen::sdk_files::StringArg;
use crate::speedtree::speedtreert::speedtree_try;

use super::FAMILY;

// ---------------------------------------------------------------------------
// AbstractHeap free lists and walkers (00aa9d00..00aaa660)
// ---------------------------------------------------------------------------

const HEAP_DEFAULT_ALIGNMENT: u32 = 0x8;
const HEAP_BLOCK_TAIL: u32 = 0x3c;
const HEAP_NUM_FREE_BLOCKS: u32 = 0x40;
const HEAP_SMALL_FREE_LISTS: u32 = 0x44;
const HEAP_LARGE_FREE_LIST: u32 = 0x2048;
const HEAP_SUB_BUCKETS: u32 = 0x2058;
const HEAP_CRITICAL_SECTION: u32 = 0x20d8;
const SMALL_FREE_LIST_COUNT: i32 = 0x400;
const SUB_BUCKET_COUNT: i32 = 16;
const SUB_BUCKET_MAX_SIZE: i32 = 0x1000;

const BLOCK_SIZE_FLAGS: u32 = 0x4;
const BLOCK_FREE_PREVIOUS: u32 = 0x8;
const BLOCK_FREE_NEXT: u32 = 0xc;
const BLOCK_SIZE_MASK: u32 = 0x0fff_ffff;
const BLOCK_FREE: u32 = 0x4000_0000;
const LIST_LAST: u32 = 0x4;
const STREAM_WRITE_SLOT: u32 = 8;

const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

fn heap_block_size(e: &Engine, block: u32) -> u32 {
    e.mem.u32(block + BLOCK_SIZE_FLAGS) & BLOCK_SIZE_MASK
}

fn heap_free_list_for(e: &Engine, heap: u32, size: u32) -> u32 {
    let alignment = e.mem.u32(heap + HEAP_DEFAULT_ALIGNMENT);
    let index = (size / alignment).wrapping_sub(1) as i32;
    if index >= SMALL_FREE_LIST_COUNT {
        heap + HEAP_LARGE_FREE_LIST
    } else {
        heap.wrapping_add(HEAP_SMALL_FREE_LISTS)
            .wrapping_add((index as u32).wrapping_mul(8))
    }
}

fn heap_sub_bucket_for(e: &Engine, heap: u32, size: i32) -> i32 {
    if size > SUB_BUCKET_MAX_SIZE {
        -1
    } else {
        let alignment = e.mem.u32(heap + HEAP_DEFAULT_ALIGNMENT) as i32;
        (size / alignment).wrapping_sub(1) / 64
    }
}

fn heap_enter(e: &mut Engine, heap: u32) {
    e.call(
        ENTER_CRITICAL_SECTION,
        &args![heap.wrapping_add(HEAP_CRITICAL_SECTION)],
    );
}

fn heap_leave(e: &mut Engine, heap: u32) {
    e.call(
        LEAVE_CRITICAL_SECTION,
        &args![heap.wrapping_add(HEAP_CRITICAL_SECTION)],
    );
}

// Typed from 00aa9d00
/// No-op `AbstractHeap` stub taking `this`.
pub fn fn_00aa9d00(_e: &mut Engine, _this: u32) {}

// Typed from 00aa9d10
/// No-op virtual stub on `AbstractHeap` and `MemoryHeap`.
pub fn fn_00aa9d10(_e: &mut Engine, _this: u32) {}

// Typed from 00aa9d20
/// No-op `AbstractHeap` stub discarding one stack argument.
pub fn fn_00aa9d20(_e: &mut Engine, _this: u32, _unused_1: u32) {}

// Typed from 00aa9d30
/// Marks a heap block free, appends it to its size free list, and increments heap free counters.
pub fn fn_00aa9d30(e: &mut Engine, this: Ptr, block: Ptr) {
    let (heap, block_addr) = (this.addr(), block.addr());
    e.mem.set_u32(block_addr + BLOCK_FREE_NEXT, 0);
    e.mem.set_u32(block_addr + BLOCK_FREE_PREVIOUS, 0);
    let flags = e.mem.u32(block_addr + BLOCK_SIZE_FLAGS);
    e.mem
        .set_u32(block_addr + BLOCK_SIZE_FLAGS, flags | BLOCK_FREE);
    let size = heap_block_size(e, block_addr);
    let list = heap_free_list_for(e, heap, size);
    let last = e.mem.u32(list + LIST_LAST);
    if last != 0 {
        e.mem.set_u32(block_addr + BLOCK_FREE_PREVIOUS, last);
        let next = e.mem.u32(last + BLOCK_FREE_NEXT);
        e.mem.set_u32(block_addr + BLOCK_FREE_NEXT, next);
        if next != 0 {
            e.mem.set_u32(next + BLOCK_FREE_PREVIOUS, block_addr);
        }
        e.mem.set_u32(last + BLOCK_FREE_NEXT, block_addr);
        e.mem.set_u32(list + LIST_LAST, block_addr);
    } else {
        e.mem.set_u32(list, block_addr);
        e.mem.set_u32(list + LIST_LAST, block_addr);
    }
    let count = e.mem.u32(heap + HEAP_NUM_FREE_BLOCKS).wrapping_add(1);
    e.mem.set_u32(heap + HEAP_NUM_FREE_BLOCKS, count);
    let size = heap_block_size(e, block_addr) as i32;
    typed_call!(FAMILY, 0x00aa_9ef0, fn_00aa9ef0(e, this, size));
}

// Typed from 00aa9ef0
/// Increments the free-block sub-bucket counter for `size` when `size <= 0x1000`.
pub fn fn_00aa9ef0(e: &mut Engine, this: Ptr, size: i32) {
    let bucket = heap_sub_bucket_for(e, this.addr(), size);
    if bucket != -1 {
        let at = this
            .addr()
            .wrapping_add(HEAP_SUB_BUCKETS)
            .wrapping_add((bucket as u32).wrapping_mul(8));
        let count = e.mem.u32(at).wrapping_add(1);
        e.mem.set_u32(at, count);
    }
}

// Typed from 00aa9f50
/// Decrements the free-block sub-bucket counter for `size` when `size <= 0x1000`.
pub fn fn_00aa9f50(e: &mut Engine, this: Ptr, size: i32) {
    let bucket = heap_sub_bucket_for(e, this.addr(), size);
    if bucket != -1 {
        let at = this
            .addr()
            .wrapping_add(HEAP_SUB_BUCKETS)
            .wrapping_add((bucket as u32).wrapping_mul(8));
        let count = e.mem.u32(at).wrapping_sub(1);
        e.mem.set_u32(at, count);
    }
}

// Typed from 00aa9e50
/// Unlinks a free block from `list`, clears its free flag, and decrements heap free counters.
pub fn fn_00aa9e50(e: &mut Engine, this: Ptr, list: Ptr, block: Ptr) {
    let (list_addr, block_addr) = (list.addr(), block.addr());
    let next = e.mem.u32(block_addr + BLOCK_FREE_NEXT);
    let previous = e.mem.u32(block_addr + BLOCK_FREE_PREVIOUS);
    typed_call!(
        FAMILY,
        0x00aa_a5e0,
        super::methods::initialize_block_free_previous(e, block)
    );
    let flags = e.mem.u32(block_addr + BLOCK_SIZE_FLAGS);
    e.mem
        .set_u32(block_addr + BLOCK_SIZE_FLAGS, flags & !BLOCK_FREE);
    if block_addr == e.mem.u32(list_addr) {
        e.mem.set_u32(list_addr, next);
    }
    if block_addr == e.mem.u32(list_addr + LIST_LAST) {
        e.mem.set_u32(list_addr + LIST_LAST, previous);
    }
    let size = heap_block_size(e, block_addr) as i32;
    typed_call!(FAMILY, 0x00aa_9f50, fn_00aa9f50(e, this, size));
    let count = e
        .mem
        .u32(this.addr() + HEAP_NUM_FREE_BLOCKS)
        .wrapping_sub(1);
    e.mem.set_u32(this.addr() + HEAP_NUM_FREE_BLOCKS, count);
}

// Typed from 00aaa660
/// Removes `block` from the free list matching its size.
pub fn fn_00aaa660(e: &mut Engine, this: Ptr, block: Ptr) {
    let size = heap_block_size(e, block.addr());
    let list = Ptr::new(heap_free_list_for(e, this.addr(), size));
    typed_call!(FAMILY, 0x00aa_9e50, fn_00aa9e50(e, this, list, block));
}

// Typed from 00aa9fb0
/// Traverses sub-buckets, free lists, and the tail block chain under the heap critical section.
pub fn fn_00aa9fb0(e: &mut Engine, this: u32) {
    heap_enter(e, this);
    let visit = |e: &mut Engine, mut block: u32| {
        while block != 0 {
            typed_call!(FAMILY, 0x00aa_a0d0, fn_00aaa0d0(e, this, block));
            block = e.mem.u32(block + BLOCK_FREE_NEXT);
        }
    };
    for bucket in 0..SUB_BUCKET_COUNT {
        let entry = this
            .wrapping_add(HEAP_SUB_BUCKETS)
            .wrapping_add((bucket as u32) * 8);
        if e.mem.u32(entry) != 0 {
            let slot = e.mem.u32(entry + 4);
            let first = e.mem.u32(slot);
            visit(e, first);
        }
    }
    for list in 0..SMALL_FREE_LIST_COUNT {
        let first = e.mem.u32(this + HEAP_SMALL_FREE_LISTS + (list as u32) * 8);
        visit(e, first);
    }
    let first = e.mem.u32(this + HEAP_LARGE_FREE_LIST);
    visit(e, first);
    let mut block = e.mem.u32(this + HEAP_BLOCK_TAIL);
    while block != 0 {
        block = e.mem.u32(block);
    }
    heap_leave(e, this);
}

// Typed from 00aaa0d0
/// Empty per-block visitor invoked during the heap free-list walk.
pub fn fn_00aaa0d0(_e: &mut Engine, _this: u32, _block: u32) {}

// Typed from 00aaa310
/// Writes the count and `(size, free_count)` pairs for all 0x401 heap free lists to `stream`.
pub fn fn_00aaa310(e: &mut Engine, this: u32, stream: u32) -> u32 {
    if stream == 0 {
        return 0;
    }
    heap_enter(e, this);
    let written = e.with_stack(12, |e, locals| {
        let steps = locals.addr();
        let pair = steps + 4;
        e.mem.set_u32(steps, 0x401);
        let mut written = e.vcall(stream, STREAM_WRITE_SLOT, &[steps, 4]).u32();
        let mut step = 0i32;
        while step < e.mem.u32(steps) as i32 {
            let alignment = e.mem.u32(this + HEAP_DEFAULT_ALIGNMENT);
            let size = (step.wrapping_add(1) as u32).wrapping_mul(alignment);
            e.mem.set_u32(pair, size);
            e.mem.set_u32(pair + 4, 0);
            let index = (size / alignment).wrapping_sub(1) as i32;
            let list = if index >= SMALL_FREE_LIST_COUNT {
                this + HEAP_LARGE_FREE_LIST
            } else {
                this.wrapping_add(HEAP_SMALL_FREE_LISTS)
                    .wrapping_add((index as u32).wrapping_mul(8))
            };
            let mut block = e.mem.u32(list);
            while block != 0 {
                let count = e.mem.u32(pair + 4).wrapping_add(1);
                e.mem.set_u32(pair + 4, count);
                block = e.mem.u32(block + BLOCK_FREE_NEXT);
            }
            let n = e.vcall(stream, STREAM_WRITE_SLOT, &[pair, 8]).u32();
            written = n.wrapping_add(written);
            step += 1;
        }
        written
    });
    heap_leave(e, this);
    written
}

// ---------------------------------------------------------------------------
// FaceGen control-file check, string-vector ops, BSAudio ctor (00aaa730..00ad6f40)
// ---------------------------------------------------------------------------

const CONTROL_FILE_TAG: u32 = 0x010a_2c10;
const STRING_SIZE: u32 = 0x1c;
const STRING_NPOS: u32 = 0x0101_73f0;
const VECTOR_ALLOCATOR: u32 = 0x8;
const VECTOR_FIRST: u32 = 0xc;
const VECTOR_LAST: u32 = 0x10;
const VECTOR_END: u32 = 0x14;

fn string_span_count(first: u32, last: u32) -> u32 {
    ((last.wrapping_sub(first) as i32) / STRING_SIZE as i32) as u32
}

fn tidy_string_range(e: &mut Engine, first: u32, last: u32) {
    let mut at = first;
    while at != last {
        typed_call!(
            crate::forms::FAMILY,
            0x0044_a730,
            crate::forms::debug_string::tidy(e, at, true, 0u32)
        );
        at = at.wrapping_add(STRING_SIZE);
    }
}

// Typed from 00aaa730
/// Checks whether `path` is a FaceGen control file (`"FRCTL001"`).
pub fn fn_00aaa730(e: &mut Engine, path: u32) -> bool {
    e.with_stack(0x44, |e, object| {
        let tag = e.with_stack(STRING_SIZE, |e, text| {
            let text_addr = text.addr();
            typed_call!(
                crate::forms::FAMILY,
                0x0044_a4c0,
                crate::forms::debug_string::construct_from_text(e, text_addr, CONTROL_FILE_TAG)
            );
            let mut words = [0u32; 7];
            for (i, slot) in words.iter_mut().enumerate() {
                *slot = e.mem.u32(text_addr + 4 * (i as u32));
            }
            StringArg(words)
        });
        typed_call!(
            crate::facegen::FAMILY,
            0x00ac_3df0,
            crate::facegen::sdk_files::fut_construct(e, object, tag)
        );
        let answer = typed_call!(
            crate::facegen::FAMILY,
            0x00ac_3fe0,
            crate::facegen::sdk_files::fut_check_file(e, object, path)
        );
        typed_call!(
            crate::facegen::FAMILY,
            0x00aa_aa80,
            crate::facegen::sdk_files::fut_destruct(e, object)
        );
        answer
    })
}

// Typed from 00ad5a80
/// Assigns each `std::string` in `[first, last)` onto `[dest, ...)` and returns the output end.
pub fn fn_00ad5a80(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let count = (last.wrapping_sub(first) as i32) / STRING_SIZE as i32;
    let end = (count as u32).wrapping_mul(STRING_SIZE).wrapping_add(dest);
    let mut to = dest;
    let mut from = first;
    while from != last {
        let npos = e.mem.u32(STRING_NPOS);
        typed_call!(
            crate::forms::FAMILY,
            0x0044_a580,
            crate::forms::debug_string::assign_range(e, to, from, 0u32, npos)
        );
        to = to.wrapping_add(STRING_SIZE);
        from = from.wrapping_add(STRING_SIZE);
    }
    end
}

// Typed from 00ad61e0
/// Copy-assigns a `std::vector<std::string>` from `other` into `this` and returns `this`.
pub fn fn_00ad61e0(e: &mut Engine, this: u32, other: u32) -> u32 {
    if this == other {
        return this;
    }
    let other_first = e.mem.u32(other + VECTOR_FIRST);
    let other_last = e.mem.u32(other + VECTOR_LAST);
    if string_span_count(other_first, other_last) == 0 {
        typed_call!(
            crate::facegen::FAMILY,
            0x00ac_ac40,
            crate::facegen::text::strings_clear(e, Ptr::new(this))
        );
        return this;
    }
    let wanted = string_span_count(other_first, other_last);
    let have = string_span_count(
        e.mem.u32(this + VECTOR_FIRST),
        e.mem.u32(this + VECTOR_LAST),
    );
    if wanted <= have {
        let first = e.mem.u32(this + VECTOR_FIRST);
        let other_last = e.mem.u32(other + VECTOR_LAST);
        let other_first = e.mem.u32(other + VECTOR_FIRST);
        let copied = typed_call!(
            FAMILY,
            0x00ad_5a80,
            fn_00ad5a80(e, other_first, other_last, first, 0u32, 0u32, 0u32)
        );
        let last = e.mem.u32(this + VECTOR_LAST);
        tidy_string_range(e, copied, last);
        let count = string_span_count(
            e.mem.u32(other + VECTOR_FIRST),
            e.mem.u32(other + VECTOR_LAST),
        );
        let end = count
            .wrapping_mul(STRING_SIZE)
            .wrapping_add(e.mem.u32(this + VECTOR_FIRST));
        e.mem.set_u32(this + VECTOR_LAST, end);
        return this;
    }
    let wanted = string_span_count(
        e.mem.u32(other + VECTOR_FIRST),
        e.mem.u32(other + VECTOR_LAST),
    );
    let capacity = if e.mem.u32(this + VECTOR_FIRST) == 0 {
        0
    } else {
        string_span_count(e.mem.u32(this + VECTOR_FIRST), e.mem.u32(this + VECTOR_END))
    };
    if wanted <= capacity {
        let have = string_span_count(
            e.mem.u32(this + VECTOR_FIRST),
            e.mem.u32(this + VECTOR_LAST),
        );
        let middle = have
            .wrapping_mul(STRING_SIZE)
            .wrapping_add(e.mem.u32(other + VECTOR_FIRST));
        let first = e.mem.u32(this + VECTOR_FIRST);
        let other_first = e.mem.u32(other + VECTOR_FIRST);
        typed_call!(
            FAMILY,
            0x00ad_6690,
            super::forward::forward_copy_strings(e, other_first, middle, first)
        );
        let last = e.mem.u32(this + VECTOR_LAST);
        let other_last = e.mem.u32(other + VECTOR_LAST);
        let end = typed_call!(
            FAMILY,
            0x00ad_68c0,
            super::runtime_objects::query_string_size_2(
                e,
                middle,
                other_last,
                last,
                this + VECTOR_ALLOCATOR,
                0u32,
                0u32,
            );
            inline
        );
        e.mem.set_u32(this + VECTOR_LAST, end);
        return this;
    }
    if e.mem.u32(this + VECTOR_FIRST) != 0 {
        let last = e.mem.u32(this + VECTOR_LAST);
        let first = e.mem.u32(this + VECTOR_FIRST);
        tidy_string_range(e, first, last);
        let _capacity =
            string_span_count(e.mem.u32(this + VECTOR_FIRST), e.mem.u32(this + VECTOR_END));
        let first = e.mem.u32(this + VECTOR_FIRST);
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, Ptr::new(first))
        );
    }
    let count = string_span_count(
        e.mem.u32(other + VECTOR_FIRST),
        e.mem.u32(other + VECTOR_LAST),
    );
    if typed_call!(
        crate::facegen::FAMILY,
        0x00ac_ed20,
        crate::facegen::text::strings_buy(e, Ptr::new(this), count)
    ) != 0
    {
        let first = e.mem.u32(this + VECTOR_FIRST);
        let other_last = e.mem.u32(other + VECTOR_LAST);
        let other_first = e.mem.u32(other + VECTOR_FIRST);
        let end = typed_call!(
            FAMILY,
            0x00ad_68c0,
            super::runtime_objects::query_string_size_2(
                e,
                other_first,
                other_last,
                first,
                this + VECTOR_ALLOCATOR,
                0u32,
                0u32,
            );
            inline
        );
        e.mem.set_u32(this + VECTOR_LAST, end);
    }
    this
}

// Typed from 00ad6800
/// Copies 0x38-byte string pairs backwards from `[first, last)` ending at `dest_end`.
pub fn fn_00ad6800(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest_end: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let count = (last.wrapping_sub(first) as i32) / 0x38;
    let start = dest_end.wrapping_sub((count as u32).wrapping_mul(0x38));
    let mut from = last;
    let mut to = dest_end;
    while first != from {
        from = from.wrapping_sub(0x38);
        to = to.wrapping_sub(0x38);
        let npos = e.mem.u32(STRING_NPOS);
        typed_call!(
            crate::forms::FAMILY,
            0x0044_a580,
            crate::forms::debug_string::assign_range(e, to, from, 0u32, npos)
        );
        let npos = e.mem.u32(STRING_NPOS);
        typed_call!(
            crate::forms::FAMILY,
            0x0044_a580,
            crate::forms::debug_string::assign_range(
                e,
                to.wrapping_add(STRING_SIZE),
                from.wrapping_add(STRING_SIZE),
                0u32,
                npos,
            )
        );
    }
    start
}

// Typed from 00ad6d30
/// Uninitialized-copies 0x38-byte string pairs from `[first, last)` starting at `dest`.
pub fn fn_00ad6d30(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let mut from = first;
    let mut to = dest;
    while from != last {
        if to != 0 {
            typed_call!(
                crate::facegen::FAMILY,
                0x00ad_3000,
                crate::facegen::text::pair_copy(e, Ptr::new(to), from)
            );
        }
        to = to.wrapping_add(0x38);
        from = from.wrapping_add(0x38);
    }
    to
}

// Typed from 00ad6e20
/// Uninitialized-copies 0x18-byte string vectors from `[first, last)` starting at `dest`.
pub fn fn_00ad6e20(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let mut from = first;
    let mut to = dest;
    while from != last {
        if to != 0 {
            typed_call!(
                crate::facegen::FAMILY,
                0x00ad_3150,
                crate::facegen::text::strings_copy(e, Ptr::new(to), from)
            );
        }
        to = to.wrapping_add(0x18);
        from = from.wrapping_add(0x18);
    }
    to
}

const BS_AUDIO_VTABLE: u32 = 0x010a_323c;
const MULTITHREAD_SETTING_VALUE: u32 = 0x011f_6e00;

// Typed from 00ad6f40
/// Constructs a `BSAudio` instance, initializes its synch timer, and zeroes callbacks.
pub fn fn_00ad6f40(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, BS_AUDIO_VTABLE);
    typed_call!(
        crate::bs_audio::FAMILY,
        0x00ae_a0a0,
        crate::bs_audio::win_audio::fn_00aea0a0(e, Ptr::new(base + 0x14))
    );
    e.mem.set_u8(base + 4, 0);
    let multithread = e.mem.u8(MULTITHREAD_SETTING_VALUE);
    e.mem.set_u8(base + 6, multithread);
    e.mem.set_u8(base + 5, 0);
    e.mem.set_u32(base + 0x08, 0);
    e.mem.set_u8(base + 0x0c, 0);
    e.mem.set_u32(base + 0x20, 0);
    e.mem.set_u32(base + 0x24, 0);
    e.mem.set_u32(base + 0x28, 0);
    e.mem.set_u32(base + 0x2c, 0);
    e.mem.set_u32(base + 0x30, 0);
    e.mem.set_u32(base + 0x34, 0);
    e.mem.set_u32(base + 0x10, 0);
    this
}

// ---------------------------------------------------------------------------
// Wildcard matcher and path / Win32 file helpers (00af3c40..00b01360)
// ---------------------------------------------------------------------------

const WILDCARD_OPTIONS: u32 = 0x011f_804c;

fn fold_wildcard_byte(e: &mut Engine, c: u8) -> u8 {
    if e.global::<u32>(WILDCARD_OPTIONS) & 1 != 0 {
        c
    } else {
        let widened = i32::from(c as i8) as u32;
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_a7f4,
            crate::crt::string::toupper(e, widened)
        )
        .to_le_bytes()[0]
    }
}

fn match_wildcard_set(e: &mut Engine, s: u32, mut p: u32) -> i32 {
    if e.mem.u8(s) == 0 {
        return 0;
    }
    let negate = e.mem.u8(p) == b'^';
    if negate {
        p = p.wrapping_add(1);
    }
    let mut end = p;
    let mut escaped = false;
    loop {
        let ch = e.mem.u8(end);
        if ch == 0 {
            break;
        }
        if escaped {
            escaped = false;
        } else if ch == b'\\' {
            escaped = true;
        } else if ch == b']' {
            break;
        }
        end = end.wrapping_add(1);
    }
    if e.mem.u8(end) != b']' {
        return 0;
    }
    let after = end.wrapping_add(1);
    let mut low: u8 = 0;
    let mut escaped = e.mem.u8(p) == b'-';
    while p < end {
        let ch = e.mem.u8(p);
        if !escaped && ch == b'\\' {
            escaped = true;
        } else if !escaped && ch == b'-' {
            low = e.mem.u8(p.wrapping_sub(1));
        } else {
            let got = e.mem.u8(s);
            let got = fold_wildcard_byte(e, got);
            if e.mem.u8(p.wrapping_add(1)) != b'-' {
                if low == 0 {
                    low = e.mem.u8(p);
                }
                while (low as i8) <= (e.mem.u8(p) as i8) {
                    let candidate = fold_wildcard_byte(e, low);
                    if i32::from(candidate) == i32::from(got as i8) {
                        return if negate {
                            0
                        } else {
                            typed_call!(
                                FAMILY,
                                0x00af_3c40,
                                fn_00af3c40(e, Ptr::new(s.wrapping_add(1)), Ptr::new(after))
                            )
                        };
                    }
                    low = low.wrapping_add(1);
                }
            }
            escaped = false;
            low = 0;
        }
        p = p.wrapping_add(1);
    }
    if negate {
        typed_call!(
            FAMILY,
            0x00af_3c40,
            fn_00af3c40(e, Ptr::new(s.wrapping_add(1)), Ptr::new(after))
        )
    } else {
        0
    }
}

// Typed from 00af3c40
/// Recursively matches `text` against wildcard `pattern`, returning 1 on match, 0 on mismatch, or 2 when `*` exhausts text.
pub fn fn_00af3c40(e: &mut Engine, text: Ptr, pattern: Ptr) -> i32 {
    let mut s = text.addr();
    let mut p = pattern.addr();
    let mut c = e.mem.u8(p);
    p = p.wrapping_add(1);
    if c == 0 {
        return i32::from(e.mem.u8(s) == 0);
    }
    match c {
        b'?' => {
            if s == 0 {
                0
            } else {
                typed_call!(
                    FAMILY,
                    0x00af_3c40,
                    fn_00af3c40(e, Ptr::new(s.wrapping_add(1)), Ptr::new(p))
                )
            }
        }
        b'*' => {
            if e.mem.u8(p) == 0 {
                return 1;
            }
            while e.mem.u8(s) != 0 {
                let r = typed_call!(
                    FAMILY,
                    0x00af_3c40,
                    fn_00af3c40(e, Ptr::new(s), Ptr::new(p))
                );
                if r != 0 {
                    return r;
                }
                s = s.wrapping_add(1);
            }
            2
        }
        b'[' => match_wildcard_set(e, s, p),
        _ => {
            if c == b'\\' {
                c = e.mem.u8(p);
                p = p.wrapping_add(1);
                if c == 0 {
                    return 0;
                }
            }
            let wanted = fold_wildcard_byte(e, c);
            let got = e.mem.u8(s);
            let got = fold_wildcard_byte(e, got);
            if wanted == got {
                typed_call!(
                    FAMILY,
                    0x00af_3c40,
                    fn_00af3c40(e, Ptr::new(s.wrapping_add(1)), Ptr::new(p))
                )
            } else {
                0
            }
        }
    }
}

// Typed from 00af3fd0
/// Returns whether `text` contains any unescaped wildcard character (`?`, `[`, `]`, `*`, `^`).
pub fn fn_00af3fd0(e: &mut Engine, text: Ptr) -> bool {
    let mut s = text.addr();
    loop {
        let c = e.mem.u8(s);
        if c == 0 {
            return false;
        }
        if c == b'\\' && e.mem.u8(s.wrapping_add(1)) != 0 {
            s = s.wrapping_add(1);
        } else if matches!(c, b'?' | b'[' | b']' | b'*' | b'^') {
            return true;
        }
        s = s.wrapping_add(1);
    }
}

const PARENT_PREFIX: u32 = 0x010a_46c4;
const BACKSLASH: u32 = 0x010a_46c8;
const EMPTY_010A46BE: u32 = 0x010a_46be;
const PATH_SIZE: u32 = 0x104;

// Typed from 00afe830
/// Resolves `relative` against the directory component of `path` into `out`.
pub fn fn_00afe830(e: &mut Engine, path: u32, relative: u32, out: u32) {
    e.mem.set_u8(out, 0);
    e.with_stack(4 + PATH_SIZE, |e, frame| {
        let holder = frame.addr();
        let directory = holder + 4;
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_7f1e,
            crate::crt::ni_path::splitpath_s(
                e, path, 0u32, 0u32, directory, PATH_SIZE, 0u32, 0u32, 0u32, 0u32
            )
        );
        let mut text = directory;
        e.mem.set_u32(holder, text);
        let length = typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, text)
        );
        let last = text.wrapping_add(length).wrapping_sub(1);
        if e.mem.u8(last) == b'\\' {
            e.mem.set_u8(last, 0);
        }
        let mut relative = relative;
        let mut climbed = false;
        while typed_call!(
            crate::crt::FAMILY,
            0x00ec_8a19,
            crate::crt::string::strncmp(e, relative, PARENT_PREFIX, 3u32)
        ) == 0
        {
            climbed = true;
            let mut cut = text;
            let length = typed_call!(
                crate::crt::FAMILY,
                0x00ec_6130,
                crate::crt::string::strlen(e, text)
            );
            let mut index = length.wrapping_sub(1) as i32;
            while index > 0 {
                if e.mem.u8(text.wrapping_add(index as u32)) == b'\\' {
                    cut = text.wrapping_add(index as u32);
                    break;
                }
                index -= 1;
            }
            if cut != 0 {
                e.mem.set_u8(cut, 0);
                relative = relative.wrapping_add(3);
            } else {
                text = EMPTY_010A46BE;
                e.mem.set_u32(holder, text);
            }
        }
        if climbed {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_6bd2,
                crate::crt::string::strcat_s(e, out, PATH_SIZE, text)
            );
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_6bd2,
                crate::crt::string::strcat_s(e, out, PATH_SIZE, BACKSLASH)
            );
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_6bd2,
                crate::crt::string::strcat_s(e, out, PATH_SIZE, relative)
            );
        } else {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_65a6,
                crate::crt::string_b::strcpy_s(e, Ptr::new(out), PATH_SIZE, Ptr::new(relative))
            );
        }
    });
}

const CREATE_FILE_A: u32 = 0x00fd_f088;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
const READ_FILE: u32 = 0x00fd_f080;
const WRITE_FILE: u32 = 0x00fd_f0dc;
const FILE_ACCESS_KIND: u32 = 0x4;
const FILE_CREATION_KIND: u32 = 0x8;
const FILE_OVERLAPPED_FLAG: u32 = 0xc;
const FILE_HANDLE: u32 = 0x10;

fn map_file_last_error(e: &mut Engine) -> u32 {
    match e.call(GET_LAST_ERROR, &[]).u32() {
        0 => 0,
        2 => 1,
        3 => 2,
        0x13 => 3,
        _ => 4,
    }
}

fn file_transfer(
    e: &mut Engine,
    api: u32,
    this: Ptr,
    buffer: u32,
    size: u32,
    count_out: Ptr,
) -> u32 {
    let base = this.addr();
    if e.mem.u8(base + FILE_OVERLAPPED_FLAG) != 0 {
        return 4;
    }
    e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), 0);
        let handle = e.mem.u32(base + FILE_HANDLE);
        let done = e.call(api, &[handle, buffer, size, count.addr(), 0]).u32();
        if done == 0 {
            return map_file_last_error(e);
        }
        let moved = e.mem.u32(count.addr());
        e.mem.set_u32(count_out.addr(), moved);
        e.mem.set_u32(count_out.addr() + 4, 0);
        0
    })
}

// Typed from 00afeac0
/// Opens `path` with `CreateFileA`, optionally retries create-always and seeks to EOF for append mode.
pub fn fn_00afeac0(e: &mut Engine, this: Ptr, path: Ptr) -> u32 {
    let base = this.addr();
    let access = match e.mem.u32(base + FILE_ACCESS_KIND) {
        0 => 0x8000_0000u32,
        1 => 0xc000_0000,
        2 => 0x4000_0000,
        _ => 0,
    };
    let creation = match e.mem.u32(base + FILE_CREATION_KIND) {
        0 | 1 => 3u32,
        2 => 2,
        3 => 5,
        4 => 1,
        _ => 0,
    };
    let mut flags = 0x0800_0000u32;
    if e.mem.u8(base + FILE_OVERLAPPED_FLAG) != 0 {
        flags |= 0x6000_0000;
    }
    let share = 1u32;
    let handle = e
        .call(
            CREATE_FILE_A,
            &args![path, access, share, 0u32, creation, flags, 0u32],
        )
        .u32();
    e.mem.set_u32(base + FILE_HANDLE, handle);
    if e.mem.u32(base + FILE_HANDLE) == u32::MAX && e.mem.u32(base + FILE_CREATION_KIND) == 1 {
        let handle = e
            .call(
                CREATE_FILE_A,
                &args![path, access, share, 0u32, 2u32, flags, 0u32],
            )
            .u32();
        e.mem.set_u32(base + FILE_HANDLE, handle);
    }
    let mut result = 0u32;
    if e.mem.u32(base + FILE_HANDLE) == u32::MAX {
        result = map_file_last_error(e);
    }
    if result == 0
        && e.mem.u32(base + FILE_CREATION_KIND) == 1
        && e.mem.u8(base + FILE_OVERLAPPED_FLAG) == 0
    {
        result = e.with_stack(8, |e, end| {
            typed_call!(
                FAMILY,
                0x00af_eef0,
                super::runtime_objects::set_file_pointer_ex_update_set_file_pointer_ex(
                    e, this, 0u32, 0u32, 2u32, end
                )
            )
        });
    }
    result
}

// Typed from 00afecd0
/// Reads up to `size` bytes from the file handle via `ReadFile` and stores the 64-bit byte count.
pub fn fn_00afecd0(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    size: u32,
    _unused_3: u32,
    count_out: Ptr,
) -> u32 {
    file_transfer(e, READ_FILE, this, buffer, size, count_out)
}

// Typed from 00afede0
/// Writes up to `size` bytes to the file handle via `WriteFile` and stores the 64-bit byte count.
pub fn fn_00afede0(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    size: u32,
    _unused_3: u32,
    count_out: Ptr,
) -> u32 {
    file_transfer(e, WRITE_FILE, this, buffer, size, count_out)
}

// Typed from 00b01360
/// Empty `BSFileCache` virtual stub discarding four stack words.
pub fn fn_00b01360(
    _e: &mut Engine,
    _this: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
}

// ---------------------------------------------------------------------------
// SpeedTree constructor and destructor (00b02ef0, 00b03b30)
// ---------------------------------------------------------------------------

const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;

const LEAF_LOD_TRANSITION_RADIUS: u32 = 0x0104_eab4;
const LEAF_LOD_CURVE_EXPONENT: u32 = 0x0101_8238;
const LEAF_SIZE_INCREASE_FACTOR: u32 = 0x0101_6248;
const SPEEDTREE_CTOR_NAME: u32 = 0x010a_4934;
const TREE_LIST: u32 = 0x011f_8bdc;
const TREE_LIST_SECTION: u32 = 0x011f_8bc4;
const TREE_COUNT: u32 = 0x011f_8b7c;
const LAST_LIGHTING_ENGINE: u32 = 0x011f_8bf8;

fn mm_alloc(e: &mut Engine, size: u32) -> u32 {
    e.call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32()
}

fn mm_free(e: &mut Engine, block: u32) {
    e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, block]);
}

fn quiet_const_f32(e: &Engine, address: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(address)))
}

// Typed from 00b02ef0
/// Constructs a `CSpeedTreeRT` object, allocates its sub-engines, and registers it in the global tree list.
pub fn fn_00b02ef0(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + 0x04, 0);
    e.mem.set_u32(base + 0x08, 0);
    e.mem.set_u32(base + 0x0c, 0);
    e.mem.set_u32(base + 0x10, 0);
    e.mem.set_u32(base + 0x14, 0);
    e.mem.set_u32(base + 0x18, 1);
    let value = quiet_const_f32(e, LEAF_LOD_TRANSITION_RADIUS);
    e.mem.set_f32(base + 0x1c, value);
    let value = quiet_const_f32(e, LEAF_LOD_CURVE_EXPONENT);
    e.mem.set_f32(base + 0x20, value);
    let value = quiet_const_f32(e, LEAF_SIZE_INCREASE_FACTOR);
    e.mem.set_f32(base + 0x24, value);
    e.mem.set_f32(base + 0x28, 0.0);
    e.mem.set_u32(base + 0x2c, 0);
    e.mem.set_u32(base + 0x30, 0);
    e.mem.set_u32(base + 0x34, 0);
    e.mem.set_i32(base + 0x3c, -1);
    e.mem.set_u32(base + 0x40, 0);
    e.mem.set_u8(base + 0x44, 0x54);
    e.mem.set_u8(base + 0x45, 0);
    e.mem.set_i32(base + 0x48, -1);
    e.mem.set_u32(base + 0x4c, 0);
    e.mem.set_u32(base + 0x50, 0);
    e.mem.set_u16(base + 0x54, 0);
    e.mem.set_u32(base + 0x58, 0);
    e.mem.set_u32(base + 0x5c, 0);
    e.mem.set_u16(base + 0x64, 0);
    e.mem.set_u32(base + 0x68, 0);
    e.mem.set_u8(base + 0x6c, 0);
    e.mem.set_u8(base + 0x6d, 0);

    speedtree_try(e, SPEEDTREE_CTOR_NAME, |e| {
        let block = mm_alloc(e, 0x44);
        let wind = if block == 0 {
            0
        } else {
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b3_73c0,
                crate::speedtree::run_00b32410::wind_engine_construct(e, Ptr::new(block))
            )
            .addr()
        };
        e.mem.set_u32(base + 0x10, wind);

        let wind = e.mem.u32(base + 0x10);
        let block = mm_alloc(e, 400);
        let branches = if block == 0 {
            0
        } else {
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b2_e810,
                crate::speedtree::geometry_storage::construct(
                    e,
                    Ptr::new(block),
                    Ptr::new(wind),
                    0u8
                )
            )
            .addr()
        };
        e.mem.set_u32(base + 0x04, branches);

        let branches = e.mem.u32(base + 0x04);
        let block = mm_alloc(e, 0x128);
        let engine = if block == 0 {
            0
        } else {
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b2_ac80,
                crate::speedtree::tree_setup::construct(e, Ptr::new(block), branches)
            )
            .addr()
        };
        e.mem.set_u32(base, engine);

        let block = mm_alloc(e, 0xb0);
        let lighting = if block == 0 {
            0
        } else {
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b2_9fd0,
                crate::speedtree::frond_leaf_geometry::construct_lighting(e, Ptr::new(block))
            )
            .addr()
        };
        e.mem.set_u32(base + 0x0c, lighting);

        let wind = e.mem.u32(base + 0x10);
        let block = mm_alloc(e, 0x30);
        let leaf_geometry = if block == 0 {
            0
        } else {
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b2_7660,
                crate::speedtree::frond_leaf_geometry::construct(
                    e,
                    Ptr::new(block),
                    Ptr::new(wind)
                )
            )
            .addr()
        };
        e.mem.set_u32(base + 0x08, leaf_geometry);

        let block = mm_alloc(e, 0x34);
        let billboard = if block == 0 {
            0
        } else {
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b2_7060,
                crate::speedtree::frond_leaf_geometry::invalidate_billboard(e, Ptr::new(block))
            )
            .addr()
        };
        e.mem.set_u32(base + 0x14, billboard);

        let sizes = mm_alloc(e, 0x1c);
        e.mem.set_u32(base + 0x40, sizes);
        let count = mm_alloc(e, 4);
        e.mem.set_u32(base + 0x30, count);
        let count = e.mem.u32(base + 0x30);
        e.mem.set_u32(count, 1);

        let list = mm_alloc(e, 0x18);
        if list != 0 {
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b0_dce0,
                crate::speedtree::vector_storage::construct_words(e, Ptr::new(list))
            );
        }
        e.mem.set_u32(base + 0x38, list);

        let block = mm_alloc(e, 0x84);
        let fronds = if block == 0 {
            0
        } else {
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b1_7fd0,
                crate::speedtree::frondengine::construct(e, Ptr::new(block))
            )
            .addr()
        };
        e.mem.set_u32(base + 0x5c, fronds);

        let wind = e.mem.u32(base + 0x10);
        let block = mm_alloc(e, 400);
        let frond_geometry = if block == 0 {
            0
        } else {
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b2_e810,
                crate::speedtree::geometry_storage::construct(
                    e,
                    Ptr::new(block),
                    Ptr::new(wind),
                    1u8
                )
            )
            .addr()
        };
        e.mem.set_u32(base + 0x60, frond_geometry);

        e.call(ENTER_CRITICAL_SECTION, &args![TREE_LIST_SECTION]);
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), base);
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b0_ddc0,
                crate::speedtree::vector_storage::push_word(e, Ptr::new(TREE_LIST), local)
            );
        });
        let trees = e.mem.u32(TREE_COUNT);
        e.mem.set_u32(TREE_COUNT, trees.wrapping_add(1));
        e.call(LEAVE_CRITICAL_SECTION, &args![TREE_LIST_SECTION]);
        let lighting = e.mem.u32(base + 0x0c);
        e.mem.set_u32(LAST_LIGHTING_ENGINE, lighting);

        for (k, value) in [0.0f32, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0]
            .into_iter()
            .enumerate()
        {
            let sizes = e.mem.u32(base + 0x40);
            e.mem.set_f32(sizes + 4 * (k as u32), value);
        }
        for k in 0..12u32 {
            e.mem.set_f32(base + 0x70 + 4 * k, 0.0);
        }
    });
    this
}

fn find_tree_in_list(e: &Engine, end_at: u32, begin_at: u32, this: u32) -> (u32, u32) {
    let end = e.mem.u32(end_at + 4);
    let container_word = e.mem.u32(begin_at);
    let mut cursor = e.mem.u32(begin_at + 4);
    while cursor != end && e.mem.u32(cursor) != this {
        cursor = cursor.wrapping_add(4);
    }
    (container_word, cursor)
}

// Typed from 00b03b30
/// Destroys a `CSpeedTreeRT` instance, unlinks it from its instance list, and frees shared sub-objects on last ref.
pub fn fn_00b03b30(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x80, |e, frame| {
        let at = |k: u32| frame.addr() + 0x80 - k;
        if e.mem.u32(base + 0x34) == 0 {
            e.call(ENTER_CRITICAL_SECTION, &args![TREE_LIST_SECTION]);
            let end_word = e.mem.u32(TREE_LIST + 0x10);
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b1_0430,
                crate::speedtree::run_00b0eca0::checked_iterator_construct(
                    e,
                    Ptr::new(at(0x28)),
                    end_word,
                    Ptr::new(TREE_LIST),
                )
            );
            let begin_word = e.mem.u32(TREE_LIST + 0xc);
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b1_0430,
                crate::speedtree::run_00b0eca0::checked_iterator_construct(
                    e,
                    Ptr::new(at(0x30)),
                    begin_word,
                    Ptr::new(TREE_LIST),
                )
            );
            let (container_word, cursor) = find_tree_in_list(e, at(0x28), at(0x30), base);
            e.mem.set_u32(at(0x14), container_word);
            e.mem.set_u32(at(0x10), cursor);
            let end_word = e.mem.u32(TREE_LIST + 0x10);
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b1_0430,
                crate::speedtree::run_00b0eca0::checked_iterator_construct(
                    e,
                    Ptr::new(at(0x38)),
                    end_word,
                    Ptr::new(TREE_LIST),
                )
            );
            let equal = typed_call!(
                crate::speedtree::FAMILY,
                0x00b0_eca0,
                crate::speedtree::run_00b0eca0::checked_iterator_eq(
                    e,
                    Ptr::new(at(0x14)),
                    Ptr::new(at(0x38)),
                )
            );
            if !equal {
                let first = e.mem.u32(at(0x14));
                let second = e.mem.u32(at(0x10));
                e.mem.set_u32(at(0x40), first);
                e.mem.set_u32(at(0x3c), second);
                typed_call!(
                    crate::speedtree::FAMILY,
                    0x00b0_df00,
                    crate::speedtree::vector_storage::erase_word(
                        e,
                        Ptr::new(TREE_LIST),
                        Ptr::new(at(0x48)),
                        first,
                        second,
                    )
                );
            }
            e.call(LEAVE_CRITICAL_SECTION, &args![TREE_LIST_SECTION]);
        }
        let shared_count = e.mem.u32(base + 0x30);
        let count = e.mem.u32(shared_count).wrapping_sub(1);
        e.mem.set_u32(shared_count, count);
        if e.mem.u32(base + 0x34) != 0 {
            let list = e.mem.u32(base + 0x38);
            let end_word = e.mem.u32(list + 0x10);
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b1_0430,
                crate::speedtree::run_00b0eca0::checked_iterator_construct(
                    e,
                    Ptr::new(at(0x54)),
                    end_word,
                    Ptr::new(list),
                )
            );
            let list = e.mem.u32(base + 0x38);
            let begin_word = e.mem.u32(list + 0xc);
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b1_0430,
                crate::speedtree::run_00b0eca0::checked_iterator_construct(
                    e,
                    Ptr::new(at(0x5c)),
                    begin_word,
                    Ptr::new(list),
                )
            );
            let (container_word, cursor) = find_tree_in_list(e, at(0x54), at(0x5c), base);
            e.mem.set_u32(at(0x1c), container_word);
            e.mem.set_u32(at(0x18), cursor);
            e.mem.set_u32(at(0x64), container_word);
            e.mem.set_u32(at(0x60), cursor);
            let list = e.mem.u32(base + 0x38);
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b0_df00,
                crate::speedtree::vector_storage::erase_word(
                    e,
                    Ptr::new(list),
                    Ptr::new(at(0x6c)),
                    container_word,
                    cursor,
                )
            );
            let private = e.mem.u32(base + 0x34);
            mm_free(e, private);
            e.mem.set_u32(base + 0x34, 0);
        }
    });
    let shared_count = e.mem.u32(base + 0x30);
    if e.mem.u32(shared_count) == 0 {
        typed_call!(
            crate::speedtree::FAMILY,
            0x00b0_53e0,
            crate::speedtree::speedtreert::delete_transient_data(e, this.cast())
        );
        let member = e.mem.u32(base + 4);
        if member != 0 {
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b2_e9c0,
                crate::speedtree::geometry_storage::destruct(e, Ptr::new(member))
            );
            mm_free(e, member);
        }
        for offset in [0xcu32, 0x10] {
            let block = e.mem.u32(base + offset);
            mm_free(e, block);
        }
        let member = e.mem.u32(base + 8);
        if member != 0 {
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b2_76f0,
                crate::speedtree::frond_leaf_geometry::tidy(e, Ptr::new(member))
            );
            mm_free(e, member);
        }
        let block = e.mem.u32(base + 0x14);
        mm_free(e, block);
        let object = e.mem.u32(base);
        if object != 0 {
            e.vcall(object, 0, &args![1u32]);
        }
        let block = e.mem.u32(base + 0x30);
        mm_free(e, block);
        let member = e.mem.u32(base + 0x38);
        if member != 0 {
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b0_e7f0,
                crate::speedtree::basic_vectors::tidy_ints(e, Ptr::new(member))
            );
            let storage = e.mem.u32(member);
            mm_free(e, storage);
            mm_free(e, member);
        }
        let block = e.mem.u32(base + 0x40);
        mm_free(e, block);
        let member = e.mem.u32(base + 0x58);
        if member != 0 {
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b0_ea80,
                crate::speedtree::basic_vectors::tidy_structs(e, Ptr::new(member))
            );
            let storage = e.mem.u32(member);
            mm_free(e, storage);
            mm_free(e, member);
        }
        let member = e.mem.u32(base + 0x4c);
        if member != 0 {
            typed_call!(
                FAMILY,
                0x00b0_4420,
                super::runtime_objects::update_member_clear(e, Ptr::new(member));
                inline
            );
            mm_free(e, member);
        }
        let member = e.mem.u32(base + 0x5c);
        if member != 0 {
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b1_81b0,
                crate::speedtree::frondengine::destruct(e, Ptr::new(member))
            );
            mm_free(e, member);
        }
        let member = e.mem.u32(base + 0x60);
        if member != 0 {
            typed_call!(
                crate::speedtree::FAMILY,
                0x00b2_e9c0,
                crate::speedtree::geometry_storage::destruct(e, Ptr::new(member))
            );
            mm_free(e, member);
        }
        let block = e.mem.u32(base + 0x2c);
        mm_free(e, block);
        let member = e.mem.u32(base + 0x50);
        if member != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0044_a730,
                crate::forms::debug_string::tidy(e, member + 0x24, true, 0u32)
            );
            mm_free(e, member);
        }
        let block = e.mem.u32(base + 0x68);
        mm_free(e, block);
    }
    for offset in [
        4u32, 0xc, 0x10, 8, 0x14, 0, 0x30, 0x40, 0x38, 0x58, 0x4c, 0x5c, 0x60, 0x2c, 0x50, 0x68,
    ] {
        e.mem.set_u32(base + offset, 0);
    }
    let instances = e.mem.u32(TREE_COUNT).wrapping_sub(1);
    e.mem.set_u32(TREE_COUNT, instances);
    if instances == 0 {
        typed_call!(
            crate::speedtree::FAMILY,
            0x00b3_7a00,
            crate::speedtree::spline::fn_00b37a00(e)
        );
    }
}

// ---------------------------------------------------------------------------
// Occlusion query cleanup, render-pass dispatch, and shader lifecycle (00b631d0..00be0870)
// ---------------------------------------------------------------------------

fn clear_occlusion_slot(e: &mut Engine, slot: u32, local: u32) {
    let object = e.mem.u32(slot);
    typed_call!(
        crate::multibound::FAMILY,
        0x00c4_edf0,
        crate::multibound::portals::query_status(e, Ptr::new(object), Ptr::new(local), 1u8)
    );
    let object = e.mem.u32(slot);
    if object != 0 {
        typed_call!(
            crate::multibound::FAMILY,
            0x00c4_ed40,
            crate::multibound::portals::release_query(e, Ptr::new(object))
        );
        mm_free(e, object);
    }
    e.mem.set_u32(slot, 0);
}

// Typed from 00b631d0
/// Flushes, destroys, and frees all held occlusion query objects across the array, fixed slots, and list.
pub fn fn_00b631d0(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    e.with_stack(4, |e, local| {
        let local_addr = local.addr();
        e.mem.set_u32(local_addr, object);
        if e.mem.u16(object + 0x8a) != 0 {
            let mut index = 0u32;
            loop {
                let item = e.mem.u32(e.mem.u32(object + 0x8c).wrapping_add(4 * index));
                if item != 0 {
                    typed_call!(
                        crate::multibound::FAMILY,
                        0x00c4_edf0,
                        crate::multibound::portals::query_status(
                            e,
                            Ptr::new(item),
                            Ptr::new(local_addr),
                            1u8,
                        )
                    );
                    let item = e.mem.u32(e.mem.u32(object + 0x8c).wrapping_add(4 * index));
                    if item != 0 {
                        typed_call!(
                            crate::multibound::FAMILY,
                            0x00c4_ed40,
                            crate::multibound::portals::release_query(e, Ptr::new(item))
                        );
                        mm_free(e, item);
                    }
                    let array = e.mem.u32(object + 0x8c);
                    e.mem.set_u32(array.wrapping_add(4 * index), 0);
                }
                index = index.wrapping_add(1);
                if index as i32 >= i32::from(e.mem.u16(object + 0x8a)) {
                    break;
                }
            }
        }
        for i in 0..3 {
            let slot = object + 0x48 + 0x14 * i;
            if e.mem.u32(slot) != 0 {
                clear_occlusion_slot(e, slot, local_addr);
                e.mem.set_u8(slot + 4, 0);
            }
        }
        e.mem.set_u8(object + 0x40, 0);
        let mut node = e.mem.u32(object + 0x140);
        while e.mem.u32(object + 0x148) != 0 {
            let data = e.mem.u32(node.wrapping_add(8));
            node = e.mem.u32(node);
            if data != 0 && e.mem.u32(data.wrapping_add(0x14)) != 0 {
                clear_occlusion_slot(e, data.wrapping_add(0x14), local_addr);
            }
        }
    });
    let array = e.mem.u32(object + 0x8c);
    e.mem.set_u16(object + 0x8a, 0);
    e.mem.set_u16(object + 0x88, 0);
    mm_free(e, array);
    e.mem.set_u32(object + 0x8c, 0);
}

const GEOMETRY_ARGUMENT_011F4748: u32 = 0x011f_4748;
const CURRENT_PASS_011F91E0: u32 = 0x011f_91e0;
const CURRENT_PASS_ENUM_011F91E4: u32 = 0x011f_91e4;
const FLAG_011F94A6: u32 = 0x011f_94a6;
const FLAG_011F91A7: u32 = 0x011f_91a7;
const COPY_SOURCE_011A9BD0: u32 = 0x011a_9bd0;
const COPY_TARGET_011FA0D0: u32 = 0x011f_a0d0;

// Typed from 00b63320
/// Applies lighting and fog state for a render pass and invokes the pass geometry's draw slot `+0xdc`.
pub fn fn_00b63320(e: &mut Engine, pass: u32, pass_enum: u32) -> u32 {
    let argument = e.global::<u32>(GEOMETRY_ARGUMENT_011F4748);
    e.set_global(CURRENT_PASS_ENUM_011F91E4, pass_enum);
    e.set_global(CURRENT_PASS_011F91E0, pass);
    let geometry = e.mem.u32(pass);
    let property = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, geometry, 3i32)
    );
    if property != 0 && e.mem.u32(property + 0x1c).wrapping_sub(1) <= 0xb {
        let value = x87_quiet_bits(e.mem.u32(property + 0x6c));
        if e.global::<u8>(FLAG_011F94A6) != 0 {
            typed_call!(
                crate::draw::FAMILY,
                0x00bb_b840,
                crate::draw::own::fog_ambient(e)
            );
        }
        let keeps = (0x10..=0x13).contains(&pass_enum)
            || pass_enum == 0x1c8
            || pass_enum == 0x1ca
            || pass_enum == 0x1c9
            || pass_enum == 0x1cb;
        if !keeps {
            typed_call!(
                crate::shader::FAMILY,
                0x00b7_04c0,
                crate::shader::lighting::reset_lights(e, 0i32)
            );
        }
        let mut index = 0u8;
        if e.mem.u8(pass + 9) != 0 {
            loop {
                let lights = e.mem.u32(pass + 0xc);
                let light = e.mem.u32(lights.wrapping_add(4 * u32::from(index)));
                let quiet_val = f32::from_bits(x87_quiet_bits(value));
                typed_call!(
                    crate::draw::FAMILY,
                    0x00b7_1360,
                    crate::draw::speedtree::scene_light(
                        e,
                        u32::from(index),
                        Ptr::new(light),
                        quiet_val,
                    )
                );
                index = index.wrapping_add(1);
                if index >= e.mem.u8(pass + 9) {
                    break;
                }
            }
        }
        if e.global::<u8>(FLAG_011F91A7) != 0 {
            for word in 0..4 {
                let v = e.global::<u32>(COPY_SOURCE_011A9BD0 + 4 * word);
                e.set_global(COPY_TARGET_011FA0D0 + 4 * word, v);
            }
        }
    }
    let geometry = e.mem.u32(pass);
    e.vcall(geometry, 0xdc, &args![argument]).u32()
}

const RENDERER_011F9508: u32 = 0x011f_9508;
const SHADERS_TABLE: u32 = 0x011f_dff8;
const SHADER_SLOT_COUNT: u32 = 0x2f7;
const PASS_POINTER_011FDD88: u32 = 0x011f_dd88;
const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const SHADER_VTABLE_010AF2F8: u32 = 0x010a_f2f8;
const FLAG_011F941C: u32 = 0x011f_941c;
const MODE_011F91B8: u32 = 0x011f_91b8;
const SKIPPED_STAGE_011F9534: u32 = 0x011f_9534;

const SIX_DECL_ENTRIES: [[u32; 5]; 6] = [
    [0, 0, 0, 2, 0],
    [1, 3, 3, 2, 0],
    [2, 5, 4, 3, 0],
    [3, 7, 5, 1, 0],
    [4, 0xe, 0xd, 2, 0],
    [5, 0xf, 0xe, 2, 0],
];
const EIGHT_DECL_ENTRIES: [[u32; 5]; 8] = [
    [0, 0, 0, 2, 0],
    [1, 1, 1, 3, 0],
    [2, 2, 2, 4, 0],
    [3, 3, 3, 2, 0],
    [4, 5, 4, 3, 0],
    [5, 7, 5, 1, 0],
    [6, 0xe, 0xd, 2, 0],
    [7, 0xf, 0xe, 2, 0],
];
const POINTER_TABLES_FIRST: [(u32, u32); 2] =
    [(0x011f_dd88, 0x011f_dff8), (0x011f_da48, 0x011f_dd88)];
const POINTER_TABLES_LAST: [(u32, u32); 2] =
    [(0x011f_ebd8, 0x011f_ec30), (0x011f_ec30, 0x011f_ec88)];

fn release_ni_object(e: &mut Engine, object: u32) {
    if object != 0
        && e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
            .u32()
            == 0
    {
        e.vcall(object, 4, &args![]);
    }
}

fn release_pointer_range(e: &mut Engine, from: u32, to: u32) {
    let mut at = from;
    while at < to {
        let object = e.mem.u32(at);
        if object != 0 {
            release_ni_object(e, object);
            e.mem.set_u32(at, 0);
        }
        at += 4;
    }
}

fn release_all_shader_tables(e: &mut Engine) {
    for (from, to) in POINTER_TABLES_FIRST {
        release_pointer_range(e, from, to);
    }
    let mut at = SHADERS_TABLE;
    while at < 0x011f_ebd4 {
        let shader = e.mem.u32(at);
        if shader != 0 {
            let count = e.mem.u32(shader + 0x64).wrapping_sub(1);
            e.mem.set_u32(shader + 0x64, count);
            if count == 0 {
                typed_call!(
                    crate::shader::FAMILY,
                    0x00e8_0190,
                    crate::shader::d3d_pass::delete_or_recycle(e, Ptr::new(shader))
                );
            }
            e.mem.set_u32(at, 0);
        }
        at += 4;
    }
    for (from, to) in POINTER_TABLES_LAST {
        release_pointer_range(e, from, to);
    }
}

// Typed from 00b79de0
/// Destroys the shadow-light shader, clears global shader tables, releases member pointers, and runs the base destructor.
pub fn fn_00b79de0(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, SHADER_VTABLE_010AF2F8);
    release_all_shader_tables(e);
    for at in [0x28u32, 0x6c, 0x70, 0x74, 0x78, 0x80, 0x7c, 0x88, 0x84] {
        let object = e.mem.u32(t + at);
        if object != 0 {
            release_ni_object(e, object);
            e.mem.set_u32(t + at, 0);
        }
    }
    for at in [0x88u32, 0x84, 0x80, 0x7c, 0x78, 0x74, 0x70, 0x6c] {
        let object = e.mem.u32(t + at);
        release_ni_object(e, object);
    }
    typed_call!(
        crate::shader::FAMILY,
        0x00be_0f10,
        crate::shader::shader_base::destroy(e, this)
    );
}

// Typed from 00b7a170
/// Re-initializes the shader base, releases static shader pointer tables, and zeroes the four pass mask tables.
pub fn fn_00b7a170(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(FAMILY, 0x00be_0870, fn_00be0870(e, this));
    release_all_shader_tables(e);
    for table in [0x011f_cc80u32, 0x011f_c0a0, 0x011f_b4c0, 0x011f_a8e0] {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, table, 0u32, 0xbdcu32)
        );
    }
    true
}

// Typed from 00b7a380
/// Creates the four vertex declarations for shader 1, constructs the shader object, and invokes its setup virtual slots.
pub fn fn_00b7a380(e: &mut Engine) -> Ptr {
    let mut made = [0u32; 4];
    for (slot, count) in made.iter_mut().zip([6u32, 8, 3, 8]) {
        let renderer = e.global::<u32>(RENDERER_011F9508);
        *slot = typed_call!(
            crate::shader::FAMILY,
            0x00e7_6700,
            crate::shader::d3d_xenon_decl::xenon_shader_declaration_create(
                e,
                Ptr::new(renderer),
                count,
                1u32
            )
        )
        .addr();
    }
    let [first, second, third, fourth] = made;
    for entry in &SIX_DECL_ENTRIES {
        e.vcall(first, 0x8c, entry);
    }
    e.vcall(first, 0xb4, &args![]);
    for entry in &EIGHT_DECL_ENTRIES {
        e.vcall(second, 0x8c, entry);
    }
    e.vcall(second, 0xb4, &args![]);
    e.vcall(third, 0x8c, &args![0u32, 0u32, 0u32, 2u32, 0u32]);
    e.vcall(third, 0x8c, &args![1u32, 3u32, 5u32, 1u32, 0u32]);
    e.vcall(
        third,
        0x94,
        &args![0u32, 2u32, 5u32, 0x8000_0000u32, 0u32, 5u32, 1u32, 0u32],
    );
    e.vcall(third, 0xb4, &args![]);
    for entry in &SIX_DECL_ENTRIES {
        e.vcall(fourth, 0x8c, entry);
    }
    e.vcall(
        fourth,
        0x94,
        &args![0u32, 6u32, 8u32, 0x8000_0000u32, 3u32, 5u32, 1u32, 0u32],
    );
    e.vcall(
        fourth,
        0x94,
        &args![0u32, 7u32, 9u32, 0x8000_0001u32, 3u32, 5u32, 2u32, 0u32],
    );
    e.vcall(fourth, 0xb4, &args![]);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x8cu32)
    );
    let shader = if block != 0 {
        typed_call!(
            crate::shader::FAMILY,
            0x00b7_9b00,
            crate::shader::d3d_renderer_misc::bs_shader_derived_construct(
                e,
                Ptr::new(block),
                Ptr::new(first),
                Ptr::new(second),
                Ptr::new(third),
                Ptr::new(fourth),
            )
        )
        .addr()
    } else {
        0
    };
    for slot in [0x4cu32, 0x144, 0x150, 0x11c] {
        e.vcall(shader, slot, &args![]);
    }
    e.vcall(shader, 0xc0, &args![first]);
    Ptr::new(shader)
}

// Typed from 00b7a6f0
/// Selects one of four shader declarations (`+0x6c..+0x78`) based on geometry and property flags.
pub fn fn_00b7a6f0(e: &mut Engine, this: Ptr, first: u32, second: u32) -> u32 {
    let t = this.addr();
    if e.mem.u32(first + 0xbc) != 0 {
        return e.mem.u32(t + 0x70);
    }
    if second != 0 && e.mem.u32(second + 0x20) & 0x1000 != 0 {
        return e.mem.u32(t + 0x74);
    }
    if e.mem.u32(second.wrapping_add(0x20)) & 0x4000 != 0 {
        return e.mem.u32(t + 0x78);
    }
    e.mem.u32(t + 0x6c)
}

// Typed from 00b7a730
/// Allocates all 0x2f7 shader pass slots, binds the shared pass pointer, and runs static pass setup routines.
pub fn fn_00b7a730(e: &mut Engine, this: Ptr) -> bool {
    for index in 0..SHADER_SLOT_COUNT {
        let slot = SHADERS_TABLE + 4 * index;
        typed_call!(
            crate::shader::FAMILY,
            0x00e8_04d0,
            crate::shader::decal_passes::new_pass(e, Ptr::new(slot))
        );
        let object = e.mem.u32(slot);
        let pointer = e.global::<u32>(PASS_POINTER_011FDD88);
        let old = e.mem.u32(object + 0x5c);
        if old != pointer {
            release_ni_object(e, old);
            e.mem.set_u32(object + 0x5c, pointer);
            if pointer != 0 {
                e.call(INTERLOCKED_INCREMENT, &args![pointer.wrapping_add(4)]);
            }
        }
    }
    typed_call!(crate::shader::FAMILY, 0x00be_b070, crate::shader::static_pass::setup_beb070(e); words this);
    typed_call!(crate::shader::FAMILY, 0x00be_b830, crate::shader::static_pass::setup_beb830(e); words this);
    typed_call!(crate::shader::FAMILY, 0x00be_22b0, crate::shader::static_pass::setup_be22b0(e); words this);
    typed_call!(crate::shader::FAMILY, 0x00be_39e0, crate::shader::static_pass::setup_be39e0(e); words this);
    typed_call!(crate::shader::FAMILY, 0x00be_7420, crate::shader::static_pass::setup_be7420(e); words this);
    typed_call!(crate::shader::FAMILY, 0x00be_78e0, crate::shader::static_pass::setup_be78e0(e); words this);
    typed_call!(crate::shader::FAMILY, 0x00be_7f40, crate::shader::static_pass::setup_be7f40(e); words this);
    typed_call!(crate::shader::FAMILY, 0x00be_8960, crate::shader::static_pass::setup_be8960(e); words this);
    typed_call!(crate::shader::FAMILY, 0x00be_8fb0, crate::shader::static_pass::setup_be8fb0(e); words this);
    typed_call!(crate::shader::FAMILY, 0x00be_9920, crate::shader::static_pass::setup_be9920(e); words this);
    typed_call!(crate::shader::FAMILY, 0x00be_ac70, crate::shader::static_pass::setup_beac70(e); words this);
    if (e.global::<u32>(SHADER_MODEL_011F91C0) as i32) < 2 {
        typed_call!(crate::shader::FAMILY, 0x00be_a040, crate::shader::static_pass::setup_bea040(e); words this);
    } else {
        typed_call!(crate::shader::FAMILY, 0x00bf_66c0, crate::shader::static_pass::setup_bf66c0(e); words this);
        typed_call!(crate::shader::FAMILY, 0x00be_bd20, crate::shader::static_pass::setup_bebd20(e); words this);
        typed_call!(crate::shader::FAMILY, 0x00bf_0720, crate::shader::static_pass::setup_bf0720(e); words this);
        typed_call!(crate::shader::FAMILY, 0x00bf_8f70, crate::shader::static_pass::setup_bf8f70(e); words this);
        typed_call!(crate::shader::FAMILY, 0x00bf_96b0, crate::shader::static_pass::setup_bf96b0(e); words this);
        typed_call!(crate::shader::FAMILY, 0x00bf_bf60, crate::shader::static_pass::setup_bfbf60(e); words this);
        typed_call!(crate::shader::FAMILY, 0x00bf_c860, crate::shader::static_pass::setup_bfc860(e); words this);
        typed_call!(crate::shader::FAMILY, 0x00c0_1020, crate::shader::static_pass::setup_c01020(e); words this);
        typed_call!(crate::shader::FAMILY, 0x00c0_17c0, crate::shader::static_pass::setup_c017c0(e); words this);
        typed_call!(crate::shader::FAMILY, 0x00c0_1c20, crate::shader::static_pass::setup_c01c20(e); words this);
        typed_call!(crate::shader::FAMILY, 0x00c0_1f60, crate::shader::static_pass::setup_c01f60(e); words this);
        typed_call!(crate::shader::FAMILY, 0x00c0_0be0, crate::shader::static_pass::setup_c00be0(e); words this);
        typed_call!(crate::shader::FAMILY, 0x00c0_2340, crate::shader::static_pass::setup_c02340(e); words this);
    }
    true
}

fn set_pass_render_state(e: &mut Engine, index: u32, state: u32, value: u32) {
    let shader = e.mem.u32(SHADERS_TABLE + 4 * index);
    if e.mem.u32(shader + 0x30) == 0 {
        let block = typed_call!(
            crate::shader::FAMILY,
            0x00e7_f5d0,
            crate::shader::d3d_render_state_group::render_state_group_get_free(e)
        );
        e.mem.set_u32(shader + 0x30, block);
    }
    let block = e.mem.u32(shader + 0x30);
    typed_call!(
        crate::shader::FAMILY,
        0x00e7_f430,
        crate::shader::d3d_render_state_group::render_state_group_set_state(
            e,
            Ptr::new(block),
            state,
            value,
            1u8,
        )
    );
}

// Typed from 00b7a870
/// Configures shader textures, render states, and texture stage address modes for `pass`.
pub fn fn_00b7a870(e: &mut Engine, pass: u32) {
    let mut shaders = [0u32; 4];
    for (slot, kind) in shaders.iter_mut().zip([1u32, 0xe, 0xf, 0xd]) {
        *slot = typed_call!(
            crate::shader::FAMILY,
            0x00b5_5560,
            crate::shader::manager::get_shader(e, kind)
        )
        .addr();
    }
    let (first, second) = if pass.wrapping_sub(0x24e) <= 3 {
        (0x7cu32, 0x80u32)
    } else {
        (0x84, 0x88)
    };
    for &shader in &shaders {
        if shader != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_63d0,
                crate::havok::bodies::ref_assign(
                    e,
                    Ptr::new(shader + 0x30),
                    Ptr::new(shader + first)
                )
            );
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_63d0,
                crate::havok::bodies::ref_assign(
                    e,
                    Ptr::new(shader + 0x34),
                    Ptr::new(shader + second)
                )
            );
        }
    }
    if pass.wrapping_sub(0x24e) > 3 {
        let model = e.global::<u32>(SHADER_MODEL_011F91C0) as i32;
        if model >= 2 {
            typed_call!(
                crate::shader::FAMILY,
                0x00c0_2ce0,
                crate::shader::post_process::select_pass(e, pass)
            );
        } else if model == 1 {
            typed_call!(
                crate::shader::FAMILY,
                0x00c0_2f70,
                crate::shader::post_process::set_masks(e, pass)
            );
        }
    }
    if pass >= SHADER_SLOT_COUNT {
        return;
    }
    set_pass_render_state(e, pass, 0x1c, 0);
    if e.mem.u8(FLAG_011F941C) & 1 != 0 {
        set_pass_render_state(e, pass, 0xa8, 0);
    } else {
        let value = if (0x1e2..=0x1e6).contains(&pass)
            || pass.wrapping_sub(0x1ec) <= 2
            || pass.wrapping_sub(0x154) <= 0x23
        {
            0xf
        } else if pass == 0x2d6 || pass == 0x2d7 || pass == 0x14 || pass == 0x15 {
            8
        } else if pass.wrapping_sub(1) <= 4 {
            0
        } else if pass.wrapping_sub(6) <= 2 {
            0xf
        } else if pass == 9 {
            0
        } else {
            7
        };
        let shader = e.mem.u32(SHADERS_TABLE + 4 * pass);
        typed_call!(
            crate::shader::FAMILY,
            0x00b7_1a10,
            crate::shader::pass_settings::set_render_state(
                e,
                Ptr::new(shader),
                0xa8u32,
                value,
                0u32
            )
        );
    }
    if e.global::<u32>(MODE_011F91B8) == 6 {
        for (state, value) in [(0x34u32, 1u32), (0x38, 8), (0x37, 7), (0x35, 1), (0x36, 1)] {
            set_pass_render_state(e, pass, state, value);
        }
    }
    if pass == 0x235 {
        let x = e.mem.u32(0x011a_d850);
        let y = e.mem.u32(0x011a_d854);
        let z = e.mem.u32(0x011a_d858);
        e.mem.set_u32(0x011f_a2f0, x);
        let w = e.mem.u32(0x011a_d85c);
        e.mem.set_u32(0x011f_a2f4, y);
        e.mem.set_u32(0x011f_a2f8, z);
        e.mem.set_u32(0x011f_a2fc, w);
        return;
    }
    let slot = SHADERS_TABLE + 4 * pass;
    let mut shader = e.mem.u32(slot);
    let mut stage = 0;
    while stage < e.mem.u32(shader + 0x18) {
        let entry = e.mem.u32(e.mem.u32(shader + 0x24) + 4 * stage);
        if entry != 0 {
            let object = e.mem.u32(entry + 8);
            if object != 0 && object != e.global::<u32>(SKIPPED_STAGE_011F9534) && stage != 7 {
                typed_call!(
                    crate::shader::FAMILY,
                    0x00e7_de90,
                    crate::shader::state::set_address_modes(e, Ptr::new(entry), 3u32)
                );
            }
        }
        shader = e.mem.u32(slot);
        stage += 1;
    }
}

const FOG_PROPS: u32 = 0x010b_abec;
const WORLD_VIEW_PROJ_TRANSPOSE: u32 = 0x010a_1e50;
const FVARS0: u32 = 0x010b_b0ac;
const ENTRY_DATA_01011584: u32 = 0x0101_1584;

fn make_constant_map(e: &mut Engine, this: u32, holder: u32, kind: u32) {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x44u32)
    );
    let map = if block == 0 {
        0
    } else {
        let owner = e.mem.u32(this + 0x18);
        typed_call!(
            crate::shader::FAMILY,
            0x00b7_e330,
            crate::shader::d3d_fragment_shader::constant_map_construct(
                e,
                Ptr::new(block),
                Ptr::new(owner),
                kind,
            )
        )
        .addr()
    };
    let old = e.mem.u32(holder);
    if old != map {
        if old != 0 {
            release_ni_object(e, old);
        }
        e.mem.set_u32(holder, map);
        if map != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![map + 4]);
        }
    }
}

// Typed from 00bc5a80
/// Allocates missing pixel and vertex shader constant maps and registers their fog and transform entries.
pub fn fn_00bc5a80(e: &mut Engine, this: Ptr) {
    let shader = this.addr();
    if e.mem.u32(shader + 0x30) == 0 {
        make_constant_map(e, shader, shader + 0x30, 2);
        let map = e.mem.u32(shader + 0x30);
        e.vcall(
            map,
            8,
            &args![
                FOG_PROPS,
                0x1000_0007u32,
                0u32,
                0u32,
                1u32,
                ENTRY_DATA_01011584,
                0x10u32,
                4u32,
                shader + 0x98,
                0u32
            ],
        );
    }
    if e.mem.u32(shader + 0x34) == 0 {
        make_constant_map(e, shader, shader + 0x34, 0);
        let map = e.mem.u32(shader + 0x34);
        e.vcall(
            map,
            0x68,
            &args![
                WORLD_VIEW_PROJ_TRANSPOSE,
                0x2000_0009u32,
                0u32,
                ENTRY_DATA_01011584,
                0u32,
                0u32,
                0u32,
                0u32
            ],
        );
        let map = e.mem.u32(shader + 0x34);
        e.vcall(
            map,
            8,
            &args![
                FVARS0,
                0x1000_0007u32,
                0u32,
                4u32,
                1u32,
                ENTRY_DATA_01011584,
                0x10u32,
                4u32,
                shader + 0x88,
                0u32
            ],
        );
    }
}

// Typed from 00be0870
/// Runs base shader initialization and, on success, invokes virtual slots `+0x12c`, `+0x134`, and `+0x130`.
pub fn fn_00be0870(e: &mut Engine, this: Ptr) -> bool {
    let ok = typed_call!(
        FAMILY,
        0x00e8_0570,
        super::forward::forward_shader_interface_initialize(e, this.addr())
    );
    if ok & 0xff == 0 {
        return false;
    }
    for slot in [0x12cu32, 0x134, 0x130] {
        e.vcall(this.addr(), slot, &args![]);
    }
    true
}

/// Registered native functions for `unplaced-b-016` (37 entries).
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_9d00, fn_00aa9d00(u32)),
        entry!(0x00aa_9d10, fn_00aa9d10(u32)),
        entry!(0x00aa_9d20, fn_00aa9d20(u32, u32)),
        entry!(0x00aa_9d30, fn_00aa9d30(Ptr, Ptr)),
        entry!(0x00aa_9e50, fn_00aa9e50(Ptr, Ptr, Ptr)),
        entry!(0x00aa_9ef0, fn_00aa9ef0(Ptr, i32)),
        entry!(0x00aa_9f50, fn_00aa9f50(Ptr, i32)),
        entry!(0x00aa_9fb0, fn_00aa9fb0(u32)),
        entry!(0x00aa_a0d0, fn_00aaa0d0(u32, u32)),
        entry!(0x00aa_a310, fn_00aaa310(u32, u32) -> u32),
        entry!(0x00aa_a660, fn_00aaa660(Ptr, Ptr)),
        entry!(0x00aa_a730, fn_00aaa730(u32) -> bool),
        entry!(0x00ad_5a80, fn_00ad5a80(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ad_61e0, fn_00ad61e0(u32, u32) -> u32),
        entry!(0x00ad_6800, fn_00ad6800(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ad_6d30, fn_00ad6d30(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ad_6e20, fn_00ad6e20(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ad_6f40, fn_00ad6f40(Ptr) -> Ptr),
        entry!(0x00af_3c40, fn_00af3c40(Ptr, Ptr) -> i32),
        entry!(0x00af_3fd0, fn_00af3fd0(Ptr) -> bool),
        entry!(0x00af_e830, fn_00afe830(u32, u32, u32)),
        entry!(0x00af_eac0, fn_00afeac0(Ptr, Ptr) -> u32),
        entry!(0x00af_ecd0, fn_00afecd0(Ptr, u32, u32, u32, Ptr) -> u32),
        entry!(0x00af_ede0, fn_00afede0(Ptr, u32, u32, u32, Ptr) -> u32),
        entry!(0x00b0_1360, fn_00b01360(u32, u32, u32, u32, u32)),
        entry!(0x00b0_2ef0, fn_00b02ef0(Ptr) -> Ptr),
        entry!(0x00b0_3b30, fn_00b03b30(Ptr)),
        entry!(0x00b6_31d0, fn_00b631d0(Ptr)),
        entry!(0x00b6_3320, fn_00b63320(u32, u32) -> u32),
        entry!(0x00b7_9de0, fn_00b79de0(Ptr)),
        entry!(0x00b7_a170, fn_00b7a170(Ptr) -> bool),
        entry!(0x00b7_a380, fn_00b7a380() -> Ptr),
        entry!(0x00b7_a6f0, fn_00b7a6f0(Ptr, u32, u32) -> u32),
        entry!(0x00b7_a730, fn_00b7a730(Ptr) -> bool),
        entry!(0x00b7_a870, fn_00b7a870(u32)),
        entry!(0x00bc_5a80, fn_00bc5a80(Ptr)),
        entry!(0x00be_0870, fn_00be0870(Ptr) -> bool),
    ]
}
