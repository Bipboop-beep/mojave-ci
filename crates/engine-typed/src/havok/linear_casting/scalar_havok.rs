use engine_core::prelude::*;
// Typed from 00cb8a90
pub fn hkp_limited_hinge_constraint_data_set_body_to_notify(
    e: &mut Engine,
    this: Ptr,
    index: u32,
) -> Ptr {
    let shift = index & 0x1f;
    let mask = if shift < 8 { 1u8 << shift } else { 0 };
    e.mem.set_u8(this.addr() + 0xd6, mask);
    this
}
