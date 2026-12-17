use super::shared::allocator;
use super::shared::release_array;
use super::shared::CAPACITY_MASK;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

fn clear_with(e: &mut Engine, heap: u32, array: u32, element_size: u32) {
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            heap,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(element_size)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}

// Typed from 00e3dc50
pub fn destroys_the_elements_and_frees_every_array(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let heap = allocator(e);
    let count = e.mem.u32(base + 0xcc) as i32;
    let data = e.mem.u32(base + 0xc8);
    if count > 0 {
        let mut member = data.wrapping_add(4);
        for _ in 0..count {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_0c00,
                crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(member))
            );
            member = member.wrapping_add(8);
        }
    }
    clear_with(e, heap, base + 0xc8, 8);
    let heap = allocator(e);
    let count = e.mem.u32(base + 0x88) as i32;
    let data = e.mem.u32(base + 0x84);
    if count > 0 {
        let mut element = data;
        for _ in 0..count {
            typed_call!(
                FAMILY,
                0x00df_d440,
                crate::havok::allocator_tables::hk_array_release_2(e, Ptr::new(element))
            );
            element = element.wrapping_add(0x40);
        }
    }
    clear_with(e, heap, base + 0x84, 0x40);
    let heap = allocator(e);
    let count = e.mem.u32(base + 0x7c) as i32;
    let data = e.mem.u32(base + 0x78);
    if count > 0 {
        let mut element = data;
        for _ in 0..count {
            typed_call!(
                FAMILY,
                0x00df_d380,
                crate::havok::allocator_tables::hk_array_release(e, Ptr::new(element))
            );
            element = element.wrapping_add(0x50);
        }
    }
    clear_with(e, heap, base + 0x78, 0x50);
    release_array(e, base + 0x6c, 16);
    release_array(e, base + 0x60, 16);
    release_array(e, base + 0x54, 64);
    release_array(e, base + 0x48, 1);
    release_array(e, base + 0x3c, 2);
    release_array(e, base + 0x30, 4);
    e.mem.set_u32(base + 0x10, 0x010c_6fb0);
    e.mem.set_u32(base, 0x0102_e388);
}
