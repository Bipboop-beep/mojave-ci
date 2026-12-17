use super::hkpcollectioncollectionagent3_contact_features::init_offset_input;
use super::hkpcollectioncollectionagent3_contact_features::widen_box;
use super::hkpcollectioncollectionagent3_contact_features::write_int_box;
use engine_core::prelude::*;
const FRAME_SIZE: u32 = 0x434;

const OFFSET_INPUT: u32 = 0xa0;

const SCRATCH: u32 = 0x240;

// Typed from 00d34e10
pub fn writes_scaled_rounded_and_clamped_boxes(
    e: &mut Engine,
    agent: Ptr,
    container: Ptr,
    body: Ptr,
    keys: Ptr,
    count: i32,
    out: Ptr,
) {
    let sweep_source = e.mem.u32(e.mem.u32(agent.addr() + 0xc) + 0x60);
    let sweeps = e.mem.u32(sweep_source + 0x10) != 0;
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let aabb = frame + 0x30;
        if sweeps {
            init_offset_input(e, body.addr(), frame + OFFSET_INPUT);
        }
        let mut index = 0;
        while index < count {
            let key = e.mem.u32(keys.addr() + 4 * index as u32);
            let shape = e
                .vcall(container.addr(), 0x14, &args![key, frame + SCRATCH])
                .u32();
            let input = e.mem.u32(agent.addr() + 0xc);
            let tolerance = x87_quiet_bits(e.mem.u32(input + 8));
            let transform = e.mem.u32(body.addr() + 8);
            e.vcall(shape, 0x1c, &args![transform, tolerance, aabb]);
            if sweeps {
                widen_box(e, frame + OFFSET_INPUT, aabb);
            }
            let input = e.mem.u32(agent.addr() + 0xc);
            write_int_box(e, input, aabb, out.addr() + 0x20 * index as u32, key);
            index += 1;
        }
    });
}
