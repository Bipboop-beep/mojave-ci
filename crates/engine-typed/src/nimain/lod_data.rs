//! `NiLODData`: RTTI and scalar deleting destructor (`00aa09e0`, `00aa09f0`).

use super::helpers::ni_sized_delete;
use super::object;
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

/// `NiLODData` RTTI, vtable and size.
const LOD_DATA_RTTI: u32 = 0x011f_6050;
const LOD_DATA_VTABLE: u32 = 0x010a_2254;
const LOD_DATA_SIZE: u32 = 8;

// Typed from 00aa09a0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a5_d3a0,
        object::construct(e, this.cast())
    );
    e.mem.set_u32(this.addr(), LOD_DATA_VTABLE);
    this
}

// Typed from 00aa09c0
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), LOD_DATA_VTABLE);
    typed_call!(super::FAMILY, 0x00a5_d3d0, object::destruct(e, this.cast()));
}

// Typed from 00aa09d0
pub fn always_true(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> bool {
    true
}

// Typed from 00aa09e0
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(LOD_DATA_RTTI)
}

// Typed from 00aa09f0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), LOD_DATA_VTABLE);
    typed_call!(super::FAMILY, 0x00a5_d3d0, object::destruct(e, this.cast()));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), LOD_DATA_SIZE);
    }
    this
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_09a0, construct(Ptr) -> Ptr),
        entry!(0x00aa_09c0, destruct(Ptr)),
        entry!(0x00aa_09d0, always_true(Ptr, u32) -> bool),
        entry!(0x00aa_09e0, get_rtti() -> Ptr),
        entry!(0x00aa_09f0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
