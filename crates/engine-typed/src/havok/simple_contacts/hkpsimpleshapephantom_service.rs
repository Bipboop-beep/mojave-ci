use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

fn copy_pointer_array(e: &mut Engine, from: u32, to: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity_word = e.mem.u32(to + 8);
    let capacity = capacity_word & 0x3fff_ffff;
    let count = e.mem.u32(from + 4);
    if (capacity as i32) < (count as i32) {
        if (capacity_word as i32) >= 0 {
            let old = e.mem.u32(to);
            e.vcall(allocator, 0x10, &args![old, capacity.wrapping_mul(4)]);
        }
        let bytes = count.wrapping_mul(4);
        e.with_stack(4, |e, request| {
            e.mem.set_u32(request.addr(), bytes);
            let data = e.vcall(allocator, 0xc, &args![request]).u32();
            e.mem.set_u32(to, data);
            let granted = e.mem.i32(request.addr());
            e.mem.set_u32(to + 8, (granted / 4) as u32);
        });
    }
    let count = e.mem.u32(from + 4);
    let data = e.mem.u32(to);
    e.mem.set_u32(to + 4, count);
    let source = e.mem.u32(from);
    if (count as i32) > 0 {
        for index in 0..count {
            let word = e.mem.u32(source.wrapping_add(4 * index));
            e.mem.set_u32(data.wrapping_add(4 * index), word);
        }
    }
}

// Typed from 00d1f7e0
pub fn hkp_simple_shape_phantom_clone(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x170u32]).u32();
    e.mem.set_u16(block + 4, 0x170);
    let shape = e.mem.u32(base + 0x10);
    let filter_info = e.mem.u32(base + 0x2c);
    let copy = typed_call!(
        FAMILY,
        0x00d1_f730,
        crate::havok::lifecycle::hkp_shape_phantom_construct(
            e,
            Ptr::new(block),
            shape,
            base + 0xb0,
            filter_info
        )
    )
    .cast::<()>();
    copy_pointer_array(e, base + 0x8c, copy.addr() + 0x8c);
    copy_pointer_array(e, base + 0x98, copy.addr() + 0x98);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_92a0,
        crate::havok::rigid_body::rigid_body_copy_properties(
            e,
            crate::word_as(copy),
            crate::word_as(this)
        )
    );
    copy
}
