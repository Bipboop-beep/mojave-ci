use engine_core::prelude::*;
const UNARY_LOAD_BINARY: u32 = 0x00c8_6790;

fn swap_cinfo_words(e: &mut Engine, info: u32) {
    for index in 0..12 {
        let word = e.mem.u32(info + 0x10 + 4 * index);
        e.mem.set_u32(info + 0x10 + 4 * index, word.swap_bytes());
    }
}

// Typed from 00c86e80
pub fn bhk_mouse_spring_action_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(UNARY_LOAD_BINARY, &args![this, stream]);
    if e.mem.u8(stream + 0x1e5) != 1 {
        let info = e
            .with_stack(4, |e, created| e.vcall(this.addr(), 0xb4, &args![created]))
            .u32();
        swap_cinfo_words(e, info);
    }
}
