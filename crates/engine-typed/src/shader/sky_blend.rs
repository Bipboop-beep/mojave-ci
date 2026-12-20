//! BSShader: sky blend.
use engine_core::prelude::*;

use super::sky::SkyShaderProperty;
// Typed from 00bae930
pub fn set_texture(e: &mut Engine, this: Ptr<SkyShaderProperty>, texture: u32) {
    super::bs_shader::assign_pointer(
        e,
        this.addr() + SkyShaderProperty::blend_texture.off,
        texture,
    );
}
