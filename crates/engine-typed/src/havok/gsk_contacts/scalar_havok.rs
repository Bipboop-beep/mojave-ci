use engine_core::prelude::*;
// Typed from 00cbe1b0
pub fn hkp_hinge_constraint_data_set_body_to_notify(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    let shift = index & 0x1f;
    let mask = if shift < 8 { 1u8 << shift } else { 0 };
    e.mem.set_u8(this.addr() + 0xa6, mask);
    this
}

// Typed from 00cbe1e0
pub fn hkp_hinge_constraint_data_get_runtime_info(
    e: &mut Engine,
    _this: Ptr,
    want_runtime: u8,
    info: Ptr,
) {
    let (size, results) = if want_runtime != 0 { (0x28, 5) } else { (0, 0) };
    e.mem.set_u32(info.addr() + 4, results);
    e.mem.set_u32(info.addr(), size);
}
