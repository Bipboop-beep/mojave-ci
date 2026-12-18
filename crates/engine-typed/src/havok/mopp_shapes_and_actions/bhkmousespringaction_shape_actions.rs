use engine_core::prelude::*;

pub(in crate::havok) fn swap_cinfo_words(e: &mut Engine, info: u32) {
    for index in 0..12 {
        let word = e.mem.u32(info + 0x10 + 4 * index);
        e.mem.set_u32(info + 0x10 + 4 * index, word.swap_bytes());
    }
}

// Typed from 00c86e80
pub fn bhk_mouse_spring_action_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_6790, crate::havok::unary_action::load_binary(e, crate::word_as(this), crate::word_as(stream)); words this, stream);
    if e.mem.u8(stream + 0x1e5) != 1 {
        let info = e
            .with_stack(4, |e, created| e.vcall(this.addr(), 0xb4, &args![created]))
            .u32();
        swap_cinfo_words(e, info);
    }
}
