use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

const ADD_REFERENCE: u32 = 0x00c9_0510;

// Typed from 00dd04d0
pub fn adding_an_entity_also_fills_a_free_base_slot_while_the_chain_is_short(
    e: &mut Engine,
    this: Ptr,
    entity: Ptr,
) {
    let this = this.addr();
    let size = e.mem.i32(this + 0x3c);
    let slot = this
        .wrapping_add((size as u32).wrapping_mul(4))
        .wrapping_add(0x14);
    if size < 2 && e.mem.u32(slot) == 0 {
        e.mem.set_u32(slot, entity.addr());
        e.call(ADD_REFERENCE, &args![entity]);
    }
    let array = this + 0x38;
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let at = e
        .mem
        .u32(array)
        .wrapping_add(e.mem.u32(array + 4).wrapping_mul(4));
    e.mem.set_u32(at, entity.addr());
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    e.call(ADD_REFERENCE, &args![entity]);
}
