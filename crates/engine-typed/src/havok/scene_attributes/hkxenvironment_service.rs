use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00e3f3b0
pub fn hkx_environment_set_variable(e: &mut Engine, this: Ptr, name: u32, value: u32) -> u32 {
    let base = this.addr();
    let index = typed_call!(
        FAMILY,
        0x00e3_f230,
        crate::havok::scene_attributes::hkxenvironment_dispatch::hkx_environment_find_variable_by_name(
            e, this, name
        )
    );
    if value == 0 {
        if index == -1 {
            return 1;
        }
        let entry = e
            .mem
            .u32(base + 8)
            .wrapping_add((index as u32).wrapping_mul(8));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c00,
            crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(entry.wrapping_add(4)))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c00,
            crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(entry))
        );
        let count = e.mem.u32(base + 0xc).wrapping_sub(1);
        e.mem.set_u32(base + 0xc, count);
        if count as i32 != index {
            let data = e.mem.u32(base + 8);
            let last = data.wrapping_add(count.wrapping_mul(8));
            let target = data.wrapping_add((index as u32).wrapping_mul(8));
            for word in 0..2 {
                let moved = e.mem.u32(last + 4 * word);
                e.mem.set_u32(target + 4 * word, moved);
            }
        }
        return 0;
    }
    if index != -1 {
        let entry = e
            .mem
            .u32(base + 8)
            .wrapping_add((index as u32).wrapping_mul(8));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c10,
            crate::havok::operations::hk_string_ptr_operator_assign(
                e,
                crate::word_as(entry.wrapping_add(4)),
                crate::word_as(value)
            )
        );
        return 0;
    }
    e.with_stack(8, |e, temporaries| {
        let name_temporary = temporaries.addr();
        let value_temporary = temporaries.addr() + 4;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a60,
            crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(name_temporary))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a60,
            crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(value_temporary))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c10,
            crate::havok::operations::hk_string_ptr_operator_assign(
                e,
                crate::word_as(name_temporary),
                crate::word_as(name)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c10,
            crate::havok::operations::hk_string_ptr_operator_assign(
                e,
                crate::word_as(value_temporary),
                crate::word_as(value)
            )
        );
        let array = base + 8;
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
        if e.mem.u32(array + 4) == capacity {
            let allocator = e.mem.u32(router + 0x10);
            typed_call!(
                FAMILY,
                0x00c9_0940,
                crate::havok::world::reserve_more(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    8u32 as i32
                )
            );
        }
        let size = e.mem.u32(array + 4);
        let entry = e.mem.u32(array).wrapping_add(size.wrapping_mul(8));
        if entry != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_0bd0,
                crate::havok::operations::hk_string_ptr_hk_string_ptr_ov3(
                    e,
                    crate::word_as(entry),
                    crate::word_as(name_temporary)
                )
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_0bd0,
                crate::havok::operations::hk_string_ptr_hk_string_ptr_ov3(
                    e,
                    crate::word_as(entry.wrapping_add(4)),
                    crate::word_as(value_temporary)
                )
            );
        }
        e.mem.set_u32(array + 4, size.wrapping_add(1));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c00,
            crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(value_temporary))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c00,
            crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(name_temporary))
        );
    });
    0
}
