use crate::havok::caching_shape_phantom::profile_record;
use crate::havok::runtime_helpers::support_90_calc_size_for_spu_fills_the_entries_vector::child_enabled;
use engine_core::prelude::*;
const LABEL_END: u32 = 0x010c_41f8;

const LABEL_LIST: u32 = 0x010c_c398;

// Typed from 00cf52c0
pub fn cast_ray_with_collector_builds_the_body_record(
    e: &mut Engine,
    this: Ptr,
    input: Ptr,
    body: Ptr,
    collector: u32,
) {
    profile_record(e, LABEL_LIST);
    let filter = e.mem.u32(input.addr() + 0x24);
    // The exe's frame (`SUB ESP,0x14`, four pushes) taken with the arguments: the collector
    // record at +0x14 (00cf5349 / 00cf53c4), the return address at +0x24; the filter's byte goes
    // to `input`'s own slot, +0x28 (00cf539e).
    e.with_stack(0x34, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(frame + 0x28, input.addr());
        e.mem.set_u32(frame + 0x2c, body.addr());
        e.mem.set_u32(frame + 0x30, collector);
        let filter_slot = frame + 0x28;
        let record = frame + 0x14;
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
                    let body_word = e.mem.u32(body.addr() + 8);
                    e.mem.set_u32(record, child);
                    e.mem.set_u32(record + 4, index);
                    e.mem.set_u32(record + 8, body_word);
                    e.mem.set_u32(record + 12, body.addr());
                    e.vcall(child, 0x24, &args![input, record, collector]);
                }
            }
            index = index.wrapping_add(1);
        }
    });
    profile_record(e, LABEL_END);
}
