//! `BSCore/run_00aa50f0` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use engine_core::prelude::*;

// Typed from 00aa50f0
/// Reset the control flag and floating point state.
pub fn fn_00aa50f0(e: &mut Engine, this: Ptr, value: u32) {
    let base = this.addr();
    e.mem.set_u8(base, 0);
    for offset in [4u32, 8, 0xc] {
        e.mem.set_u32(base + offset, 0.0f32.to_bits());
    }
    e.mem.set_u32(base + 0x14, 0);
    e.mem.set_u32(base + 0x18, value);
    e.mem.set_u8(base + 0x1d, 0);
    e.mem.set_u8(base + 0x1c, 0);
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00aa_50f0, fn_00aa50f0(Ptr, u32))]
}
