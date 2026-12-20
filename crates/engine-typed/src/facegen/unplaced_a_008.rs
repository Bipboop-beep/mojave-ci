//! Native rewrites of the FaceGen SDK vector support functions in `0065e1a0`..=`0065f0c0`
//! (`unplaced-a-008`): checked iterator equality, checked and unwrapped copies for 0x1c- and
//! 0x58-byte morph records, element allocators, range/element/scalar-deleting/member destructors
//! for 8-, 0xc-, 0x1c-, 0x20-, 0x2c-, 0x34-, 0x38- and 0x58-byte records, and `operator=` for
//! the 6-byte and 1-byte vectors.
//!
//! **Floats.** Only `0065eb60` and `0065eb90` touch a float: each copies the single `+0` scale
//! word through the x87 stack (`FLD`/`FSTP`), which preserves finite values and quiets signaling
//! NaNs ([`x87_quiet_bits`]).

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ret};

/// Vector field offsets: allocator at `+8`, `_Myfirst` at `+0xc`, `_Mylast` at `+0x10`,
/// `_Myend` at `+0x14`.
const VECTOR_ALLOCATOR: u32 = 0x8;
const VECTOR_FIRST: u32 = 0xc;
const VECTOR_LAST: u32 = 0x10;
const VECTOR_END: u32 = 0x14;

/// `std::bad_alloc` throw info pointer in `.rdata`.
const BAD_ALLOC_THROW_INFO: u32 = 0x0114_0ef8;

/// Unconverted translation callees reached by address.
const VERTEX_VECTOR_DESTRUCT: u32 = 0x0065_c6a0;
const VECTOR_BASE_DESTRUCT: u32 = 0x0065_cfb0;
const BYTE_VECTOR_TIDY: u32 = 0x0065_7f60;
const BYTE_VECTOR_SIZE: u32 = 0x0065_cc50;

// Typed from 0065e1a0
/// Checked iterator `operator==` (`thiscall`, one word): validates container ownership (`005ca4f0`,
/// `004b0460`), reporting invalid parameters (`00ec7c56`), then compares the element pointers at `+4`.
pub fn iterator_equals(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let has_container = typed_call!(
        crate::scripts::FAMILY,
        0x005c_a4f0,
        crate::scripts::commands::a::fn_005ca4f0(e, this)
    );
    if !has_container
        || !typed_call!(
            crate::scene::FAMILY,
            0x004b_0460,
            crate::scene::containers::pointer_equals(e, this, other)
        )
    {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_7c56,
            crate::crt::runtime::invalid_parameter_noinfo(e)
        );
    }
    e.mem.u32(this.addr().wrapping_add(4)) == e.mem.u32(other.addr().wrapping_add(4))
}

/// Shared checked `std::copy` wrapper for morph records (`0065e1f0`, `0065e260`).
fn checked_morph_copy(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    copy_inner: fn(&mut Engine, u32, u32, u32, u32, u32, u32) -> u32,
) -> u32 {
    e.with_stack(0x18, |e, frame| {
        let ebp = frame.addr().wrapping_add(4);
        let first_at = ebp.wrapping_add(8);
        let last_at = ebp.wrapping_add(0xc);
        let destination_at = ebp.wrapping_add(0x10);
        e.mem.set_u32(first_at, first);
        e.mem.set_u32(last_at, last);
        e.mem.set_u32(destination_at, destination);
        e.mem.set_u8(ebp.wrapping_sub(1), 0);
        let tag = typed_call!(
            super::FAMILY,
            0x0065_e750,
            iterator_tag_entry(e, &args![destination_at, first_at, destination_at]);
            words destination_at, first_at, destination_at
        )
        .u8();
        e.mem.set_u8(ebp.wrapping_sub(2), tag);
        let zero = u32::from(e.mem.u8(ebp.wrapping_sub(1)));
        let tag = u32::from(e.mem.u8(ebp.wrapping_sub(2)));
        let category_at = typed_call!(
            super::FAMILY,
            0x0065_fd70,
            super::vectors::first_word(e, ebp.wrapping_sub(3), first_at, destination_at)
        );
        let category = u32::from(e.mem.u8(category_at));
        let dest = e.mem.u32(destination_at);
        let last = typed_call!(
            super::FAMILY,
            0x0065_fe40,
            super::vectors::unwrap(e, last_at)
        );
        let first = typed_call!(
            super::FAMILY,
            0x0065_fe40,
            super::vectors::unwrap(e, first_at)
        );
        copy_inner(e, first, last, dest, category, tag, zero)
    })
}

// Typed from 0065e1f0
/// Checked `std::copy` for 0x1c-byte EGM morph records (`cdecl`), forwarding to `0065e760`.
pub fn copy_1c_checked(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    checked_morph_copy(e, first, last, destination, |e, a, b, c, d, f, g| {
        typed_call!(super::FAMILY, 0x0065_e760, copy_1c(e, a, b, c, d, f, g))
    })
}

// Typed from 0065e260
/// Checked `std::copy` for 0x58-byte EGT morph records (`cdecl`), forwarding to `0065e7c0`.
pub fn copy_58_checked(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    checked_morph_copy(e, first, last, destination, |e, a, b, c, d, f, g| {
        typed_call!(super::FAMILY, 0x0065_e7c0, copy_58(e, a, b, c, d, f, g))
    })
}

