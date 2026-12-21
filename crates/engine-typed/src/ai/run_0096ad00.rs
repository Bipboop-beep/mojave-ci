use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 0096ad30
/// Sets the capacity of an array of pointers (the engine map gives it no name). The array object
/// (`ECX`) holds the pointer to the elements at `+4`, the capacity at `+8`, the count at `+0xa`
/// and the number of non-null elements at `+0xc`, all three counts being words. A capacity equal
/// to the current one does nothing. A smaller one first drops the elements from the new capacity
/// up to the count (clearing them and counting the non-null ones out) and lowers the count. A
/// new block is then taken from `0096afc0` (none for capacity 0), the elements below the count
/// are copied, the rest cleared, and the old block is given to `004ede70`.
pub fn fn_0096ad30(e: &mut Engine, this: Ptr, new_capacity: u32) {
    let base = this.addr();
    if new_capacity == u32::from(e.mem.u16(base + 8)) {
        return;
    }
    if new_capacity < u32::from(e.mem.u16(base + 0xa)) {
        let mut index = new_capacity as u16;
        while u32::from(index) < u32::from(e.mem.u16(base + 0xa)) {
            let elements = e.mem.u32(base + 4);
            if e.mem.u32(elements + u32::from(index) * 4) != 0 {
                e.mem.set_u32(elements + u32::from(index) * 4, 0);
                let count = e.mem.u16(base + 0xc);
                e.mem.set_u16(base + 0xc, count.wrapping_sub(1));
            }
            index = index.wrapping_add(1);
        }
        e.mem.set_u16(base + 0xa, new_capacity as u16);
    }
    let old = e.mem.u32(base + 4);
    e.mem.set_u16(base + 8, new_capacity as u16);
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
