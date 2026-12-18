//! `NiDepthStencilBuffer` (`gamebryo-024`, 2 functions): RTTI and scalar deleting destructor.

use super::helpers::ni_sized_delete;
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

const NI_DEPTH_STENCIL_BUFFER_RTTI: u32 = 0x011f_603c;
const NI_DEPTH_STENCIL_BUFFER_VTABLE: u32 = 0x010a_2084;
const NI_DEPTH_STENCIL_BUFFER_SIZE: u32 = 0x14;

// Typed from 00a9fe50
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_DEPTH_STENCIL_BUFFER_RTTI)
}

// Typed from 00a9fe60
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NI_DEPTH_STENCIL_BUFFER_VTABLE);
    typed_call!(
        crate::render::FAMILY,
        0x00a8_f1c0,
        crate::render::buffer_2d::destructor(e, this.cast())
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_DEPTH_STENCIL_BUFFER_SIZE);
    }
    this
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_fe50, get_rtti() -> Ptr),
        entry!(0x00a9_fe60, scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
