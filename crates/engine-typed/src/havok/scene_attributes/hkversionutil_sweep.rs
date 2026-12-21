use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dc1230
pub fn the_map_starts_as_zero_zero_minus_one(e: &mut Engine, classes: Ptr, extra: u32) {
    typed_call!(
        FAMILY,
        0x00e0_4d90,
        crate::havok::serialized_blocks::update_class_list(e, classes, extra)
    );
    e.with_stack(0x10, |e, frame| {
        let layout = frame.addr();
        let map = frame.addr() + 4;
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_1670, crate::havok::methods::hk_structure_layout_hk_structure_layout(e,crate::word_as(layout)));
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map + 4, 0);
        e.mem.set_u32(map + 8, 0xffff_ffff);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1fe0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(e,crate::word_as(Ptr::<()>::new(map)),crate::word_as(Ptr::<()>::new(allocator)),crate::word_as(0u32 as i32)));
        let mut index = 0u32;
        let mut class = e.mem.u32(classes.addr());
        while class != 0 {
            typed_call!(
                FAMILY,
                0x00dc_1bb0,
                crate::havok::methods::invoke_map_find_key(e, layout, class, map, 1u32)
            );
            class = e.mem.u32(classes.addr().wrapping_add(4 * (index + 1)));
            index += 1;
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00cb_1a90,
            crate::havok::operations::hk_map_base_u32_clear_and_deallocate(
                e,
                Ptr::new(map),
                Ptr::new(allocator)
            )
        );
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
    });
}
