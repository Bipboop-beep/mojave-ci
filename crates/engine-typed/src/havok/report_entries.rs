//! Eight-byte report entries and the Havok error handler's lookup table.
use super::FAMILY;
use engine_core::{args, typed_call, Engine, Ptr};

// Typed from 00626560
pub fn construct_map(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    typed_call!(FAMILY, 0x0062_6630, empty_map(e, this));
    typed_call!(FAMILY, 0x0062_6600, reserve_map(e, this, source));
    this
}

// Typed from 006265c0
pub fn insert(e: &mut Engine, this: Ptr, key: u32, value: u32) {
    let router = e.with_stack(1, |e, local| {
        typed_call!(
            crate::forms::FAMILY,
            0x004a_4840,
            crate::forms::lifecycle::query_thread_memory_router(e, local, this.addr())
        )
    });
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1870,
        crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(
            e,
            crate::word_as(this),
            crate::word_as(router),
            crate::word_as(key),
            crate::word_as(value)
        )
    );
}

// Typed from 00626600
pub fn reserve_map(e: &mut Engine, this: Ptr, count: u32) {
    let router = e.with_stack(1, |e, local| {
        e.mem.set_u8(local.addr(), 0);
        typed_call!(
            crate::forms::FAMILY,
            0x004a_4840,
            crate::forms::lifecycle::query_thread_memory_router(e, local, this.addr())
        )
    });
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1fe0,
        crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(
            e,
            crate::word_as(this),
            crate::word_as(router),
            crate::word_as(count)
        )
    );
}

// Typed from 00626630
pub fn empty_map(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr().wrapping_add(4), 0);
    e.mem.set_u32(this.addr().wrapping_add(8), u32::MAX);
    this
}

// Typed from 00626660
pub fn element(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    e.mem.u32(this.addr()).wrapping_add(index.wrapping_mul(8))
}

// Typed from 006266f0
pub fn append(e: &mut Engine, this: Ptr, allocator: u32, value: u32) {
    let capacity = typed_call!(FAMILY, 0x0062_a100, super::arrays::word_capacity(e, this));
    let length = this.addr() + 4;
    if e.mem.u32(length) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            super::world::reserve_more(e, Ptr::new(allocator), this, 8)
        );
    }
    let data = e.mem.u32(this.addr());
    let size = e.mem.u32(length);
    let slot = data.wrapping_add(size.wrapping_mul(8));
    typed_call!(FAMILY,0x0062_6800,fill(e, slot, 1i32, value); words slot, 1i32, value; unused 0u32);
    let size = e.mem.u32(length);
    e.mem.set_u32(length, size.wrapping_add(1));
}

// Typed from 006267c0
pub fn copy_entry(e: &mut Engine, destination: u32, source: u32) {
    for offset in [0, 4] {
        let word = e.mem.u32(source + offset);
        e.mem.set_u32(destination + offset, word);
    }
}

// Typed from 00626800
pub fn fill(e: &mut Engine, block: u32, count: i32, value: u32) {
    for index in 0..count {
        let slot = block.wrapping_add((index as u32).wrapping_mul(8));
        let element = typed_call!(
            crate::pathing::FAMILY,
            0x006e_6da0,
            crate::pathing::placement_new::placement_new(e, 8, slot)
        );
        if element != 0 {
            let first = e.mem.u32(value);
            let second = e.mem.u32(value.wrapping_add(4));
            e.mem.set_u32(element, first);
            e.mem.set_u32(element.wrapping_add(4), second);
        }
    }
}
