use crate::havok::caching_shape_phantom::profile_record;
use engine_core::prelude::*;
fn child_shape(e: &Engine, this: Ptr, index: u32) -> u32 {
    let data = e.mem.u32(this.addr() + 0x18);
    e.mem.u32(data.wrapping_add(index << 4))
}

fn input_flag_blocks(e: &Engine, input: Ptr, count: i32) -> bool {
    e.mem.u8(input.addr()) != 0 && count > 0xfc
}

const LABEL_END: u32 = 0x010c_41f8;

const LABEL_LIST: u32 = 0x010c_c398;

pub(in crate::havok) fn child_enabled(e: &Engine, this: Ptr, index: u32) -> bool {
    index > 0xff || {
        let word = e.mem.u32(this.addr() + 0x50 + (index >> 5) * 4);
        (1u32 << (index & 0x1f)) & word != 0
    }
}

// Typed from 00cf50c0
pub fn calc_size_for_spu_fills_the_entries(
    e: &mut Engine,
    this: Ptr,
    input: Ptr,
    _unused_1: u32,
) -> i32 {
    let count = e.mem.u32(this.addr() + 0x1c) as i32;
    if input_flag_blocks(e, input, count) || count >= 0xfff {
        return -1;
    }
    let mut index = 0u32;
    while (index as i32) < e.mem.u32(this.addr() + 0x1c) as i32 {
        let child = child_shape(e, this, index);
        let size = e.vcall(child, 0x18, &args![input, 0x100u32]).u32();
        let entry = e.mem.u32(this.addr() + 0x18).wrapping_add(index << 4);
        e.mem.set_u32(entry + 8, size);
        let count_now = e.mem.u32(this.addr() + 0x1c);
        let entry = e.mem.u32(this.addr() + 0x18).wrapping_add(index << 4);
        e.mem.set_u32(entry + 0xc, count_now);
        let entry = e.mem.u32(this.addr() + 0x18).wrapping_add(index << 4);
        if e.mem.u32(entry + 8) == u32::MAX {
            return -1;
        }
        index += 1;
    }
    0x70
}

// Typed from 00cf5140
pub fn cast_ray_reports_the_last_child_that_hits(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    input: Ptr,
    output: Ptr,
) -> Ptr {
    profile_record(e, LABEL_LIST);
    let depth = e.mem.u32(output.addr() + 0x40);
    e.mem.set_u32(output.addr() + 0x40, depth.wrapping_add(1));
    // The child casts write their `hkBool` into the stack slot of `input` and the filter's
    // answer comes back through a separate byte. The exe's frame (`SUB ESP,0x8`, four pushes)
    // taken with the arguments: the filter byte at +0x13 (00cf5222), the return address at
    // +0x18 and `input`'s own slot at +0x20 (00cf51cc).
    let best = e.with_stack(0x28, |e, frame| {
        let frame = frame.addr();
        let mut best = u32::MAX;
        let hit_slot = frame + 0x20;
        e.mem.set_u32(frame + 0x1c, result.addr());
        e.mem.set_u32(hit_slot, input.addr());
        e.mem.set_u32(frame + 0x24, output.addr());
        let filter_slot = frame + 0x13;
        let filter = e.mem.u32(input.addr() + 0x24);
        let mut index = 0u32;
        while (index as i32) < e.mem.u32(this.addr() + 0x1c) as i32 {
            if child_enabled(e, this, index) {
                let admitted = if filter == 0 {
                    true
                } else {
                    let answer = e
                        .vcall(
                            filter,
                            0,
                            &args![filter_slot, input, this, this.addr() + 0x10, index],
                        )
                        .u32();
                    e.mem.u8(answer) != 0
                };
                if admitted {
                    let child = e
                        .mem
                        .u32(e.mem.u32(this.addr() + 0x18).wrapping_add(index << 4));
                    e.vcall(child, 0x20, &args![hit_slot, input, output]);
                    if e.mem.u8(hit_slot) != 0 {
                        best = index;
                    }
                }
            }
            index = index.wrapping_add(1);
        }
        best
    });
    let depth = e.mem.u32(output.addr() + 0x40).wrapping_sub(1);
    e.mem.set_u32(output.addr() + 0x40, depth);
    if best != u32::MAX {
        e.mem
            .set_u32(output.addr() + 0x20 + depth.wrapping_mul(4), best);
    }
    profile_record(e, LABEL_END);
    e.mem.set_u8(result.addr(), u8::from(best != u32::MAX));
    result
}
