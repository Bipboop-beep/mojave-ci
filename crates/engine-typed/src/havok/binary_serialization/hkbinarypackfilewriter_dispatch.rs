use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NOT_OWNED: u32 = 0x8000_0000;

fn release_owned(e: &mut Engine, allocator: u32, data: u32, capacity: u32, element: u32) {
    if capacity & NOT_OWNED == 0 {
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}

fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

const CAPACITY_MASK: u32 = 0x3fff_ffff;

// Typed from 00dbd910
pub fn save_context_destructor(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let allocator = router_allocator(e);
    let count = e.mem.i32(t + 0x44);
    let mut element = e.mem.u32(t + 0x40);
    if count > 0 {
        for _ in 0..count {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e0_28e0,
                crate::havok::components::hk_relocation_info_destructor(e, crate::word_as(element))
            );
            element = element.wrapping_add(0x34);
        }
    }
    let capacity = e.mem.u32(t + 0x48);
    e.mem.set_u32(t + 0x44, 0);
    let data = e.mem.u32(t + 0x40);
    release_owned(e, allocator, data, capacity, 0x34);
    typed_call!(
        FAMILY,
        0x00d8_77d0,
        crate::havok::components::hk_cached_hash_map_dtor(e, Ptr::new(t + 0x30))
    );
    e.mem.set_u32(t + 0x40, 0);
    e.mem.set_u32(t + 0x48, NOT_OWNED);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e0_2c70,
        crate::havok::components::hk_platform_object_writer_destruct(e, crate::word_as(t + 0x20))
    );
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(t + 0x18);
    e.mem.set_u32(t + 0x14, 0);
    let data = e.mem.u32(t + 0x10);
    release_owned(e, allocator, data, capacity, 8);
    e.mem.set_u32(t + 0x10, 0);
    e.mem.set_u32(t + 0x18, NOT_OWNED);
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(t + 0xc);
    e.mem.set_u32(t + 8, 0);
    let data = e.mem.u32(t + 4);
    release_owned(e, allocator, data, capacity, 0x30);
    e.mem.set_u32(t + 0xc, NOT_OWNED);
    e.mem.set_u32(t + 4, 0);
}
