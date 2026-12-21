//! BSShader: effect node.
use engine_core::prelude::*;

const NODE_VTABLE: u32 = 0x010b_a730;

const ORIGIN: u32 = 0x011f_426c;

const NODE_SIZE: u32 = 0xc0;

// Typed from 00bc2bd0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let a = this.addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00c5_f570,
        crate::scene::bsninode::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(a, NODE_VTABLE);
    for i in 0..3 {
        let word = e.mem.u32(ORIGIN + 4 * i);
        e.mem.set_u32(a + 0xac + 4 * i, word);
    }
    e.mem.set_u32(a + 0xb8, 0);
    e.mem.set_u8(a + 0xbc, 0);
    this
}

// Typed from 00bc2c20
pub fn delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NODE_VTABLE);
    typed_call!(
        crate::scene::FAMILY,
        0x00c5_faa0,
        crate::scene::bsninode::destruct(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(NODE_SIZE))
        );
    }
    this
}
