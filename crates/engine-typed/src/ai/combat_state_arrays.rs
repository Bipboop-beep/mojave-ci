use engine_core::prelude::*;
use engine_core::types::{BSSimpleArray};
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};


/// The calls of one `BSSimpleArray<T, 1024>::SetSize` instance.
struct ArrayInstance {
    /// Empties the array (`thiscall(shrink)`).
    release: u32,
    /// Reallocates (`thiscall(size, kept)`).
    reallocate: u32,
    /// Constructs elements (`thiscall(first, count)`).
    construct: u32,
    /// Destroys elements (`thiscall(first, count)`).
    destroy: u32,
    /// The element size.
    stride: u32,
}

/// `BSSimpleArray<T, 1024>::SetSize` with `instance`'s calls (the shape of `006f2290`).
fn simple_array_set_size(
    e: &mut Engine,
    this: Ptr<BSSimpleArray>,
    size: u32,
    shrink: u8,
    instance: &ArrayInstance,
) {
    let element = |e: &Engine, index: u32| {
        e.get(this, BSSimpleArray::pBuffer)
            .wrapping_add(index.wrapping_mul(instance.stride))
    };
    if size == 0 {
        e.call(instance.release, &args![this, u32::from(shrink)]);
    } else if size > e.get(this, BSSimpleArray::iReservedSize) {
        if e.get(this, BSSimpleArray::iReservedSize) == 0 {
            let buffer = e.vcall(this.addr(), 0x4, &args![size]).u32();
            e.set(this, BSSimpleArray::pBuffer, buffer);
            e.set(this, BSSimpleArray::iReservedSize, size);
        } else {
            let used = e.get(this, BSSimpleArray::iSize);
            e.call(instance.reallocate, &args![this, size, used]);
            e.set(this, BSSimpleArray::iReservedSize, size);
        }
        let used = e.get(this, BSSimpleArray::iSize);
        let start = element(e, used);
        e.call(
            instance.construct,
            &args![this, start, size.wrapping_sub(used)],
        );
        e.set(this, BSSimpleArray::iSize, size);
    } else if size < e.get(this, BSSimpleArray::iSize) {
        let used = e.get(this, BSSimpleArray::iSize);
        let start = element(e, size);
        e.call(
            instance.destroy,
            &args![this, start, used.wrapping_sub(size)],
        );
        e.set(this, BSSimpleArray::iSize, size);
        if shrink != 0 && size <= e.get(this, BSSimpleArray::iReservedSize) >> 2 {
            e.call(instance.reallocate, &args![this, size, size]);
            e.set(this, BSSimpleArray::iReservedSize, size);
        }
    } else {
        let used = e.get(this, BSSimpleArray::iSize);
        let start = element(e, used);
        e.call(
            instance.construct,
            &args![this, start, size.wrapping_sub(used)],
        );
        e.set(this, BSSimpleArray::iSize, size);
    }
}

// Typed from 009a32a0
/// `BSSimpleArray<PathingCoverLocation, 1024>::SetSize` (by its element size 0x54 and its
/// callers; `thiscall`, `RET 8`): size 0 empties the array (`006dbde0` with `shrink`);
/// growing past the reservation allocates through slot 4 (empty array) or reallocates
/// (`006dbfc0`), then constructs the new elements (`006dbe40`); shrinking destroys the
/// elements past `size` (`006dbee0`) and, with `shrink` and at most a quarter of the
/// reservation in use, reallocates to `size`.
pub fn fn_009a32a0(e: &mut Engine, this: Ptr<BSSimpleArray>, size: u32, shrink: u8) {
    let instance = ArrayInstance {
        release: 0x006d_bde0,
        reallocate: 0x006d_bfc0,
        construct: 0x006d_be40,
        destroy: 0x006d_bee0,
        stride: 0x54,
    };
    simple_array_set_size(e, this, size, shrink, &instance);
}

// Typed from 009a3480
/// `BSSimpleArray<..., 1024>::SetSize` for 8-byte elements (the unreachable cover
/// locations; `thiscall`, `RET 8`): as `009a32a0` with `008454f0`, `006a2770`, `009a3950`
/// and `0072ba80`.
pub fn fn_009a3480(e: &mut Engine, this: Ptr<BSSimpleArray>, size: u32, shrink: u8) {
    let instance = ArrayInstance {
        release: 0x0084_54f0,
        reallocate: 0x006a_2770,
        construct: 0x009a_3950,
        destroy: 0x0072_ba80,
        stride: 8,
    };
    simple_array_set_size(e, this, size, shrink, &instance);
}

// Typed from 009a3610
/// `BSSimpleArray<..., 1024>::SetSize` for 0x14-byte elements (the unreachable locations;
/// `thiscall`, `RET 8`): as `009a32a0` with `008454f0`, `009a3c50`, `009a3a80` and
/// `0072ba80`.
pub fn fn_009a3610(e: &mut Engine, this: Ptr<BSSimpleArray>, size: u32, shrink: u8) {
    let instance = ArrayInstance {
        release: 0x0084_54f0,
        reallocate: 0x009a_3c50,
        construct: 0x009a_3a80,
        destroy: 0x0072_ba80,
        stride: 0x14,
    };
    simple_array_set_size(e, this, size, shrink, &instance);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x009a_32a0, fn_009a32a0(Ptr<BSSimpleArray>, u32, u8)),
        entry!(0x009a_3480, fn_009a3480(Ptr<BSSimpleArray>, u32, u8)),
        entry!(0x009a_3610, fn_009a3610(Ptr<BSSimpleArray>, u32, u8)),
    ]
}