/// Shared `std::_Destroy_range` wrapper fetching the iterator category tag (`0065e750`).
fn destroy_range_with_tag(
    e: &mut Engine,
    first: u32,
    last: u32,
    allocator: u32,
    destroy_range_fn: fn(&mut Engine, u32, u32, u32, u32),
) {
    e.with_stack(8, |e, arguments| {
        let first_at = arguments.addr();
        let last_at = first_at.wrapping_add(4);
        e.mem.set_u32(first_at, first);
        e.mem.set_u32(last_at, last);
        let tag = typed_call!(
            super::FAMILY,
            0x0065_e750,
            iterator_tag_entry(e, &args![first_at, first_at, last_at]);
            words first_at, first_at, last_at
        )
        .u8();
        let last = e.mem.u32(last_at);
        let first = e.mem.u32(first_at);
        destroy_range_fn(e, first, last, allocator, u32::from(tag));
    });
}

// Typed from 0065e2d0
/// `std::_Destroy_range` for 0xc-byte elements (`cdecl`), dispatching to `0065e820`.
pub fn destroy_range_c(e: &mut Engine, first: u32, last: u32, allocator: u32) {
    destroy_range_with_tag(e, first, last, allocator, |e, f, l, a, t| {
        typed_call!(super::FAMILY, 0x0065_e820, destroy_each_c(e, f, l, a, t));
    });
}

/// Shared `std::_Allocate(count, hint)` checking `u32::MAX / count < element` and throwing
/// `std::bad_alloc` on overflow before calling `operator new(count * element)`.
fn allocate_elements(e: &mut Engine, count: u32, element: u32) -> u32 {
    if count != 0 && u32::MAX / count < element {
        e.with_stack(0xc, |e, exception| {
            let _: Ptr = typed_call!(
                crate::lockfree::FAMILY,
                0x0044_d6c0,
                crate::lockfree::library::bad_alloc_construct(e, exception, 0)
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x00ec_7894,
                crate::dispatch::runtime_objects::cxx_throw_exception(
                    e,
                    exception.addr(),
                    Ptr::new(BAD_ALLOC_THROW_INFO)
                )
            );
        });
    }
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, count.wrapping_mul(element))
    )
    .addr()
}

// Typed from 0065e310
/// `std::_Allocate` for 0xc-byte elements (`cdecl`, two words; hint unread).
pub fn allocate_c(e: &mut Engine, count: u32, _hint: u32) -> u32 {
    allocate_elements(e, count, 0xc)
}

// Typed from 0065e360
/// `std::_Destroy_range` for 8-byte elements (`cdecl`), dispatching to `0065e850`.
pub fn destroy_range_8(e: &mut Engine, first: u32, last: u32, allocator: u32) {
    destroy_range_with_tag(e, first, last, allocator, |e, f, l, a, t| {
        typed_call!(super::FAMILY, 0x0065_e850, destroy_each_8(e, f, l, a, t));
    });
}

// Typed from 0065e3a0
/// `std::_Allocate` for 8-byte elements (`cdecl`, two words; hint unread).
pub fn allocate_8(e: &mut Engine, count: u32, _hint: u32) -> u32 {
    allocate_elements(e, count, 8)
}

// Typed from 0065e3f0
/// `std::_Destroy_range` for 0x20-byte elements (`cdecl`), dispatching to `0065e880`.
pub fn destroy_range_20(e: &mut Engine, first: u32, last: u32, allocator: u32) {
    destroy_range_with_tag(e, first, last, allocator, |e, f, l, a, t| {
        typed_call!(super::FAMILY, 0x0065_e880, destroy_each_20(e, f, l, a, t));
    });
}

// Typed from 0065e430
/// `std::_Allocate` for 0x20-byte elements (`cdecl`, two words; hint unread).
pub fn allocate_20(e: &mut Engine, count: u32, _hint: u32) -> u32 {
    allocate_elements(e, count, 0x20)
}

// Typed from 0065e480
/// `std::_Destroy_range` for 0x2c-byte elements (`cdecl`), dispatching to `0065e8b0`.
pub fn destroy_range_2c(e: &mut Engine, first: u32, last: u32, allocator: u32) {
    destroy_range_with_tag(e, first, last, allocator, |e, f, l, a, t| {
        typed_call!(super::FAMILY, 0x0065_e8b0, destroy_each_2c(e, f, l, a, t));
    });
}

// Typed from 0065e4c0
/// `std::_Allocate` for 0x2c-byte elements (`cdecl`, two words; hint unread).
pub fn allocate_2c(e: &mut Engine, count: u32, _hint: u32) -> u32 {
    allocate_elements(e, count, 0x2c)
}

// Typed from 0065e510
/// `std::_Destroy_range` for 0x34-byte elements (`cdecl`), dispatching to `0065e8e0`.
pub fn destroy_range_34(e: &mut Engine, first: u32, last: u32, allocator: u32) {
    destroy_range_with_tag(e, first, last, allocator, |e, f, l, a, t| {
        typed_call!(super::FAMILY, 0x0065_e8e0, destroy_each_34(e, f, l, a, t));
    });
}

// Typed from 0065e550
/// `std::_Allocate` for 0x34-byte elements (`cdecl`, two words; hint unread).
pub fn allocate_34(e: &mut Engine, count: u32, _hint: u32) -> u32 {
    allocate_elements(e, count, 0x34)
}

// Typed from 0065e5a0
/// `std::_Destroy_range` for 0x38-byte elements (`cdecl`), dispatching to `0065e910`.
pub fn destroy_range_38(e: &mut Engine, first: u32, last: u32, allocator: u32) {
    destroy_range_with_tag(e, first, last, allocator, |e, f, l, a, t| {
        typed_call!(super::FAMILY, 0x0065_e910, destroy_each_38(e, f, l, a, t));
    });
}

// Typed from 0065e5e0
/// `std::_Allocate` for 0x38-byte elements (`cdecl`, two words; hint unread).
pub fn allocate_38(e: &mut Engine, count: u32, _hint: u32) -> u32 {
    allocate_elements(e, count, 0x38)
}

