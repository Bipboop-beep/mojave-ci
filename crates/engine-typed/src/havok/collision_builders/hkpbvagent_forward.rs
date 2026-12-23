use super::hkpbvagent_agent::create_function;
use super::hkpbvagent_agent::init_flag_collector;
use super::hkpbvagent_agent::profile_start_record;
use super::hkpbvagent_agent::set_cd_body;
use super::hkpbvagent_agent::static_function;
use crate::havok::caching_shape_phantom::profile_record;
use engine_core::prelude::*;
fn bv_agent_get_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
    second_slot: u32,
) {
    profile_start_record(e, LABEL_BV_AGENT, LABEL_CHECK_BV_SHAPE);
    let shape = e.mem.u32(body_a.addr());
    let motion = e.mem.u32(body_a.addr() + 8);
    e.with_stack(0x18, |e, frame| {
        let body = frame.addr();
        let collector = body + 0x10;
        let bv_shape = e.mem.u32(shape + 0x10);
        set_cd_body(e, body, bv_shape, 0xffff_ffff, motion, body_a.addr());
        init_flag_collector(e, collector);
        let first = e.mem.u32(this.addr() + 0xc);
        e.vcall(first, 0xc, &args![body, body_b, input, collector]);
        if flag_hit(e, collector) {
            profile_record(e, LABEL_CHILD);
            let child_shape = e.mem.u32(shape + 0x18);
            e.mem.set_u32(body, child_shape);
            e.mem.set_u32(body + 4, 0);
            if e.mem.u32(this.addr() + 0x10) == 0 {
                let type_a = shape_type(e, child_shape);
                let shape_b = e.mem.u32(body_b.addr());
                let type_b = shape_type(e, shape_b);
                let function = create_function(e, input.addr(), type_a, type_b);
                let contact_mgr = e.mem.u32(this.addr() + 8);
                let second = e
                    .call(function, &args![body, body_b, input, contact_mgr])
                    .u32();
                e.mem.set_u32(this.addr() + 0x10, second);
            }
            let second = e.mem.u32(this.addr() + 0x10);
            e.vcall(second, second_slot, &args![body, body_b, input, output]);
        }
    });
    profile_record(e, LABEL_END);
}

const LABEL_BV_AGENT: u32 = 0x010c_f414;

const LABEL_CHECK_BV_SHAPE: u32 = 0x010c_f404;

const LABEL_CHILD: u32 = 0x010c_ec4c;

const LABEL_END: u32 = 0x0107_6f38;

fn flag_hit(e: &Engine, collector: u32) -> bool {
    e.mem.u8(collector + 4) != 0
}

fn shape_type(e: &Engine, shape: u32) -> u32 {
    e.mem.u32(shape + 0xc)
}

fn static_get_points(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
    second_slot: u32,
) {
    profile_start_record(e, LABEL_BV_AGENT, LABEL_CHECK_BV_SHAPE);
    let shape = e.mem.u32(body_a.addr());
    let motion = e.mem.u32(body_a.addr() + 8);
    let shape_b = e.mem.u32(body_b.addr());
    e.with_stack(0x18, |e, frame| {
        let body = frame.addr();
        let collector = body + 0x10;
        let bv_shape = e.mem.u32(shape + 0x10);
        set_cd_body(e, body, bv_shape, 0xffff_ffff, motion, body_a.addr());
        let type_a = shape_type(e, bv_shape);
        let type_b = shape_type(e, shape_b);
        let function = static_function(e, input.addr(), type_a, type_b, 0x9a4);
        init_flag_collector(e, collector);
        e.call(function, &args![body, body_b, input, collector]);
        if flag_hit(e, collector) {
            profile_record(e, LABEL_CHILD);
            let child_shape = e.mem.u32(shape + 0x18);
            e.mem.set_u32(body, child_shape);
            e.mem.set_u32(body + 4, 0);
            let type_a = shape_type(e, child_shape);
            let function = static_function(e, input.addr(), type_a, type_b, second_slot);
            e.call(function, &args![body, body_b, input, output]);
        }
    });
    profile_record(e, LABEL_END);
}

// Typed from 00d45970
pub fn hkp_bv_agent_get_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    bv_agent_get_points(e, this, body_a, body_b, input, output, 0x10);
}

// Typed from 00d45af0
pub fn static_point_queries_use_their_table_slots_1(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    static_get_points(e, body_a, body_b, input, output, 0x9a8);
}

// Typed from 00d45c50
pub fn hkp_bv_agent_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    bv_agent_get_points(e, this, body_a, body_b, input, output, 0xc);
}

// Typed from 00d45dd0
pub fn static_point_queries_use_their_table_slots_2(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    static_get_points(e, body_a, body_b, input, output, 0x9a4);
}
