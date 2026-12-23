use crate::crt::low_half;
use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 0096ad30
/// Sets the capacity of an array of pointers.
pub fn fn_0096ad30(e: &mut Engine, this: Ptr, new_capacity: u32) {
    let base = this.addr();
    if new_capacity == u32::from(e.mem.u16(base + 8)) {
        return;
    }
    if new_capacity < u32::from(e.mem.u16(base + 0xa)) {
        let mut index = low_half(new_capacity);
        while u32::from(index) < u32::from(e.mem.u16(base + 0xa)) {
            let elements = e.mem.u32(base + 4);
            if e.mem.u32(elements + u32::from(index) * 4) != 0 {
                e.mem.set_u32(elements + u32::from(index) * 4, 0);
                let count = e.mem.u16(base + 0xc);
                e.mem.set_u16(base + 0xc, count.wrapping_sub(1));
            }
            index = index.wrapping_add(1);
        }
        e.mem.set_u16(base + 0xa, low_half(new_capacity));
    }
    let old = e.mem.u32(base + 4);
    e.mem.set_u16(base + 8, low_half(new_capacity));
    if new_capacity > 0 {
        let capacity = u32::from(e.mem.u16(base + 8));
        let block = typed_call!(
            crate::forms::FAMILY,
            0x0096_afc0,
            crate::forms::methods::allocate_words(e, crate::word_as(capacity))
        )
        .addr();
        e.mem.set_u32(base + 4, block);
        let mut index = 0u16;
        while u32::from(index) < u32::from(e.mem.u16(base + 0xa)) {
            let value = e.mem.u32(old + u32::from(index) * 4);
            let elements = e.mem.u32(base + 4);
            e.mem.set_u32(elements + u32::from(index) * 4, value);
            index = index.wrapping_add(1);
        }
        index = e.mem.u16(base + 0xa);
        while u32::from(index) < u32::from(e.mem.u16(base + 8)) {
            let elements = e.mem.u32(base + 4);
            e.mem.set_u32(elements + u32::from(index) * 4, 0);
            index = index.wrapping_add(1);
        }
    } else {
        e.mem.set_u32(base + 4, 0);
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, crate::word_as(old))
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0096_ad30, fn_0096ad30(Ptr, u32))]
}
