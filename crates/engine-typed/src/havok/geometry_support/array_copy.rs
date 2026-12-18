use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00e4e420
pub fn copy_constructor_reserves_and_constructs_every_element(
    e: &mut Engine,
    this: Ptr,
    other: u32,
) -> u32 {
    let this = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0bd0,
        crate::havok::operations::hk_string_ptr_hk_string_ptr_ov3(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    );
    let array = this.wrapping_add(4);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array.wrapping_add(4), 0);
    e.mem.set_u32(array.wrapping_add(8), 0x8000_0000);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let old_size = e.mem.i32(array.wrapping_add(4));
    let count = e.mem.i32(other.wrapping_add(8));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let kept = if count > old_size { old_size } else { count };
    let capacity = (e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if count < doubled { doubled } else { count };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                8u32 as i32
            )
        );
    }
    let data = e.mem.u32(array);
    let surplus = old_size.wrapping_sub(count);
    if surplus > 0 {
        let first = data
            .wrapping_add((count as u32).wrapping_mul(8))
            .wrapping_add(4);
        for index in 0..surplus as u32 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_0c00,
                crate::havok::operations::hk_string_ptr_dtor(
                    e,
                    crate::word_as(first.wrapping_add(8 * index))
                )
            );
        }
    }
    let source = e.mem.u32(other.wrapping_add(4));
    let target = e.mem.u32(array);
    for index in 0..kept.max(0) as u32 {
        let bits = e.mem.u32(source.wrapping_add(8 * index));
        e.mem
            .set_u32(target.wrapping_add(8 * index), x87_quiet_bits(bits));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c30,
            crate::havok::operations::hk_string_ptr_operator_assign_ov2(
                e,
                crate::word_as(target.wrapping_add(8 * index).wrapping_add(4)),
                crate::word_as(source.wrapping_add(8 * index).wrapping_add(4))
            )
        );
    }
    let source = e
        .mem
        .u32(other.wrapping_add(4))
        .wrapping_add((kept as u32).wrapping_mul(8));
    let target = e.mem.u32(array).wrapping_add((kept as u32).wrapping_mul(8));
    for index in 0..count.wrapping_sub(kept).max(0) as u32 {
        let to = target.wrapping_add(8 * index);
        // The exe skips a null destination (a placement-new check).
        if to != 0 {
            let bits = e.mem.u32(source.wrapping_add(8 * index));
            e.mem.set_u32(to, x87_quiet_bits(bits));
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_0bd0,
                crate::havok::operations::hk_string_ptr_hk_string_ptr_ov3(
                    e,
                    crate::word_as(to.wrapping_add(4)),
                    crate::word_as(source.wrapping_add(8 * index).wrapping_add(4))
                )
            );
        }
    }
    e.mem.set_i32(array.wrapping_add(4), count);
    this
}
