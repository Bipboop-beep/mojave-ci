//! `hkArray` of 16-byte elements as the tree nodes' pointer and word arrays use it (the code at
//! `0066d9e0` to `0066db70`): the append, the release through the thread's allocator, the
//! elements' constructor and the allocator's free slot.

use super::{world, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

const ELEMENT_CONSTRUCT: u32 = 0x004a_3f10;
/// The capacity word's flag bit 31: the array does not own its buffer.
const DONT_DEALLOCATE: u32 = 0x8000_0000;
const ELEMENT_SIZE: u32 = 0x10;

// Typed from 0066d9e0
/// Appends one 16-byte element to the array at `this` (data `+0`, size `+4`): when the size equals
/// the capacity (`0062a100`) it grows the array first (`00c90940`), then constructs the element at
/// `data + size * 16` from `value` ([`construct_elements`] with a count of 1) and increments the
/// size. Answers `this`.
pub fn append_element(e: &mut Engine, this: Ptr, allocator: u32, value: u32) -> Ptr {
    let base = this.addr();
    let capacity = typed_call!(
        crate::havok::FAMILY,
        0x0062_a100,
        crate::havok::arrays::word_capacity(e, crate::word_as(this))
    );
    if e.mem.u32(base.wrapping_add(4)) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            world::reserve_more(e, Ptr::new(allocator), this, ELEMENT_SIZE as i32)
        );
    }
    let element = (e.mem.u32(base.wrapping_add(4)) << 4).wrapping_add(e.mem.u32(base));
    typed_call!(
        FAMILY,
        0x0066_db30,
        construct_elements(e, element, 1, value, 0)
    );
    let size = e.mem.u32(base.wrapping_add(4));
    e.mem.set_u32(base.wrapping_add(4), size.wrapping_add(1));
    this
}

// Typed from 0066dab0
/// Asks `004a4840` (on a zeroed byte on its stack, with `this`) for the allocator and releases the
/// array through it ([`release`]).
pub fn release_with_allocator(e: &mut Engine, this: Ptr) {
    let allocator = e.with_stack(4, |e, byte| {
        e.mem.set_u8(byte.addr(), 0);
        typed_call!(
            crate::forms::FAMILY,
            0x004a_4840,
            crate::forms::lifecycle::query_thread_memory_router(
                e,
                crate::word_as(byte),
                crate::word_as(this)
            )
        )
    });
    typed_call!(FAMILY, 0x0066_dae0, release(e, this, allocator));
}

// Typed from 0066dae0
/// The array's release (data `+0`, capacity and flags `+8`): destroys the elements (`0062a120`);
/// unless the capacity word has bit 31 set, frees the buffer through `allocator` ([`free_block`]
/// with the data and the capacity, `0062a100`); then clears the data and sets the capacity word to
/// `0x80000000`.
pub fn release(e: &mut Engine, this: Ptr, allocator: u32) {
    let base = this.addr();
    typed_call!(
        crate::havok::FAMILY,
        0x0062_a120,
        crate::havok::arrays::clear_words(e, crate::word_as(this))
    );
    if e.mem.u32(base.wrapping_add(8)) & DONT_DEALLOCATE == 0 {
        let capacity = typed_call!(
            crate::havok::FAMILY,
            0x0062_a100,
            crate::havok::arrays::word_capacity(e, crate::word_as(this))
        );
        let data = e.mem.u32(base);
        typed_call!(
            FAMILY,
            0x0066_db70,
            free_block(e, Ptr::new(allocator), data, capacity)
        );
    }
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base.wrapping_add(8), DONT_DEALLOCATE);
}

// Typed from 0066db30
/// Constructs `count` 16-byte elements from `first` on (signed count), each with `value`
/// (`004a3f10`); the fourth word, a tag byte, is not read.
pub fn construct_elements(e: &mut Engine, first: u32, count: i32, value: u32, _tag: u32) {
    let mut index = 0i32;
    while index < count {
        let element = ((index as u32) << 4).wrapping_add(first);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f10,
            crate::cell_refs::decal_picks::fn_004a3f10(
                e,
                crate::word_as(element),
                crate::word_as(value)
            )
        );
        index += 1;
    }
}

// Typed from 0066db70
/// Calls the allocator's slot 0x10 with `first` and `count * 16` (`count << 4`); its answer is
/// passed on.
pub fn free_block(e: &mut Engine, this: Ptr, first: u32, count: u32) -> u32 {
    e.vcall(this.addr(), 0x10, &args![first, count << 4]).u32()
}

// Typed from 0062a0b0
pub fn release_words(e: &mut Engine, this: Ptr, allocator: Ptr) {
    typed_call!(FAMILY, 0x0062_a120, clear_words(e, this));
    let capacity = this.addr().wrapping_add(8);
    if e.mem.u32(capacity) & DONT_DEALLOCATE == 0 {
        let reserved = typed_call!(FAMILY, 0x0062_a100, word_capacity(e, this));
        let block = e.mem.u32(this.addr());
        typed_call!(
            FAMILY,
            0x0062_a160,
            free_words(e, allocator, block, reserved)
        );
    }
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(capacity, DONT_DEALLOCATE);
}

// Typed from 0062a100
pub fn word_capacity(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(8)) & 0x3fff_ffff
}

// Typed from 0062a120
pub fn clear_words(e: &mut Engine, this: Ptr) {
    let block = e.mem.u32(this.addr());
    let length = this.addr().wrapping_add(4);
    let count = e.mem.u32(length);
    typed_call!(engine_core::typed::leaf::FAMILY,0x0040_fbe0,engine_core::typed::leaf::nothing(e); words block,count,0u32);
    e.mem.set_u32(length, 0);
}

// Typed from 0062a160
pub fn free_words(e: &mut Engine, this: Ptr, block: u32, count: u32) {
    e.vcall(this.addr(), 0x10, &args![block, count << 2]);
}
