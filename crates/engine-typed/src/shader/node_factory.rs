//! BSShader: node factory.
use super::FAMILY;
use engine_core::prelude::*;

// Typed from 00bc2cb0
pub fn create(e: &mut Engine) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc0)
    );
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        FAMILY,
        0x00bc_2bd0,
        crate::shader::effect_node::construct(e, crate::word_as(block))
    )
    .cast()
}

// Typed from 00bc2d20
pub fn equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if typed_call!(crate::nimain::FAMILY, 0x00a5_e600, crate::nimain::node::is_equal(e, crate::word_as(this), crate::word_as(other)); registers this, other).u8() == 0 {
        return false;
    }
    let flag = e.mem.u8(this.addr().wrapping_add(0xbc));
    if flag != e.mem.u8(other.addr().wrapping_add(0xbc)) {
        return false;
    }
    if flag == 0 {
        return true;
    }
    typed_call!(crate::culling::FAMILY, 0x00a9_2660, crate::culling::update::bound_equal(e, crate::word_as(this.addr().wrapping_add(0xac)), crate::word_as(other.addr().wrapping_add(0xac))); registers this.addr().wrapping_add(0xac), other.addr().wrapping_add(0xac))
    .u8()
        != 0
}