// Typed from 0065e630
/// `std::_Destroy_range` for 0x1c-byte elements (`cdecl`), dispatching to `0065e940`.
pub fn destroy_range_1c(e: &mut Engine, first: u32, last: u32, allocator: u32) {
    destroy_range_with_tag(e, first, last, allocator, |e, f, l, a, t| {
        typed_call!(super::FAMILY, 0x0065_e940, destroy_each_1c(e, f, l, a, t));
    });
}

// Typed from 0065e670
/// `std::_Allocate` for 0x1c-byte elements (`cdecl`, two words; hint unread).
pub fn allocate_1c(e: &mut Engine, count: u32, _hint: u32) -> u32 {
    allocate_elements(e, count, 0x1c)
}

// Typed from 0065e6c0
/// `std::_Destroy_range` for 0x58-byte elements (`cdecl`), dispatching to `0065e970`.
pub fn destroy_range_58(e: &mut Engine, first: u32, last: u32, allocator: u32) {
    destroy_range_with_tag(e, first, last, allocator, |e, f, l, a, t| {
        typed_call!(super::FAMILY, 0x0065_e970, destroy_each_58(e, f, l, a, t));
    });
}

// Typed from 0065e700
/// `std::_Allocate` for 0x58-byte elements (`cdecl`, two words; hint unread).
pub fn allocate_58(e: &mut Engine, count: u32, _hint: u32) -> u32 {
    allocate_elements(e, count, 0x58)
}

// Typed from 0065e750
/// Empty iterator-tag helper (`cdecl`, variable unread stack words): returns the top byte of
/// the first word (`ECX`, or 0 when omitted) in `AL`.
pub fn iterator_tag_entry(_e: &mut Engine, words: &[u32]) -> Ret {
    let ecx = words.first().copied().unwrap_or(0);
    Ret {
        eax: u32::from(ecx.to_be_bytes()[0]),
        ..Ret::default()
    }
}

/// Shared `std::_Copy_opt` computing the signed-truncated end pointer and unwrapping destination.
fn copy_opt_elements(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    element: u32,
    copy_each: fn(&mut Engine, u32, u32, u32, u32, u32, u32) -> u32,
) -> u32 {
    let count = (last.wrapping_sub(first) as i32).wrapping_div(element as i32);
    let end = (count.wrapping_mul(element as i32) as u32).wrapping_add(destination);
    e.with_stack(0x1c, |e, frame| {
        let ebp = frame.addr().wrapping_add(8);
        let dest_at = ebp.wrapping_add(0x10);
        e.mem.set_u32(dest_at, destination);
        e.mem.set_u8(ebp.wrapping_sub(5), 0);
        e.mem.set_u8(ebp.wrapping_sub(6), 0);
        let byte_5 = u32::from(e.mem.u8(ebp.wrapping_sub(5)));
        let byte_6 = u32::from(e.mem.u8(ebp.wrapping_sub(6)));
        let byte_7 = u32::from(e.mem.u8(ebp.wrapping_sub(7)));
        let unwrapped = typed_call!(
            super::FAMILY,
            0x0065_fe40,
            super::vectors::unwrap(e, dest_at)
        );
        copy_each(e, first, last, unwrapped, byte_7, byte_6, byte_5);
    });
    end
}

// Typed from 0065e760
/// `std::_Copy_opt` for 0x1c-byte elements (`cdecl`, six words), forwarding to `0065ea80`.
pub fn copy_1c(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag_1: u32,
    _tag_2: u32,
    _tag_3: u32,
) -> u32 {
    copy_opt_elements(e, first, last, destination, 0x1c, |e, a, b, c, d, f, g| {
        typed_call!(
            super::FAMILY,
            0x0065_ea80,
            copy_each_1c(e, a, b, c, d, f, g)
        )
    })
}

// Typed from 0065e7c0
/// `std::_Copy_opt` for 0x58-byte elements (`cdecl`, six words), forwarding to `0065eac0`.
pub fn copy_58(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag_1: u32,
    _tag_2: u32,
    _tag_3: u32,
) -> u32 {
    copy_opt_elements(e, first, last, destination, 0x58, |e, a, b, c, d, f, g| {
        typed_call!(
            super::FAMILY,
            0x0065_eac0,
            copy_each_58(e, a, b, c, d, f, g)
        )
    })
}

/// Shared range-destruction loop invoking an allocator's `destroy(p)` for each element.
fn destroy_loop(
    e: &mut Engine,
    first: u32,
    last: u32,
    allocator: u32,
    element: u32,
    destroy_item_fn: fn(&mut Engine, Ptr, u32),
) {
    let mut cursor = first;
    while cursor != last {
        destroy_item_fn(e, Ptr::new(allocator), cursor);
        cursor = cursor.wrapping_add(element);
    }
}

// Typed from 0065e820
/// Range destructor loop for 0xc-byte elements (`cdecl`), calling `0065e9a0` per element.
pub fn destroy_each_c(e: &mut Engine, first: u32, last: u32, allocator: u32, _tag: u32) {
    destroy_loop(e, first, last, allocator, 0xc, |e, alloc, p| {
        typed_call!(
            super::FAMILY,
            0x0065_e9a0,
            allocator_destroy_plain(e, alloc, p)
        );
    });
}

// Typed from 0065e850
/// Range destructor loop for 8-byte elements (`cdecl`), calling `0065e9a0` per element.
pub fn destroy_each_8(e: &mut Engine, first: u32, last: u32, allocator: u32, _tag: u32) {
    destroy_loop(e, first, last, allocator, 8, |e, alloc, p| {
        typed_call!(
            super::FAMILY,
            0x0065_e9a0,
            allocator_destroy_plain(e, alloc, p)
        );
    });
}

