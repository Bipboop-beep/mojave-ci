use engine_core::prelude::*;
const COUNT: u32 = 0x21;

const FLAG: u32 = 0x22;

// Typed from 00db0900
pub fn hkp_box_box_manifold_remove_point(e: &mut Engine, this: Ptr, index: u32) {
    let manifold = this.addr();
    e.mem.set_u8(manifold + FLAG, 0);
    let count = u32::from(e.mem.u8(manifold + COUNT));
    let last = e
        .mem
        .u32(manifold.wrapping_add(count.wrapping_mul(4)).wrapping_sub(4));
    e.mem
        .set_u32(manifold.wrapping_add(index.wrapping_mul(4)), last);
    let count = e.mem.u8(manifold + COUNT).wrapping_sub(1);
    e.mem.set_u8(manifold + COUNT, count);
}
