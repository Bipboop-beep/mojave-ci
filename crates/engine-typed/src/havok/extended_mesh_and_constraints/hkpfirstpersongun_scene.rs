use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EMPTY_CAPACITY: u32 = 0x8000_0000;

const VTABLE: u32 = 0x010e_c0e4;

const BASE_VTABLE: u32 = 0x0102_e388;

const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

// Typed from 00e466e0
pub fn hkp_first_person_gun_destructor(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u32(me, VTABLE);
    let mut index = 0u32;
    if e.mem.i32(me + 0x18) > 0 {
        loop {
            let listener = e.mem.u32(e.mem.u32(me + 0x14) + 4 * index);
            e.call(REMOVE_REFERENCE, &args![listener]);
            index += 1;
            if index as i32 >= e.mem.i32(me + 0x18) {
                break;
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(me + 0x1c);
    e.mem.set_u32(me + 0x18, 0);
    if capacity as i32 >= 0 {
        let data = e.mem.u32(me + 0x14);
        e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) * 4]);
    }
    e.mem.set_u32(me + 0x14, 0);
    e.mem.set_u32(me + 0x1c, EMPTY_CAPACITY);
    typed_call!(
        FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, Ptr::new(me + 0xc))
    );
    e.mem.set_u32(me, BASE_VTABLE);
}