// Typed from 0065e880
/// Range destructor loop for 0x20-byte elements (`cdecl`), calling `0065e9c0` per element.
pub fn destroy_each_20(e: &mut Engine, first: u32, last: u32, allocator: u32, _tag: u32) {
    destroy_loop(e, first, last, allocator, 0x20, |e, alloc, p| {
        typed_call!(
            super::FAMILY,
            0x0065_e9c0,
            allocator_destroy_20(e, alloc, p)
        );
    });
}

// Typed from 0065e8b0
/// Range destructor loop for 0x2c-byte elements (`cdecl`), calling `0065e9e0` per element.
pub fn destroy_each_2c(e: &mut Engine, first: u32, last: u32, allocator: u32, _tag: u32) {
    destroy_loop(e, first, last, allocator, 0x2c, |e, alloc, p| {
        typed_call!(
            super::FAMILY,
            0x0065_e9e0,
            allocator_destroy_2c(e, alloc, p)
        );
    });
}

// Typed from 0065e8e0
/// Range destructor loop for 0x34-byte elements (`cdecl`), calling `0065ea00` per element.
pub fn destroy_each_34(e: &mut Engine, first: u32, last: u32, allocator: u32, _tag: u32) {
    destroy_loop(e, first, last, allocator, 0x34, |e, alloc, p| {
        typed_call!(
            super::FAMILY,
            0x0065_ea00,
            allocator_destroy_34(e, alloc, p)
        );
    });
}

// Typed from 0065e910
/// Range destructor loop for 0x38-byte elements (`cdecl`), calling `0065ea20` per element.
pub fn destroy_each_38(e: &mut Engine, first: u32, last: u32, allocator: u32, _tag: u32) {
    destroy_loop(e, first, last, allocator, 0x38, |e, alloc, p| {
        typed_call!(
            super::FAMILY,
            0x0065_ea20,
            allocator_destroy_38(e, alloc, p)
        );
    });
}

// Typed from 0065e940
/// Range destructor loop for 0x1c-byte elements (`cdecl`), calling `0065ea40` per element.
pub fn destroy_each_1c(e: &mut Engine, first: u32, last: u32, allocator: u32, _tag: u32) {
    destroy_loop(e, first, last, allocator, 0x1c, |e, alloc, p| {
        typed_call!(
            super::FAMILY,
            0x0065_ea40,
            allocator_destroy_1c(e, alloc, p)
        );
    });
}

// Typed from 0065e970
/// Range destructor loop for 0x58-byte elements (`cdecl`), calling `0065ea60` per element.
pub fn destroy_each_58(e: &mut Engine, first: u32, last: u32, allocator: u32, _tag: u32) {
    destroy_loop(e, first, last, allocator, 0x58, |e, alloc, p| {
        typed_call!(
            super::FAMILY,
            0x0065_ea60,
            allocator_destroy_58(e, alloc, p)
        );
    });
}

// Typed from 0065e9a0
/// Allocator `destroy(p)` for trivial 8- and 0xc-byte elements (`thiscall`), calling `0040fbe0`.
pub fn allocator_destroy_plain(e: &mut Engine, _this: Ptr, p: u32) {
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words p);
}

// Typed from 0065e9c0
/// Allocator `destroy(p)` for 0x20-byte elements (`thiscall`), calling `0065eb00`.
pub fn allocator_destroy_20(e: &mut Engine, _this: Ptr, p: u32) {
    typed_call!(super::FAMILY, 0x0065_eb00, destroy_one_20(e, p));
}

// Typed from 0065e9e0
/// Allocator `destroy(p)` for 0x2c-byte elements (`thiscall`), calling `0065eb10`.
pub fn allocator_destroy_2c(e: &mut Engine, _this: Ptr, p: u32) {
    typed_call!(super::FAMILY, 0x0065_eb10, destroy_one_2c(e, p));
}

// Typed from 0065ea00
/// Allocator `destroy(p)` for 0x34-byte elements (`thiscall`), calling `0065eb20`.
pub fn allocator_destroy_34(e: &mut Engine, _this: Ptr, p: u32) {
    typed_call!(super::FAMILY, 0x0065_eb20, destroy_one_34(e, p));
}

// Typed from 0065ea20
/// Allocator `destroy(p)` for 0x38-byte elements (`thiscall`), calling `0065eb30`.
pub fn allocator_destroy_38(e: &mut Engine, _this: Ptr, p: u32) {
    typed_call!(super::FAMILY, 0x0065_eb30, destroy_one_38(e, p));
}

// Typed from 0065ea40
/// Allocator `destroy(p)` for 0x1c-byte elements (`thiscall`), calling `0065eb40`.
pub fn allocator_destroy_1c(e: &mut Engine, _this: Ptr, p: u32) {
    typed_call!(super::FAMILY, 0x0065_eb40, destroy_one_1c(e, p));
}

// Typed from 0065ea60
/// Allocator `destroy(p)` for 0x58-byte elements (`thiscall`), calling `0065eb50`.
pub fn allocator_destroy_58(e: &mut Engine, _this: Ptr, p: u32) {
    typed_call!(super::FAMILY, 0x0065_eb50, destroy_one_58(e, p));
}

/// Shared element-wise forward assignment loop returning the destination end pointer.
fn assign_loop(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    element: u32,
    assign_item_fn: fn(&mut Engine, Ptr, Ptr) -> Ptr,
) -> u32 {
    let mut source = first;
    let mut target = destination;
    while source != last {
        let _ = assign_item_fn(e, Ptr::new(target), Ptr::new(source));
        target = target.wrapping_add(element);
        source = source.wrapping_add(element);
    }
    target
}

