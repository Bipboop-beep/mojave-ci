use engine_core::prelude::*;

// Typed from 00dda740
pub fn hk_display_serialize_o_stream_write_transform(
    e: &mut Engine,
    this: Ptr,
    transform: u32,
) -> u32 {
    e.with_stack(0x80, |e, block| {
        let b = (block.addr() + 0xf) & !0xf;
        let row = load_vec(e, transform);
        store_vec(e, b + 0x30, row);
        for word in 0..4 {
            let value = e.mem.u32(transform + 0x30 + 4 * word);
            e.mem.set_u32(b + 0x10 + 4 * word, value);
        }
        let row = load_vec(e, transform + 0x10);
        store_vec(e, b + 0x40, row);
        let row = load_vec(e, transform + 0x20);
        store_vec(e, b + 0x50, row);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_26e0, crate::havok::operations::hk_quaternion_set(e,crate::word_as(b + 0x20),crate::word_as(b + 0x30)));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0b00, crate::havok::operations::hk_oarchive_write_array_float32(e,crate::word_as(this),crate::word_as(b + 0x10),crate::word_as(3u32)));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0b00, crate::havok::operations::hk_oarchive_write_array_float32(e,crate::word_as(this),crate::word_as(b + 0x20),crate::word_as(4u32)); registers this, b + 0x20, 4u32)
            .u32()
    })
}

use crate::havok::box_contacts::hkpballgun_geometry::store_vec;

use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
