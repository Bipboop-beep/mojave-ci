use crate::havok::shape_queries_and_streams::bhkspringaction_shape_actions::swap_cinfo_words;
use engine_core::prelude::*;

// Typed from 00cc2e50
pub fn bhk_spring_action_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let info = e
        .with_stack(4, |e, created| e.vcall(this.addr(), 0xb4, &args![created]))
        .u32();
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_cinfo_words(e, info);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_aac0,
        crate::havok::actions::bhk_binary_action_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_cinfo_words(e, info);
    }
}