// Typed from 0065ea80
/// Forward assignment loop for 0x1c-byte EGM morph records (`cdecl`), calling `0065eb60`.
pub fn copy_each_1c(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag_1: u32,
    _tag_2: u32,
    _tag_3: u32,
) -> u32 {
    assign_loop(e, first, last, destination, 0x1c, |e, to, from| {
        typed_call!(super::FAMILY, 0x0065_eb60, assign_1c(e, to, from))
    })
}

// Typed from 0065eac0
/// Forward assignment loop for 0x58-byte EGT morph records (`cdecl`), calling `0065eb90`.
pub fn copy_each_58(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag_1: u32,
    _tag_2: u32,
    _tag_3: u32,
) -> u32 {
    assign_loop(e, first, last, destination, 0x58, |e, to, from| {
        typed_call!(super::FAMILY, 0x0065_eb90, assign_58(e, to, from))
    })
}

// Typed from 0065eb00
/// `std::_Destroy` for a 0x20-byte element (`cdecl`), calling `0065ec10(p, 0)`.
pub fn destroy_one_20(e: &mut Engine, p: u32) {
    let _ = typed_call!(
        super::FAMILY,
        0x0065_ec10,
        deleting_destruct_20(e, Ptr::new(p), 0)
    );
}

// Typed from 0065eb10
/// `std::_Destroy` for a 0x2c-byte element (`cdecl`), calling `0065ec40(p, 0)`.
pub fn destroy_one_2c(e: &mut Engine, p: u32) {
    let _ = typed_call!(
        super::FAMILY,
        0x0065_ec40,
        deleting_destruct_2c(e, Ptr::new(p), 0)
    );
}

// Typed from 0065eb20
/// `std::_Destroy` for a 0x34-byte element (`cdecl`), calling `0065ec70(p, 0)`.
pub fn destroy_one_34(e: &mut Engine, p: u32) {
    let _ = typed_call!(
        super::FAMILY,
        0x0065_ec70,
        deleting_destruct_34(e, Ptr::new(p), 0)
    );
}

// Typed from 0065eb30
/// `std::_Destroy` for a 0x38-byte element (`cdecl`), calling `0065eca0(p, 0)`.
pub fn destroy_one_38(e: &mut Engine, p: u32) {
    let _ = typed_call!(
        super::FAMILY,
        0x0065_eca0,
        deleting_destruct_38(e, Ptr::new(p), 0)
    );
}

// Typed from 0065eb40
/// `std::_Destroy` for a 0x1c-byte element (`cdecl`), calling `0065ecd0(p, 0)`.
pub fn destroy_one_1c(e: &mut Engine, p: u32) {
    let _ = typed_call!(
        super::FAMILY,
        0x0065_ecd0,
        deleting_destruct_1c(e, Ptr::new(p), 0)
    );
}

// Typed from 0065eb50
/// `std::_Destroy` for a 0x58-byte element (`cdecl`), calling `0065ed00(p, 0)`.
pub fn destroy_one_58(e: &mut Engine, p: u32) {
    let _ = typed_call!(
        super::FAMILY,
        0x0065_ed00,
        deleting_destruct_58(e, Ptr::new(p), 0)
    );
}

// Typed from 0065eb60
/// 0x1c-byte EGM morph `operator=` (`thiscall`): copies the `+0` float through x87 and assigns
/// the 6-byte vector at `+4` (`0065eed0`). Returns `this`.
pub fn assign_1c(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let scale = x87_quiet_bits(e.mem.u32(other.addr()));
    e.mem.set_u32(this.addr(), scale);
    let _ = typed_call!(
        super::FAMILY,
        0x0065_eed0,
        assign_vector_six(e, this.byte_add(4), other.byte_add(4))
    );
    this
}

// Typed from 0065eb90
/// 0x58-byte EGT morph `operator=` (`thiscall`): copies the `+0` float through x87, copies the
/// words at `+4`, `+8` and `+0xc`, and assigns the three byte vectors at `+0x10` (`0065f0c0`).
pub fn assign_58(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let to = this.addr();
    let from = other.addr();
    let scale = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, scale);
    for offset in [4u32, 8, 0xc] {
        let word = e.mem.u32(from.wrapping_add(offset));
        e.mem.set_u32(to.wrapping_add(offset), word);
    }
    for index in 0..3u32 {
        let offset = index * 0x18 + 0x10;
        let _ = typed_call!(
            super::FAMILY,
            0x0065_f0c0,
            assign_vector_bytes(
                e,
                Ptr::new(to.wrapping_add(offset)),
                Ptr::new(from.wrapping_add(offset))
            )
        );
    }
    this
}

