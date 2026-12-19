use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn array_free(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}

fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

fn array_reserve(e: &mut Engine, array: u32, wanted: i32, element_size: u32) {
    let allocator = router_allocator(e);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let new_capacity = capacity.wrapping_add(capacity).max(wanted);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                new_capacity,
                element_size as i32
            )
        );
    }
}

fn int_array_set_all_with(
    e: &mut Engine,
    this: u32,
    source: u32,
    count: i32,
    convert: impl Fn(u8) -> (u32, u32),
) {
    let array = this + 0xc;
    array_reserve(e, array, count, 8);
    e.mem.set_i32(array + 4, count);
    let mut index = 0i32;
    while index < count {
        let byte = e.mem.u8(source.wrapping_add(index as u32));
        let (low, high) = convert(byte);
        let data = e.mem.u32(array);
        let element = data.wrapping_add((index as u32).wrapping_mul(8));
        e.mem.set_u32(element, low);
        e.mem.set_u32(element + 4, high);
        index += 1;
    }
}

// Typed from 00dca3c0
pub fn int_array_implementation_set_all_ov3(e: &mut Engine, this: u32, source: u32, count: i32) {
    int_array_set_all_with(e, this, source, count, |byte| (u32::from(byte), 0));
}

// Typed from 00dca6b0
pub fn cstring_array_implementation_destruct(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x010d_7244);
    let mut index = 0i32;
    while index < e.mem.i32(this + 0x10) {
        let data = e.mem.u32(this + 0xc);
        let text = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
        typed_call!(
            FAMILY,
            0x00cb_13c0,
            crate::havok::operations::hk_string_str_free(e, Ptr::new(text))
        );
        index += 1;
    }
    array_free(e, this + 0xc, 4);
    e.mem.set_u32(this, 0x010d_62f4);
}
