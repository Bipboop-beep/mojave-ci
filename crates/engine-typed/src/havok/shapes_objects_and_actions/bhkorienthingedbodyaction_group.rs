use super::BhkOrientHingedBodyAction;
use engine_core::prelude::*;

fn swap_cinfo_words(e: &mut Engine, cinfo: u32) {
    for index in 0..10 {
        let address = cinfo + 0x10 + 4 * index;
        let word = e.mem.u32(address);
        e.mem.set_u32(address, word.swap_bytes());
    }
}

// Typed from 00cb8590
pub fn bhk_orient_hinged_body_action_load_binary(
    e: &mut Engine,
    this: Ptr<BhkOrientHingedBodyAction>,
    stream: Ptr,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_6790, crate::havok::unary_action::load_binary(e, crate::word_as(this), crate::word_as(stream)); words this, stream);
    if e.mem.u8(stream.addr() + 0x1e5) != 1 {
        let cinfo = e.with_stack(4, |e, created| {
            e.vcall(this.addr(), 0xb4, &args![created]).u32()
        });
        swap_cinfo_words(e, cinfo);
    }
}

// Typed from 00cb8610
pub fn bhk_orient_hinged_body_action_save_binary(
    e: &mut Engine,
    this: Ptr<BhkOrientHingedBodyAction>,
    stream: Ptr,
) {
    let cinfo = e.with_stack(4, |e, created| {
        e.vcall(this.addr(), 0xb4, &args![created]).u32()
    });
    if e.mem.u8(stream.addr() + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_68b0, crate::havok::unary_action::save_binary(e, crate::word_as(this), crate::word_as(stream)); words this, stream);
    if e.mem.u8(stream.addr() + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
    }
}