/// Shared scalar deleting destructor: runs `destruct(this)`, frees via `operator delete` when
/// `flags & 1 != 0`, and returns `this`.
fn scalar_deleting_destruct(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
    destruct_item_fn: fn(&mut Engine, Ptr),
) -> Ptr {
    destruct_item_fn(e, this);
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 0065ec10
/// Scalar deleting destructor for a 0x20-byte element (`thiscall`, `0065ed30`). Returns `this`.
pub fn deleting_destruct_20(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destruct(e, this, flags, |e, obj| {
        typed_call!(super::FAMILY, 0x0065_ed30, destruct_20(e, obj));
    })
}

// Typed from 0065ec40
/// Scalar deleting destructor for a 0x2c-byte element (`thiscall`, `0065ed50`). Returns `this`.
pub fn deleting_destruct_2c(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destruct(e, this, flags, |e, obj| {
        typed_call!(super::FAMILY, 0x0065_ed50, destruct_2c(e, obj));
    })
}

// Typed from 0065ec70
/// Scalar deleting destructor for a 0x34-byte element (`thiscall`, `0065ed70`). Returns `this`.
pub fn deleting_destruct_34(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destruct(e, this, flags, |e, obj| {
        typed_call!(super::FAMILY, 0x0065_ed70, destruct_34(e, obj));
    })
}

// Typed from 0065eca0
/// Scalar deleting destructor for a 0x38-byte element (`thiscall`, `0065edd0`). Returns `this`.
pub fn deleting_destruct_38(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destruct(e, this, flags, |e, obj| {
        typed_call!(super::FAMILY, 0x0065_edd0, destruct_38(e, obj));
    })
}

// Typed from 0065ecd0
/// Scalar deleting destructor for a 0x1c-byte element (`thiscall`, `0065ee30`). Returns `this`.
pub fn deleting_destruct_1c(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destruct(e, this, flags, |e, obj| {
        typed_call!(super::FAMILY, 0x0065_ee30, destruct_1c(e, obj));
    })
}

// Typed from 0065ed00
/// Scalar deleting destructor for a 0x58-byte element (`thiscall`, `0065ee50`). Returns `this`.
pub fn deleting_destruct_58(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destruct(e, this, flags, |e, obj| {
        typed_call!(super::FAMILY, 0x0065_ee50, destruct_58(e, obj));
    })
}

// Typed from 0065ed30
/// 0x20-byte element destructor (`thiscall`): destroys the string member at `+4` (`0044a540`).
pub fn destruct_20(e: &mut Engine, this: Ptr) {
    let _ = typed_call!(
        crate::forms::FAMILY,
        0x0044_a540,
        crate::forms::debug_string::destruct(e, this.addr().wrapping_add(4))
    );
}

// Typed from 0065ed50
/// 0x2c-byte element destructor (`thiscall`): destroys the string member at `+0x10` (`0044a540`).
pub fn destruct_2c(e: &mut Engine, this: Ptr) {
    let _ = typed_call!(
        crate::forms::FAMILY,
        0x0044_a540,
        crate::forms::debug_string::destruct(e, this.addr().wrapping_add(0x10))
    );
}

// Typed from 0065ed70
/// 0x34-byte element destructor (`thiscall`): destroys the vector member at `+0x1c` (`0065c6a0`)
/// and then the base string at `+0` (`0044a540`).
pub fn destruct_34(e: &mut Engine, this: Ptr) {
    e.call(
        VERTEX_VECTOR_DESTRUCT,
        &args![this.addr().wrapping_add(0x1c)],
    );
    let _ = typed_call!(
        crate::forms::FAMILY,
        0x0044_a540,
        crate::forms::debug_string::destruct(e, this.addr())
    );
}

// Typed from 0065edd0
/// 0x38-byte element destructor (`thiscall`): destroys the word vector at `+0x20` (`0044a040`)
/// and then the base string at `+0` (`0044a540`).
pub fn destruct_38(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::forms::FAMILY,
        0x0044_a040,
        crate::forms::word_vector::word_vector_destruct(e, this.addr().wrapping_add(0x20))
    );
    let _ = typed_call!(
        crate::forms::FAMILY,
        0x0044_a540,
        crate::forms::debug_string::destruct(e, this.addr())
    );
}

// Typed from 0065ee30
/// 0x1c-byte EGM morph destructor (`thiscall`): destroys its 6-byte vector at `+4` (`0065ee70`).
pub fn destruct_1c(e: &mut Engine, this: Ptr) {
    typed_call!(
        super::FAMILY,
        0x0065_ee70,
        destruct_six_vector(e, this.byte_add(4))
    );
}

// Typed from 0065ee50
/// 0x58-byte EGT morph destructor (`thiscall`): runs `eh vector destructor iterator` (`00ec5fce`)
/// over the three 0x18-byte plane vectors at `+0x10` using `0065f060`.
pub fn destruct_58(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            this.byte_add(0x10),
            0x18,
            3,
            0x0065_f060
        )
    );
}

// Typed from 0065ee70
/// 6-byte vector destructor (`thiscall`): tidies storage (`0065f430`) and destroys its container
/// base (`0065cfb0`).
pub fn destruct_six_vector(e: &mut Engine, this: Ptr) {
    typed_call!(super::FAMILY, 0x0065_f430, super::vectors::tidy(e, this));
    e.call(VECTOR_BASE_DESTRUCT, &args![this]);
}

/// Operations of one `std::vector<T>::operator=` specialization (`0065eed0`, `0065f0c0`).
struct VectorAssignOps {
    size: fn(&mut Engine, Ptr) -> u32,
    capacity: fn(&mut Engine, Ptr) -> u32,
    clear: fn(&mut Engine, Ptr),
    buy: fn(&mut Engine, Ptr, u32) -> bool,
    destroy: fn(&mut Engine, Ptr, u32, u32),
    copy: fn(&mut Engine, u32, u32, u32) -> u32,
    ucopy: fn(&mut Engine, Ptr, u32, u32, u32) -> u32,
    element: u32,
}

