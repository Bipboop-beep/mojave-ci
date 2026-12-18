use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator as router_allocator;
use crate::havok::serialization_and_statistics::hkstatisticsprocess_dispatch::free_if_owned;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00ddc870
pub fn hk_monitor_stream_string_map_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let allocator = router_allocator(e);
    let size = e.mem.i32(base + 4);
    let data = e.mem.u32(base);
    if size > 0 {
        let mut at = data.wrapping_add(8);
        for _ in 0..size {
            typed_call!(
                FAMILY,
                0x00cb_0c00,
                crate::havok::operations::hk_string_ptr_dtor(e, Ptr::new(at))
            );
            at = at.wrapping_add(0x10);
        }
    }
    let flags = e.mem.u32(base + 8);
    e.mem.set_u32(base + 4, 0);
    free_if_owned(
        e,
        allocator,
        base,
        flags,
        (flags & 0x3fff_ffff).wrapping_shl(4),
    );
    e.mem.set_u32(base + 8, 0x8000_0000);
    e.mem.set_u32(base, 0);
}
