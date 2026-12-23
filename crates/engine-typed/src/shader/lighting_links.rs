//! BSShader: lighting links.
use engine_core::prelude::*;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const OBJECT_COUNT: u32 = 0x011f_4400;

const REF_OBJECT_VTABLE: u32 = 0x0101_dce4;

const VTABLE: u32 = 0x010a_e0c0;

// Typed from 00b66780
pub fn link(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_f460,
        crate::shader::texture_lists::link(e, crate::word_as(this), crate::word_as(stream))
    );
    let object = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3430,
        crate::nimain::stream::get_object_from_link_id(e, stream.cast())
    );
    let slot = this.addr() + 0xa4;
    let old = e.mem.u32(slot);
    if old == object {
        return;
    }
    if old != 0 && e.call(INTERLOCKED_DECREMENT, &args![old + 4]).u32() == 0 {
        e.vcall(old, 4, &[]);
    }
    e.mem.set_u32(slot, object);
    if object != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![object + 4]);
    }
}

// Typed from 00b667e0
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> bool {
    if !typed_call!(
        crate::dispatch::FAMILY,
        0x00bc_3770,
        crate::dispatch::forward::forward_35(e, crate::word_as(this), crate::word_as(stream))
    ) {
        return false;
    }
    let object = e.mem.u32(this.addr().wrapping_add(0xa4));
    if object != 0 {
        e.vcall(object, 0x54, &args![stream]);
    }
    true
}

// Typed from 00b66810
pub fn construct(e: &mut Engine, this: Ptr, flag: u8) -> Ptr {
    let a = this.addr();
    e.mem.set_u32(a, REF_OBJECT_VTABLE);
    e.mem.set_u32(a + 4, 0);
    e.call(INTERLOCKED_INCREMENT, &args![OBJECT_COUNT]);
    e.mem.set_u8(a + 8, flag);
    e.mem.set_u32(a, VTABLE);
    e.mem.set_u32(a + 0xc, 0);
    e.mem.set_u32(a + 0x10, 0);
    this
}
