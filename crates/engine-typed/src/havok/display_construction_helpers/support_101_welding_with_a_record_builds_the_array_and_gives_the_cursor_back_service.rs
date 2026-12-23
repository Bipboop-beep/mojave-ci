use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const RECORD_TEMPLATE: u32 = 0x0126_8370;

// Typed from 00dde760
pub fn welding_with_a_record_builds_the_array_and_gives_the_cursor_back(
    e: &mut Engine,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    arg_4: u32,
) {
    // The exe's frame: the array `{data, size, capacity and flags, cursor}` at `+0x10` and the
    // record at `+0x20` (16 words from `01268370`, then `arg_2`).
    e.with_stack(0x80, |e, frame| {
        let f = frame.addr();
        for word in 0..16 {
            let value = e.mem.u32(RECORD_TEMPLATE + 4 * word);
            e.mem.set_u32(f + 0x20 + 4 * word, value);
        }
        e.mem.set_u32(f + 0x60, arg_2);
        e.mem.set_u32(f + 0x10, 0);
        e.mem.set_u32(f + 0x14, 0);
        e.mem.set_u32(f + 0x18, 0x8000_0000);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let cursor = e.mem.u32(router);
        e.mem.set_u32(router, cursor.wrapping_add(0x80));
        e.mem.set_u32(f + 0x10, cursor);
        e.mem.set_u32(f + 0x18, 0x8000_0001);
        e.mem.set_u32(f + 0x1c, cursor);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let capacity = e.mem.u32(f + 0x18) & 0x3fff_ffff;
        if e.mem.u32(f + 0x14) == capacity {
            let allocator = e.mem.u32(router.wrapping_add(0x10));
            typed_call!(FAMILY,0x00c9_0940, crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(f + 0x10), 0x50u32 as i32));
        }
        let slot = e
            .mem
            .u32(f + 0x14)
            .wrapping_mul(0x50)
            .wrapping_add(e.mem.u32(f + 0x10));
        if slot != 0 {
            typed_call!(FAMILY,0x00dd_ea00, crate::havok::display_construction_helpers::support_101_the_record_copy_moves_seventeen_words_and_returns_this_dispatch::the_record_copy_moves_seventeen_words_and_returns_this(e, Ptr::new(slot), Ptr::<()>::new(f + 0x20)))
                .cast::<()>();
        }
        let size = e.mem.u32(f + 0x14);
        e.mem.set_u32(f + 0x14, size.wrapping_add(1));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_dcd0, crate::havok::mesh_agents::hkpmeshweldingutility_convex_pairs::hkp_mesh_welding_utility_compute_welding_info_multi_shape(e,crate::word_as(RECORD_TEMPLATE),crate::word_as(arg_1),crate::word_as(arg_3),crate::word_as(f + 0x10),crate::word_as(arg_4)));
        let saved = e.mem.u32(f + 0x1c);
        if saved == e.mem.u32(f + 0x10) {
            e.mem.set_u32(f + 0x14, 0);
        }
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, saved);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        let capacity = e.mem.u32(f + 0x18);
        e.mem.set_u32(f + 0x14, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(f + 0x10);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & 0x3fff_ffff).wrapping_mul(0x50)],
            );
        }
    });
}
