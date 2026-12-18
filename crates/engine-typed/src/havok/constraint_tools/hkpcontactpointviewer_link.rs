use super::hkpconstraintutils_dispatch::store_lanes;
use super::hkpconstraintutils_link::lane_sum;
use super::hkpconstraintviewer_link::profile_record;
use crate::havok::data_objects::lanes_op;
use crate::havok::data_objects::load_lanes;
use crate::havok::data_objects::sse;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const FLOAT_EPSILON: u32 = 0x0104_da4c;

const HALF: u32 = 0x0101_6248;

const HEAD_MINUS: u32 = 0x010c_69c0;

const HEAD_PLACE: u32 = 0x0101_9de0;

const HEAD_PLUS: u32 = 0x010c_69c4;

const LABEL_DISPLAY_ARROW: u32 = 0x010d_8194;

const LABEL_END: u32 = 0x010c_41f8;

const THREE: u32 = 0x0101_7718;

const VECTOR_ONES: u32 = 0x010e_c7f0;

const ZERO: u32 = 0x0101_1d78;

fn add_lanes(a: f32, b: f32) -> f32 {
    a + b
}

fn mul(a: f32, b: f32) -> f32 {
    a * b
}

fn sub(a: f32, b: f32) -> f32 {
    a - b
}

pub(in crate::havok) fn x87_constant(e: &Engine, address: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(address))
}

const LABEL_DRAW_ALL: u32 = 0x010d_81b8;

