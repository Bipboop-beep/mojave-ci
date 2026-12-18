use engine_core::prelude::*;

fn release_ni_object(e: &mut Engine, object: u32) {
    let count = e
        .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .i32();
    if count == 0 {
        e.vcall(object, 4, &args![]);
    }
}

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

// Typed from 00ca4520
pub fn a_triangle_is_degenerate_when_two_indices_match(
    e: &mut Engine,
    this: Ptr,
    key: u32,
) -> bool {
    let table = e.mem.u32(this.addr() + 0x98);
    let data = e.mem.u32(table + (key >> 20) * 8);
    let strip_count = e.mem.u16(data + 0x44);
    let mut indices = engine_core::typed_call!(crate::draw::FAMILY, 0x00a7_5f10, crate::draw::shapes::strip_lists(e,crate::word_as(data)); registers data).u32();
    let lengths = e.mem.u32(data + 0x48);
    let mut triangle = key & 0xfffff;
    let mut strip: u16 = 0;
    if strip_count != 0 {
        loop {
            let length = u32::from(e.mem.u16(lengths + u32::from(strip) * 2));
            if triangle < length.wrapping_sub(2) {
                break;
            }
            triangle = triangle.wrapping_add(2u32.wrapping_sub(length));
            indices = indices.wrapping_add(length * 2);
            strip = strip.wrapping_add(1);
            if strip >= strip_count {
                break;
            }
        }
    }
    let at = indices.wrapping_add(triangle.wrapping_mul(2));
    let first = e.mem.u16(at);
    let second = e.mem.u16(at + 2);
    let third = e.mem.u16(at + 4);
    first == second || first == third || second == third
}

// Typed from 00ca4b20
pub fn ni_t_large_array_hk_ni_tri_strips_data_remove_all(e: &mut Engine, this: u32) {
    let mut index = 0u32;
    while index < e.mem.u32(this + 0xc) {
        let entry = e.mem.u32(this + 4).wrapping_add(index.wrapping_mul(8));
        let object = e.mem.u32(entry);
        if object != 0 {
            release_ni_object(e, object);
            e.mem.set_u32(entry, 0);
        }
        e.mem.set_u32(entry + 4, 0);
        index += 1;
    }
    e.mem.set_u32(this + 0x10, 0);
    e.mem.set_u32(this + 0xc, 0);
}
