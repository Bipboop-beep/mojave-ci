use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

const IMAGE_SPACE_MANAGER: u32 = 0x011f_91ac;

// Typed from 00b54090
/// The texture of the image space target at `+0x204` of the shader manager's object.
pub fn fn_00b54090(e: &mut Engine) -> u32 {
    let object = e.global::<u32>(IMAGE_SPACE_MANAGER);
    typed_call!(
        crate::shader::FAMILY,
        0x00ba_3780,
        crate::shader::effect_texture::texture(e, crate::word_as(object.wrapping_add(0x204)))
    )
    .into_ret()
    .u32()
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00b5_4090, fn_00b54090() -> u32)]
}
