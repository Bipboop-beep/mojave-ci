use engine_core::prelude::*;
use crate::havok::FAMILY;
use engine_core::typed_call;
const NOT_OWNED: u32 = 0x8000_0000;

const RELEASE_FIELD: u32 = 0x00c9_05b0;

fn clear_array(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity as i32 >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}

const CAPACITY_MASK: u32 = 0x3fff_ffff;

fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

// Typed from 00ce5370
pub fn destructor_frees_owned_arrays_and_releases_the_pointers(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    clear_array(e, base + 0x20, 2);
    clear_array(e, base + 0x14, 0x70);
    clear_array(e, base + 8, 0x40);
    for field in [base + 4, base] {
        let pointer = e.mem.u32(field);
        if pointer != 0 {
            e.call(RELEASE_FIELD, &args![pointer]);
        }
        e.mem.set_u32(field, 0);
    }
}