/// Shared `std::vector<T>::operator=(other)` matching the exe's branch order and memory reloads.
fn assign_vector(e: &mut Engine, this: Ptr, other: Ptr, ops: &VectorAssignOps) -> Ptr {
    let mine = this.addr();
    let theirs = other.addr();
    if mine == theirs {
        return this;
    }
    if (ops.size)(e, other) == 0 {
        (ops.clear)(e, this);
        return this;
    }
    let other_size = (ops.size)(e, other);
    if other_size <= (ops.size)(e, this) {
        let from = e.mem.u32(theirs.wrapping_add(VECTOR_FIRST));
        let to = e.mem.u32(theirs.wrapping_add(VECTOR_LAST));
        let at = e.mem.u32(mine.wrapping_add(VECTOR_FIRST));
        let end = (ops.copy)(e, from, to, at);
        let old_last = e.mem.u32(mine.wrapping_add(VECTOR_LAST));
        (ops.destroy)(e, this, end, old_last);
        let count = (ops.size)(e, other);
        let new_last = count
            .wrapping_mul(ops.element)
            .wrapping_add(e.mem.u32(mine.wrapping_add(VECTOR_FIRST)));
        e.mem.set_u32(mine.wrapping_add(VECTOR_LAST), new_last);
        return this;
    }
    let other_size = (ops.size)(e, other);
    if other_size <= (ops.capacity)(e, this) {
        let my_size = (ops.size)(e, this);
        let middle = my_size
            .wrapping_mul(ops.element)
            .wrapping_add(e.mem.u32(theirs.wrapping_add(VECTOR_FIRST)));
        let from = e.mem.u32(theirs.wrapping_add(VECTOR_FIRST));
        let at = e.mem.u32(mine.wrapping_add(VECTOR_FIRST));
        let _ = (ops.copy)(e, from, middle, at);
        let to = e.mem.u32(theirs.wrapping_add(VECTOR_LAST));
        let last = e.mem.u32(mine.wrapping_add(VECTOR_LAST));
        let end = (ops.ucopy)(e, this, middle, to, last);
        e.mem.set_u32(mine.wrapping_add(VECTOR_LAST), end);
        return this;
    }
    let old_first = e.mem.u32(mine.wrapping_add(VECTOR_FIRST));
    if old_first != 0 {
        let old_last = e.mem.u32(mine.wrapping_add(VECTOR_LAST));
        (ops.destroy)(e, this, old_first, old_last);
        let bytes = e
            .mem
            .u32(mine.wrapping_add(VECTOR_END))
            .wrapping_sub(e.mem.u32(mine.wrapping_add(VECTOR_FIRST)));
        let count = if ops.element == 1 {
            bytes
        } else {
            (bytes as i32).wrapping_div(ops.element as i32) as u32
        };
        let block = e.mem.u32(mine.wrapping_add(VECTOR_FIRST));
        let allocator = Ptr::new(mine.wrapping_add(VECTOR_ALLOCATOR));
        typed_call!(
            super::FAMILY,
            0x0064_df10,
            super::colours::deallocate(e, allocator, block, count)
        );
    }
    let count = (ops.size)(e, other);
    if (ops.buy)(e, this, count) {
        let from = e.mem.u32(theirs.wrapping_add(VECTOR_FIRST));
        let to = e.mem.u32(theirs.wrapping_add(VECTOR_LAST));
        let at = e.mem.u32(mine.wrapping_add(VECTOR_FIRST));
        let end = (ops.ucopy)(e, this, from, to, at);
        e.mem.set_u32(mine.wrapping_add(VECTOR_LAST), end);
    }
    this
}

const ASSIGN_SIX_OPS: VectorAssignOps = VectorAssignOps {
    size: |e, v| typed_call!(super::FAMILY, 0x0065_7bc0, super::vectors::size_six(e, v)) as u32,
    capacity: |e, v| {
        typed_call!(
            super::FAMILY,
            0x0065_f2e0,
            super::vectors::capacity_six(e, v)
        )
    },
    clear: |e, v| typed_call!(super::FAMILY, 0x0065_f320, super::vectors::clear_b(e, v)),
    buy: |e, v, n| typed_call!(super::FAMILY, 0x0065_f380, super::vectors::buy_six(e, v, n)),
    destroy: |e, v, f, l| {
        typed_call!(
            super::FAMILY,
            0x0065_f400,
            super::vectors::destroy_b(e, v, f, l)
        );
    },
    copy: |e, f, l, d| {
        typed_call!(
            super::FAMILY,
            0x0065_f820,
            super::vectors::copy_b(e, f, l, d)
        )
    },
    ucopy: |e, v, f, l, d| {
        typed_call!(
            super::FAMILY,
            0x0065_f890,
            super::vectors::ucopy_a(e, v, f, l, d)
        )
    },
    element: 6,
};

const ASSIGN_BYTES_OPS: VectorAssignOps = VectorAssignOps {
    size: |e, v| e.call(BYTE_VECTOR_SIZE, &args![v]).u32(),
    capacity: |e, v| {
        typed_call!(
            super::FAMILY,
            0x0065_f4b0,
            super::vectors::capacity_bytes(e, v)
        )
    },
    clear: |e, v| typed_call!(super::FAMILY, 0x0065_f4f0, super::vectors::clear_a(e, v)),
    buy: |e, v, n| {
        typed_call!(
            super::FAMILY,
            0x0065_7ee0,
            super::vectors::reserve_bytes(e, v, n)
        ) != 0
    },
    destroy: |e, v, f, l| {
        typed_call!(
            super::FAMILY,
            0x0065_f2b0,
            super::vectors::destroy_a(e, v, f, l)
        );
    },
    copy: |e, f, l, d| {
        typed_call!(
            super::FAMILY,
            0x0065_f8c0,
            super::vectors::copy_a(e, f, l, d)
        )
    },
    ucopy: |e, v, f, l, d| {
        typed_call!(
            super::FAMILY,
            0x0065_f930,
            super::vectors::ucopy_b(e, v, f, l, d)
        )
    },
    element: 1,
};

// Typed from 0065eed0
/// `std::vector<T>::operator=` for 6-byte morph delta vectors (`thiscall`). Returns `this`.
pub fn assign_vector_six(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    assign_vector(e, this, other, &ASSIGN_SIX_OPS)
}

