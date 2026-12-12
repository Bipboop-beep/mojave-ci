//! `fallout_misc/run_00845230.rs`: a `BSScrapArray`'s scalar deleting destructor, the
//! allocation of an 8-byte pair and its initializer, the `BSSimpleArray` constructor, the
//! append that grows a full array, the element initialization loop, the reserve and clear, and
//! the array constructor that goes through JIP LN NVSE's bucket-count patch.
//!
//! Each function keeps the translation's body and call structure: a callee this family holds
//! goes through `typed_call!`, the rest by address with `e.call`. Integer and pointer work only:
//! every function is exact.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::types::BSSimpleArray;
use engine_core::{args, typed_call, Engine};

/// Placement allocation, returns the address.
const PLACEMENT: u32 = 0x006e_6da0;
/// The `BSSimpleArray<OffsetData,1024>` vtable stored by `00845430`.
const SIMPLE_ARRAY_VTABLE: u32 = 0x0107_ed50;
/// The destructor `00845230` runs.

// Typed from 00845230
/// The scalar deleting destructor of the `BSScrapArray<OffsetData,1024>` vtable: runs the
/// destructor and frees on bit 0. Answers `this`.
pub fn fn_00845230(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_4ff0,
        crate::dispatch::operations::bs_scrap_array_destruct(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00845260
/// Allocates a 0x10-byte object and constructs it with `008452e0`; 0 if the allocation
/// failed.
pub fn fn_00845260(e: &mut Engine, _this: Ptr) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x10u32)
    )
    .addr();
    if block == 0 {
        return Ptr::new(0);
    }
    typed_call!(FAMILY, 0x0084_52e0, fn_008452e0(e, Ptr::new(block)))
}

// Typed from 008452e0
/// Runs `007f6900` on `this`; answers `this`.
pub fn fn_008452e0(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::interface::FAMILY,
        0x007f_6900,
        crate::interface::lifecycle::vatsmenu_vats_target(e, crate::word_as(this))
    );
    this
}

// Typed from 00845430
/// The `BSSimpleArray<OffsetData,1024>` constructor: stores its vtable and runs
/// `008453a0(this, 0, 0)`. Answers `this`.
pub fn fn_00845430(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), SIMPLE_ARRAY_VTABLE);
    typed_call!(FAMILY, 0x0084_53a0, fn_008453a0(e, this, 0, 0));
    this
}

// Typed from 00845460
/// Reserves one more element of a `BSSimpleArray` and returns its index.
pub fn fn_00845460(e: &mut Engine, this: Ptr<BSSimpleArray>) -> u32 {
    let t = this.addr();
    if u8::from(typed_call!(
        crate::scene::FAMILY,
        0x0043_8b90,
        crate::scene::helpers::array_is_full(e, crate::word_as(this))
    )) != 0
    {
        if e.get(this, BSSimpleArray::iReservedSize) == 0 {
            let capacity = 4u32;
            let block = e.vcall(t, 4, &args![capacity]).u32();
            e.set(this, BSSimpleArray::pBuffer, block);
            e.set(this, BSSimpleArray::iReservedSize, capacity);
        } else {
            let capacity = typed_call!(
                crate::scene::FAMILY,
                0x009a_3910,
                crate::scene::helpers::array_next_capacity(e, crate::word_as(this))
            );
            let count = e.get(this, BSSimpleArray::iSize);
            typed_call!(
                crate::pathing::FAMILY,
                0x006a_2770,
                crate::pathing::pov_search::reserve_moved(
                    e,
                    crate::word_as(this),
                    crate::word_as(capacity),
                    crate::word_as(count)
                )
            );
            e.set(this, BSSimpleArray::iReservedSize, capacity);
        }
    }
    let count = e.get(this, BSSimpleArray::iSize).wrapping_add(1);
    e.set(this, BSSimpleArray::iSize, count);
    count.wrapping_sub(1)
}

// Typed from 00845300
/// Initializes `count` 8-byte elements starting at `array`.
pub fn fn_00845300(e: &mut Engine, _this: Ptr, array: Ptr, count: u32) {
    for index in 0..count {
        let element = e
            .call(
                PLACEMENT,
                &args![8u32, array.addr().wrapping_add(index.wrapping_mul(8))],
            )
            .u32();
        if element != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x0096_a2d0,
                crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(element))
            );
        }
    }
}

// Typed from 008453a0
/// Clears the array's pointer, count and capacity, reserves `max(capacity, count)`
/// elements and initializes the first `count`.
pub fn fn_008453a0(e: &mut Engine, this: Ptr, capacity: u32, count: u32) {
    let t = this.addr();
    e.mem.set_u32(t + 4, 0);
    e.mem.set_u32(t + 8, 0);
    e.mem.set_u32(t + 0xc, 0);
    let capacity = capacity.max(count);
    if capacity != 0 {
        let block = e.vcall(t, 4, &args![capacity]).u32();
        e.mem.set_u32(t + 4, block);
        e.mem.set_u32(t + 0xc, capacity);
    }
    if count != 0 {
        let array = e.mem.u32(t + 4);
        typed_call!(
            FAMILY,
            0x0084_5300,
            fn_00845300(e, this, Ptr::new(array), count)
        );
        e.mem.set_u32(t + 8, count);
    }
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::abi::AbiFn)> {
    use engine_core::entry;
    vec![
        entry!(0x0084_5230, fn_00845230(Ptr, u32) -> Ptr),
        entry!(0x0084_5260, fn_00845260(Ptr) -> Ptr),
        entry!(0x0084_52e0, fn_008452e0(Ptr) -> Ptr),
        entry!(0x0084_5300, fn_00845300(Ptr, Ptr, u32)),
        entry!(0x0084_53a0, fn_008453a0(Ptr, u32, u32)),
        entry!(0x0084_5430, fn_00845430(Ptr) -> Ptr),
        entry!(0x0084_5460, fn_00845460(Ptr<BSSimpleArray>) -> u32),
    ]
}
