//! BSShader: menu link.
use super::FAMILY;
use engine_core::prelude::*;

// Typed from 00bb79e0
pub fn post_link(e: &mut Engine, this: Ptr, stream: u32) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_c6a0,
        crate::nimain::object_net::post_link_object(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let name = e.mem.u32(this.addr().wrapping_add(0x94));
    if name != 0 {
        let texture = this.addr().wrapping_add(0x60);
        typed_call!(FAMILY, 0x00b5_5840, crate::shader::manager::get_texture(e, crate::word_as(name), crate::word_as(1u32), crate::word_as(texture), crate::word_as(0u32), crate::word_as(0u32)); words name, 1u32, texture, 0u32, 0u32);
    }
}
