use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;

fn reserve_at_least(e: &mut Engine, array: u32, needed: i32) {
    let allocator = router_allocator(e);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < needed {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if needed >= doubled { needed } else { doubled };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                1u32 as i32
            )
        );
    }
}

fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

// Typed from 00d468c0
pub fn array_stream_writer_clear(e: &mut Engine, this: Ptr) {
    let w = this.addr();
    let array = e.mem.u32(w + 8);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(w + 0xc, 0);
    let needed = e.mem.u32(array + 4).wrapping_add(1) as i32;
    reserve_at_least(e, array, needed);
    let array = e.mem.u32(w + 8);
    let data = e.mem.u32(array);
    e.mem.set_u8(data.wrapping_add(e.mem.u32(array + 4)), 0);
}
