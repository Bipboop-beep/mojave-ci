use crate::havok::caching_shape_phantom::profile_record;
use engine_core::prelude::*;
const CX_LIST_LABEL: u32 = 0x010d_1094;

const END_LABEL: u32 = 0x010c_41f8;

// Typed from 00d5e500
pub fn hkp_convex_list_shape_cast_ray_impl(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    input: Ptr,
    collector: Ptr,
) -> Ptr {
    profile_record(e, CX_LIST_LABEL);
    let collector_a = collector.addr();
    let level = e.mem.u32(collector_a + 0x40).wrapping_add(1);
    e.mem.set_u32(collector_a + 0x40, level);
    let iterator = this.addr() + 0x14;
    let mut best_key = u32::MAX;
    e.with_stack(0x214, |e, frame| {
        let byte = frame.addr() + 0x1f;
        let buffer = frame.addr() + 0x20;
        let mut key = e.vcall(iterator, 8, &args![]).u32();
        while key != u32::MAX {
            let child = e.vcall(iterator, 0x14, &args![key, buffer]).u32();
            e.vcall(child, 0x20, &args![byte, input, collector]);
            if e.mem.u8(byte) != 0 {
                best_key = key;
            }
            key = e.vcall(iterator, 0xc, &args![key]).u32();
        }
    });
    let level = e.mem.u32(collector_a + 0x40).wrapping_sub(1);
    e.mem.set_u32(collector_a + 0x40, level);
    if best_key != u32::MAX {
        e.mem
            .set_u32(collector_a + 0x20 + level.wrapping_mul(4), best_key);
    }
    e.mem.set_u8(result.addr(), (best_key != u32::MAX) as u8);
    profile_record(e, END_LABEL);
    result
}
