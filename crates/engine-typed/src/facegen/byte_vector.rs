//! The byte vector of an EGT morph's planes: its constructor (`00657b50`), its release (`00657f60`)
//! and the allocation of its bytes (`0065fa30`).

use engine_core::prelude::*;
use engine_core::{entry, typed_call, AbiFn};

/// The constructor shape of `00657960`, `00657a80` and `00657b50`: an allocator word made by
/// `006815c0` on a stack word, handed to `0065d3a0`, then `reserve(0)` (`reserve_with`).
fn construct_vector(
    e: &mut Engine,
    this: Ptr,
    reserve_with: fn(&mut Engine, Ptr, u32) -> u8,
) -> Ptr {
    let allocator = e.with_stack(4, |e, slot| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, slot));
        e.mem.u32(slot.addr())
    });
    typed_call!(
        crate::facegen::FAMILY,
        0x0065_d3a0,
        crate::facegen::unplaced_a_007::construct_vector_base(
            e,
            crate::word_as(this),
            crate::word_as(allocator)
        )
    );
    reserve_with(e, this, 0);
    this
}

// Typed from 00657b50
/// Constructs an empty byte vector; answers `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    construct_vector(e, this, |e, this, count| {
        typed_call!(
            crate::facegen::FAMILY,
            0x0065_7ee0,
            crate::facegen::vectors::reserve_bytes(e, crate::word_as(this), crate::word_as(count))
        )
        .into_ret()
        .u8()
    })
}

/// Clears a vector's begin, end and capacity end (+0xc, +0x10, +0x14).
fn clear_vector(e: &mut Engine, this: Ptr) {
    for offset in [0xcu32, 0x10, 0x14] {
        e.mem.set_u32(this.addr().wrapping_add(offset), 0);
    }
}

/// The release shape of `00657d50`, `00657e60` and `00657f60`: with a block (+0xc), `destroy_with`
/// on the range (+0xc to +0x10) and the allocator's (+8) deallocation (`0064df10`) of the
/// capacity (+0x14 - +0xc, over `element` when it is above 1); the three words cleared.
fn release_vector(
    e: &mut Engine,
    this: Ptr,
    destroy_with: impl FnOnce(&mut Engine, u32, u32),
    element: i32,
) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(0xc)) != 0 {
        let last = e.mem.u32(base.wrapping_add(0x10));
        let first = e.mem.u32(base.wrapping_add(0xc));
        destroy_with(e, first, last);
        let end = e.mem.i32(base.wrapping_add(0x14));
        let begin = e.mem.i32(base.wrapping_add(0xc));
        let bytes = end.wrapping_sub(begin);
        let count = if element > 1 {
            bytes.wrapping_div(element)
        } else {
            bytes
        };
        let block = e.mem.u32(base.wrapping_add(0xc));
        typed_call!(
            crate::facegen::FAMILY,
            0x0064_df10,
            crate::facegen::colours::deallocate(
                e,
                crate::word_as(base.wrapping_add(8)),
                crate::word_as(block),
                crate::word_as(count)
            )
        );
    }
    clear_vector(e, this);
}

// Typed from 00657f60
/// Frees a byte vector's storage, its elements destroyed first.
pub fn release(e: &mut Engine, this: Ptr) {
    release_vector(
        e,
        this,
        |e, first, last| {
            typed_call!(
                crate::facegen::FAMILY,
                0x0065_f2b0,
                crate::facegen::vectors::destroy_a(
                    e,
                    crate::word_as(this),
                    crate::word_as(first),
                    crate::word_as(last)
                )
            );
        },
        1,
    );
}

/// `operator new` (`00401000`, cdecl, one word), `std::bad_alloc`'s constructor (`0044d6c0`,
/// thiscall, one word), `_CxxThrowException` (`00ec7894`, two words; it does not return in the
/// game) and `std::bad_alloc`'s throw information (`01140ef8`).
const BAD_ALLOC_THROW_INFO: u32 = 0x0114_0ef8;

/// `std::_Allocate(count, T*)` for one element size: a count of 0 stays 0; when `0xffffffff /
/// count` is below the element size it constructs a `std::bad_alloc` (12 bytes on the stack,
/// message 0) and throws it (which does not return in the game; the code after it is the
/// allocation). Returns `operator new(bytes)`, `bytes` being what `bytes_of` makes of the count.
fn allocate_elements(e: &mut Engine, count: u32, element: u32, bytes_of: fn(u32) -> u32) -> u32 {
    if count != 0 && 0xffff_ffff / count < element {
        e.with_stack(0xc, |e, exception| {
            typed_call!(
                crate::lockfree::FAMILY,
                0x0044_d6c0,
                crate::lockfree::library::bad_alloc_construct(
                    e,
                    crate::word_as(exception),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x00ec_7894,
                crate::dispatch::runtime_objects::cxx_throw_exception(
                    e,
                    crate::word_as(exception),
                    crate::word_as(BAD_ALLOC_THROW_INFO)
                )
            );
        });
    }
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(bytes_of(count)))
    )
    .into_ret()
    .u32()
}

// Typed from 0065fa30
/// `std::_Allocate` for bytes: `count` of them. The second word is never read.
pub fn allocate(e: &mut Engine, count: u32, _unused_2: u32) -> u32 {
    allocate_elements(e, count, 1, |count| count)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0065_7b50, construct(Ptr) -> Ptr),
        entry!(0x0065_7f60, release(Ptr)),
        entry!(0x0065_fa30, allocate(u32, u32) -> u32),
    ]
}
