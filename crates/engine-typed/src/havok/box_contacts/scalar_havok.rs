use engine_core::prelude::*;
// Typed from 00d541f0
pub fn hkp_ball_and_socket_constraint_data_set_body_to_notify(
    e: &mut Engine,
    this: Ptr,
    body: u32,
) {
    let bit = 1u32 << (body & 0x1f);
    e.mem.set_u8(this.addr() + 0x42, bit.to_le_bytes()[0]);
}
