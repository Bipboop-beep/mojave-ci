//! BSShader: lod stream.
use super::FAMILY;
use engine_core::prelude::*;

// Typed from 00b70260
pub fn load(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00ba_92c0,
        crate::shader::base_property::load(e, crate::word_as(this), crate::word_as(stream))
    );
}

// Typed from 00b70270
pub fn equal(e: &mut Engine, this: Ptr, other: u32) -> bool {
    typed_call!(
        crate::havok::FAMILY,
        0x00c9_a420,
        crate::havok::callbacks::return_false(e, crate::word_as(this), crate::word_as(other))
    )
}

// Typed from 00b70290
pub fn apply(e: &mut Engine, this: Ptr, value: u32) {
    typed_call!(
        FAMILY,
        0x00ba_8aa0,
        crate::shader::creators::copy_to(e, crate::word_as(this), crate::word_as(value))
    );
    e.vcall(this.addr(), 0xc8, &args![value]);
}

// Typed from 00b702b0
pub fn copy(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    typed_call!(
        FAMILY,
        0x00ba_8b10,
        crate::shader::base_property::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    e.vcall(this.addr(), 0xc8, &args![first]);
}