// Typed from 0065f060
/// Byte vector destructor (`thiscall`): tidies storage (`00657f60`) and destroys its container
/// base (`0065cfb0`).
pub fn destruct_byte_vector(e: &mut Engine, this: Ptr) {
    e.call(BYTE_VECTOR_TIDY, &args![this]);
    e.call(VECTOR_BASE_DESTRUCT, &args![this]);
}

// Typed from 0065f0c0
/// `std::vector<u8>::operator=` for 1-byte EGT plane vectors (`thiscall`). Returns `this`.
pub fn assign_vector_bytes(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    assign_vector(e, this, other, &ASSIGN_BYTES_OPS)
}

/// This batch's registered functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0065_e1a0, iterator_equals(Ptr, Ptr) -> bool),
        entry!(0x0065_e1f0, copy_1c_checked(u32, u32, u32) -> u32),
        entry!(0x0065_e260, copy_58_checked(u32, u32, u32) -> u32),
        entry!(0x0065_e2d0, destroy_range_c(u32, u32, u32)),
        entry!(0x0065_e310, allocate_c(u32, u32) -> u32),
        entry!(0x0065_e360, destroy_range_8(u32, u32, u32)),
        entry!(0x0065_e3a0, allocate_8(u32, u32) -> u32),
        entry!(0x0065_e3f0, destroy_range_20(u32, u32, u32)),
        entry!(0x0065_e430, allocate_20(u32, u32) -> u32),
        entry!(0x0065_e480, destroy_range_2c(u32, u32, u32)),
        entry!(0x0065_e4c0, allocate_2c(u32, u32) -> u32),
        entry!(0x0065_e510, destroy_range_34(u32, u32, u32)),
        entry!(0x0065_e550, allocate_34(u32, u32) -> u32),
        entry!(0x0065_e5a0, destroy_range_38(u32, u32, u32)),
        entry!(0x0065_e5e0, allocate_38(u32, u32) -> u32),
        entry!(0x0065_e630, destroy_range_1c(u32, u32, u32)),
        entry!(0x0065_e670, allocate_1c(u32, u32) -> u32),
        entry!(0x0065_e6c0, destroy_range_58(u32, u32, u32)),
        entry!(0x0065_e700, allocate_58(u32, u32) -> u32),
        (0x0065_e750, iterator_tag_entry as AbiFn),
        entry!(0x0065_e760, copy_1c(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0065_e7c0, copy_58(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0065_e820, destroy_each_c(u32, u32, u32, u32)),
        entry!(0x0065_e850, destroy_each_8(u32, u32, u32, u32)),
        entry!(0x0065_e880, destroy_each_20(u32, u32, u32, u32)),
        entry!(0x0065_e8b0, destroy_each_2c(u32, u32, u32, u32)),
        entry!(0x0065_e8e0, destroy_each_34(u32, u32, u32, u32)),
        entry!(0x0065_e910, destroy_each_38(u32, u32, u32, u32)),
        entry!(0x0065_e940, destroy_each_1c(u32, u32, u32, u32)),
        entry!(0x0065_e970, destroy_each_58(u32, u32, u32, u32)),
        entry!(0x0065_e9a0, allocator_destroy_plain(Ptr, u32)),
        entry!(0x0065_e9c0, allocator_destroy_20(Ptr, u32)),
        entry!(0x0065_e9e0, allocator_destroy_2c(Ptr, u32)),
        entry!(0x0065_ea00, allocator_destroy_34(Ptr, u32)),
        entry!(0x0065_ea20, allocator_destroy_38(Ptr, u32)),
        entry!(0x0065_ea40, allocator_destroy_1c(Ptr, u32)),
        entry!(0x0065_ea60, allocator_destroy_58(Ptr, u32)),
        entry!(0x0065_ea80, copy_each_1c(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0065_eac0, copy_each_58(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0065_eb00, destroy_one_20(u32)),
        entry!(0x0065_eb10, destroy_one_2c(u32)),
        entry!(0x0065_eb20, destroy_one_34(u32)),
        entry!(0x0065_eb30, destroy_one_38(u32)),
        entry!(0x0065_eb40, destroy_one_1c(u32)),
        entry!(0x0065_eb50, destroy_one_58(u32)),
        entry!(0x0065_eb60, assign_1c(Ptr, Ptr) -> Ptr),
        entry!(0x0065_eb90, assign_58(Ptr, Ptr) -> Ptr),
        entry!(0x0065_ec10, deleting_destruct_20(Ptr, u32) -> Ptr),
        entry!(0x0065_ec40, deleting_destruct_2c(Ptr, u32) -> Ptr),
        entry!(0x0065_ec70, deleting_destruct_34(Ptr, u32) -> Ptr),
        entry!(0x0065_eca0, deleting_destruct_38(Ptr, u32) -> Ptr),
        entry!(0x0065_ecd0, deleting_destruct_1c(Ptr, u32) -> Ptr),
        entry!(0x0065_ed00, deleting_destruct_58(Ptr, u32) -> Ptr),
        entry!(0x0065_ed30, destruct_20(Ptr)),
        entry!(0x0065_ed50, destruct_2c(Ptr)),
        entry!(0x0065_ed70, destruct_34(Ptr)),
        entry!(0x0065_edd0, destruct_38(Ptr)),
        entry!(0x0065_ee30, destruct_1c(Ptr)),
        entry!(0x0065_ee50, destruct_58(Ptr)),
        entry!(0x0065_ee70, destruct_six_vector(Ptr)),
        entry!(0x0065_eed0, assign_vector_six(Ptr, Ptr) -> Ptr),
        entry!(0x0065_f060, destruct_byte_vector(Ptr)),
        entry!(0x0065_f0c0, assign_vector_bytes(Ptr, Ptr) -> Ptr),
    ]
}
