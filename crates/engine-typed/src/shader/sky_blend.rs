//! BSShader: sky blend.
use engine_core::prelude::*;

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

// Typed from 00bae930
pub fn set_texture(e: &mut Engine, this: Ptr<SkyShaderProperty>, texture: u32) {
    let old = e.get(this, SkyShaderProperty::spBlendTexture);
    if old == texture {
        return;
    }
    if old != 0
        && e.call(IMPORT_INTERLOCKED_DECREMENT, &args![old.wrapping_add(4)])
            .u32()
            == 0
    {
        e.vcall(old, 4, &args![]);
    }
    e.set(this, SkyShaderProperty::spBlendTexture, texture);
    if texture != 0 {
        e.call(
            IMPORT_INTERLOCKED_INCREMENT,
            &args![texture.wrapping_add(4)],
        );
    }
}