fn draw_agent_contacts(e: &mut Engine, viewer: u32, agent: u32) {
    e.with_stack(0x10, |e, array| {
        let at = array.addr();
        e.mem.set_u32(at, 0);
        e.mem.set_u32(at + 4, 0);
        e.mem.set_u32(at + 8, 0x8000_0000);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let top = e.mem.u32(router);
        e.mem.set_u32(router, top.wrapping_add(0x200));
        e.mem.set_u32(at, top);
        e.mem.set_u32(at + 0xc, top);
        e.mem.set_u32(at + 8, 0x8000_0100);
        e.vcall(agent, 0x30, &args![array]);
        if (e.mem.u32(at + 4) as i32) > 0 {
            let mut index = 0u32;
            loop {
                let data = e.mem.u32(at);
                let point_index = u32::from(e.mem.u16(data.wrapping_add(index.wrapping_mul(2))));
                let from = e.vcall(agent, 0x2c, &args![point_index]).u32();
                let data = e.mem.u32(at);
                let value_index = u32::from(e.mem.u16(data.wrapping_add(index.wrapping_mul(2))));
                let value_at = e.vcall(agent, 0x28, &args![value_index]).u32();
                let value = f32::from_bits(x87_quiet_bits(e.mem.u32(value_at)));
                let threshold = f32::from_bits(x87_quiet_bits(e.mem.u32(viewer + 0x2c)));
                let below = threshold > value;
                if !below {
                    let info = e.mem.u32(agent + 0x74);
                    let table = u32::from(e.mem.u8(info + 0x1a));
                    let record = e.mem.u32(info + table * 4 + 4);
                    let tag = e.vcall(viewer + 8, 4, &args![]).u32();
                    let color = e.mem.u32(viewer + 0x30);
                    let handler = e.mem.u32(viewer + 0x18);
                    typed_call!(
                        FAMILY,
                        0x00de_2aa0,
                        crate::havok::constraint_tools::hkpcontactpointviewer_link::display_arrow(
                            e,
                            Ptr::new(handler),
                            Ptr::<()>::new(from + 0x10),
                            Ptr::new(from),
                            color,
                            record + 0x10,
                            tag
                        )
                    );
                }
                index += 1;
                if (index as i32) >= (e.mem.u32(at + 4) as i32) {
                    break;
                }
            }
        }
        let saved = e.mem.u32(at + 0xc);
        if saved == e.mem.u32(at) {
            e.mem.set_u32(at + 4, 0);
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, saved);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(at + 8);
        e.mem.set_u32(at + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(at);
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(2);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        e.mem.set_u32(at, 0);
        e.mem.set_u32(at + 8, 0x8000_0000);
    });
}

// Typed from 00de2aa0
pub fn display_arrow(
    e: &mut Engine,
    this: Ptr,
    direction: Ptr,
    from: Ptr,
    color: u32,
    id: u32,
    tag: u32,
) {
    profile_record(e, LABEL_DISPLAY_ARROW);
    let dir = load_lanes(e, direction.addr());
    let squares = lanes_op(dir, dir, mul);
    let length_sq = lane_sum(squares);
    let epsilon = f32::from_bits(x87_constant(e, FLOAT_EPSILON));
    if epsilon > f32::from_bits(length_sq) {
        profile_record(e, LABEL_END);
        return;
    }
    let start = load_lanes(e, from.addr());
    let end = lanes_op(start, dir, add_lanes);
    // The three magnitudes through the x87 stack, and the two compares that pick the lanes.
    let magnitudes = [0, 1, 2].map(|lane| f32::from_bits(x87_quiet_bits(dir[lane])).abs());
    let (smaller, first_index, saved) = if magnitudes[0] > magnitudes[1] {
        (magnitudes[1], 0usize, 1usize)
    } else {
        (magnitudes[0], 1, 0)
    };
    let second_index = if smaller > magnitudes[2] { saved } else { 2 };
    let mut perpendicular = [0u32; 4];
    perpendicular[first_index] = x87_quiet_bits(dir[second_index]);
    perpendicular[second_index] = x87_quiet_bits(dir[first_index]) ^ 0x8000_0000;
    let perpendicular_sq = lane_sum(lanes_op(perpendicular, perpendicular, mul));
    let estimate = rsqrt_estimate(f32::from_bits(perpendicular_sq)).to_bits();
    let squared = sse(sse(perpendicular_sq, estimate, mul), estimate, mul);
    let correction = sse(e.mem.u32(THREE), squared, sub);
    let refined = sse(sse(e.mem.u32(HALF), estimate, mul), correction, mul);
    let scale = if f32::from_bits(perpendicular_sq) == f32::from_bits(e.mem.u32(ZERO)) {
        0
    } else {
        refined
    };
    let length = f32::from_bits(length_sq).sqrt().to_bits();
    let scaled = lanes_op([scale; 4], perpendicular, mul);
    let vector = lanes_op(scaled, [length; 4], mul);
    let start = load_lanes(e, from.addr());
    let place = [x87_constant(e, HEAD_PLACE); 4];
    let ones = load_lanes(e, VECTOR_ONES);
    let shaft = lanes_op(lanes_op(ones, place, sub), start, mul);
    let toward_end = lanes_op(place, end, mul);
    let base = lanes_op(shaft, toward_end, add_lanes);
    let plus = [x87_constant(e, HEAD_PLUS); 4];
    let minus = [x87_constant(e, HEAD_MINUS); 4];
    let head_a = lanes_op(lanes_op(plus, vector, mul), base, add_lanes);
    let head_b = lanes_op(lanes_op(minus, vector, mul), base, add_lanes);
    e.with_stack(0x30, |e, locals| {
        let end_at = locals.addr();
        let head_b_at = end_at + 0x10;
        let head_a_at = end_at + 0x20;
        store_lanes(e, end_at, end);
        store_lanes(e, head_b_at, head_b);
        store_lanes(e, head_a_at, head_a);
        let handler = this.addr();
        e.vcall(handler, 0x24, &args![from, end_at, color, id, tag]);
        e.vcall(handler, 0x24, &args![end_at, head_a_at, color, id, tag]);
        e.vcall(handler, 0x24, &args![end_at, head_b_at, color, id, tag]);
    });
    profile_record(e, LABEL_END);
}

// Typed from 00de2da0
pub fn draw_all_contact_points_in_island(e: &mut Engine, this: Ptr, island: Ptr) {
    let viewer = this.addr();
    let island = island.addr();
    profile_record(e, LABEL_DRAW_ALL);
    if (e.mem.u32(island + 0x60) as i32) > 0 {
        let mut index = 0u32;
        loop {
            let chunks = e.mem.u32(island + 0x5c);
            let chunk = e.mem.u32(chunks.wrapping_add(index.wrapping_mul(4)));
            index += 1;
            let end = if index == e.mem.u32(island + 0x60) {
                e.mem.u32(island + 0x58).wrapping_add(chunk)
            } else {
                chunk.wrapping_add(0x200)
            };
            let mut cursor = chunk;
            while cursor < end {
                let agent = e.mem.u32(cursor + 8);
                if e.vcall(agent, 0x34, &args![]).u32() == 0 {
                    draw_agent_contacts(e, viewer, agent);
                }
                cursor = cursor.wrapping_add(u32::from(e.mem.u8(cursor + 3)));
            }
            if (index as i32) >= (e.mem.u32(island + 0x60) as i32) {
                break;
            }
        }
    }
    profile_record(e, LABEL_END);
}
