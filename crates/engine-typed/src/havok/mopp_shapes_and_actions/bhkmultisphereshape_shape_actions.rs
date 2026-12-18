use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00cb7b20
pub fn bhk_multi_sphere_shape_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4d00,
        crate::havok::shape_queries_and_streams::bhkshape_geometry::bhk_shape_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let info = e
        .with_stack(4, |e, created| e.vcall(this.addr(), 0xb4, &args![created]))
        .u32();
    if e.mem.u8(stream + 0x1e5) != 1 {
        let size = e.vcall(this.addr(), 0xa8, &args![]).u32();
        typed_call!(
            FAMILY,
            0x00cf_0930,
            crate::havok::methods::bhk_stream_swap_hk_array(
                e,
                info,
                size as i32,
                Ptr::new(info + 4)
            )
        );
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_0f40,
        crate::havok::shape_queries_and_streams::bhkstream_dispatch::bhk_stream_load_binary(
            e,
            crate::word_as(stream),
            crate::word_as(info + 4)
        )
    );
}
