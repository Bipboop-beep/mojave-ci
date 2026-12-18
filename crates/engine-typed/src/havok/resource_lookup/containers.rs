use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MEMORY_CONTAINER_VTABLE: u32 = 0x010e_b2c4;

// Typed from 00e2dfd0
pub fn find_container_by_name(e: &mut Engine, this: Ptr, name: u32, after: u32) -> u32 {
    let mut index: i32 = 0;
    while after != 0 && index < e.mem.u32(this.addr() + 0x20) as i32 {
        let slot = e
            .mem
            .u32(this.addr() + 0x1c)
            .wrapping_add((index as u32).wrapping_mul(4));
        index += 1;
        if e.mem.u32(slot) == after {
            break;
        }
    }
    while index < e.mem.u32(this.addr() + 0x20) as i32 {
        let list = e.mem.u32(this.addr() + 0x1c);
        let container = e.mem.u32(list.wrapping_add((index as u32).wrapping_mul(4)));
        if name == 0 {
            return container;
        }
        let container_name = e.mem.u32(container + 8) & 0xffff_fffe;
        if engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e, crate::word_as(Ptr::<()>::new(name)), crate::word_as(Ptr::<()>::new(container_name))); registers Ptr::<()>::new(name), Ptr::<()>::new(container_name))
        .i32()
            == 0
        {
            return container;
        }
        index += 1;
    }
    0
}

// Typed from 00e2ebc0
pub fn finish_container(e: &mut Engine, this: Ptr, text: u32) -> Ptr {
    e.mem.set_u32(this.addr(), MEMORY_CONTAINER_VTABLE);
    typed_call!(
        FAMILY,
        0x00cb_0a70,
        crate::havok::fields::hkstringptr_return_self(e, Ptr::new(this.addr() + 8), text)
    );
    if text != 0 && e.mem.u32(this.addr() + 0x20) as i32 > 0 {
        let mut index: u32 = 0;
        loop {
            let list = e.mem.u32(this.addr() + 0x1c);
            let child = e.mem.u32(list.wrapping_add(4 * index));
            index += 1;
            e.mem.set_u32(child + 0xc, this.addr());
            if index as i32 >= e.mem.u32(this.addr() + 0x20) as i32 {
                break;
            }
        }
    }
    this
}
