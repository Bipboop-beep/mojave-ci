//! `NiRTTI`: constructor (`00a7b610`).

use engine_core::ptr::Ptr;
use engine_core::{entry, AbiFn, Engine};

/// Field offset for the base class's `NiRTTI` pointer.
const FIELD_BASE: u32 = 4;

// Typed from 00a7b610
pub fn construct(e: &mut Engine, this: Ptr, name: u32, base: u32) -> Ptr {
    e.mem.set_u32(this.addr(), name);
    e.mem.set_u32(this.addr() + FIELD_BASE, base);
    this
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00a7_b610, construct(Ptr, u32, u32) -> Ptr)]
}
