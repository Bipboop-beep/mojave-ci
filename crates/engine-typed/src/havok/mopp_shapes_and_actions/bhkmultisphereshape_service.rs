use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const CAPACITY_MASK: u32 = 0x3fff_ffff;

const EMPTY_CAPACITY: u32 = 0x8000_0000;

const SHAPE_IS_EQUAL: u32 = 0x00c8_4dc0;

// Typed from 00cb8150
pub fn bhk_multi_sphere_shape_is_equal(e: &mut Engine, this: Ptr, other: u32) -> u8 {
    let base = e
        .call(SHAPE_IS_EQUAL, &args![this, other])
        .u32()
        .to_le_bytes()[0];
    if base == 0 {
        return 0;
    }
    e.with_stack(0x20, |e, locals| {
        let first = locals.addr();
        let second = first + 0x10;
        for info in [first, second] {
            e.mem.set_u32(info, 0);
            e.mem.set_u32(info + 4, 0);
            e.mem.set_u32(info + 8, 0);
            e.mem.set_u32(info + 0xc, EMPTY_CAPACITY);
        }
        typed_call!(
            FAMILY,
            0x00cb_7c60,
            crate::havok::mopp_shapes_and_actions::bhkmultisphereshape_dispatch::bhk_multi_sphere_shape_copy_cinfo(
                e, this, first
            )
        );
        typed_call!(
            FAMILY,
            0x00cb_7c60,
            crate::havok::mopp_shapes_and_actions::bhkmultisphereshape_dispatch::bhk_multi_sphere_shape_copy_cinfo(
                e,
                Ptr::new(other),
                second
            )
        );
        let equal = u8::from(typed_call!(
            crate::dispatch::FAMILY,
            0x00cf_08c0,
            crate::dispatch::unplaced_b_g4_b::fn_00cf08c0(
                e,
                Ptr::new(first + 4),
                Ptr::new(second + 4),
            )
        ));
        for (info, reset) in [(second, true), (first, false)] {
            let heap = allocator(e);
            e.mem.set_u32(info + 8, 0);
            let capacity = e.mem.u32(info + 0xc);
            if (capacity as i32) >= 0 {
                let data = e.mem.u32(info + 4);
                e.vcall(heap, 0x10, &args![data, (capacity & CAPACITY_MASK) << 4]);
            }
            if reset {
                e.mem.set_u32(info + 4, 0);
                e.mem.set_u32(info + 0xc, EMPTY_CAPACITY);
            }
        }
        equal
    })
}
