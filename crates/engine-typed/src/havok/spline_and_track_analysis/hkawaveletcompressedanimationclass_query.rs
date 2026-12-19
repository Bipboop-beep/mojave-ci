use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;

const NOT_OWNED: u32 = 0x8000_0000;

fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

const BASE_VTABLE: u32 = 0x0102_e388;

const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

// Typed from 00dfb5a0
pub fn hka_annotation_track_destructor(e: &mut Engine, this: Ptr) -> u32 {
    let this = this.addr();
    let allocator = router_allocator(e);
    let count = e.mem.i32(this + 8);
    let data = e.mem.u32(this + 4);
    if count > 0 {
        let mut string = data.wrapping_add(4);
        for _ in 0..count {
            typed_call!(
                FAMILY,
                0x00cb_0c00,
                crate::havok::operations::hk_string_ptr_dtor(e, Ptr::new(string))
            );
            string = string.wrapping_add(8);
        }
    }
    let capacity = e.mem.u32(this + 0xc);
    e.mem.set_u32(this + 8, 0);
    if capacity as i32 >= 0 {
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(8);
        let data = e.mem.u32(this + 4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(this + 4, 0);
    e.mem.set_u32(this + 0xc, NOT_OWNED);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0c00, crate::havok::operations::hk_string_ptr_dtor(e,crate::word_as(this)); registers this).u32()
}

// Typed from 00dfb720
pub fn hka_animation_destructor(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let allocator = router_allocator(e);
    let count = e.mem.i32(this + 0x20);
    let mut track = e.mem.u32(this + 0x1c);
    if count > 0 {
        for _ in 0..count {
            typed_call!(FAMILY,0x00df_b5a0, crate::havok::spline_and_track_analysis::hkawaveletcompressedanimationclass_query::hka_annotation_track_destructor(e, Ptr::new(track)));
            track = track.wrapping_add(0x10);
        }
    }
    let capacity = e.mem.u32(this + 0x24);
    e.mem.set_u32(this + 0x20, 0);
    if capacity as i32 >= 0 {
        let bytes = (capacity & CAPACITY_MASK) << 4;
        let data = e.mem.u32(this + 0x1c);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(this + 0x1c, 0);
    e.mem.set_u32(this + 0x24, NOT_OWNED);
    let reference = e.mem.u32(this + 0x18);
    if reference != 0 {
        e.call(REMOVE_REFERENCE, &args![reference]);
    }
    e.mem.set_u32(this + 0x18, 0);
    e.mem.set_u32(this, BASE_VTABLE);
}
