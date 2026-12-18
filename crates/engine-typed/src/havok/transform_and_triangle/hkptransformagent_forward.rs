use crate::havok::collision_builders::hkpbvagent_agent::create_function;
use crate::havok::transform_and_triangle::hkptransformagent_agent::set_cd_body;
use crate::havok::transform_and_triangle::hkptransformagent_agent::static_call;
use crate::havok::transform_and_triangle::hkptransformagent_agent::with_child_body;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn create_transform_agent(
    e: &mut Engine,
    shape_body: Ptr,
    other_body: Ptr,
    input: Ptr,
    manager: u32,
    final_vtable: Option<u32>,
) -> Ptr {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let agent = e.vcall(allocator, 4, &args![0x10u32]).u32();
    e.mem.set_u16(agent + 4, 0x10);
    e.mem.set_u16(agent + 6, 1);
    e.mem.set_u32(agent + 8, manager);
    e.mem.set_u32(agent, AGENT_VTABLE);
    let shape = e.mem.u32(shape_body.addr());
    let child = e.mem.u32(shape + 0x14);
    e.with_stack(0xc0, |e, frame| {
        let body = frame.addr();
        let state = body + 0x10;
        let motion = e.mem.u32(shape_body.addr() + 8);
        typed_call!(
            FAMILY,
            0x00d4_31b0,
            crate::havok::transform_and_triangle::hkptransformagent_dispatch::hkp_motion_state_copy_constructor(
                e,
                Ptr::new(state),
                Ptr::new(motion)
            )
        )
        .cast::<()>();
        let motion = e.mem.u32(shape_body.addr() + 8);
        typed_call!(
            FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(
                e,
                Ptr::new(state),
                Ptr::new(motion),
                Ptr::new(shape + 0x30)
            )
        );
        set_cd_body(e, body, child, 0, state, shape_body.addr());
        let type_a = e.mem.u32(child + 0xc);
        let other_shape = e.mem.u32(other_body.addr());
        let type_b = e.mem.u32(other_shape + 0xc);
        let function = create_function(e, input.addr(), type_a, type_b);
        let created = e
            .call(function, &args![body, other_body, input, manager])
            .u32();
        e.mem.set_u32(agent + 0xc, created);
    });
    if let Some(vtable) = final_vtable {
        e.mem.set_u32(agent, vtable);
    }
    Ptr::new(agent)
}

const AGENT_VTABLE: u32 = 0x010c_f280;

const SYMMETRIC_AGENT_VTABLE: u32 = 0x010c_f2c8;

// Typed from 00d42a70
pub fn creation_makes_the_child_agent_and_fills_the_header_1(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    manager: u32,
) -> Ptr {
    create_transform_agent(e, body_a, body_b, input, manager, None)
}

// Typed from 00d42de0
pub fn hkp_transform_agent_get_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: u32,
) {
    with_child_body(e, body_a, |e, body| {
        let child = e.mem.u32(this.addr() + 0xc);
        e.vcall(child, 0x10, &args![body, body_b, input, collector]);
    });
}

// Typed from 00d42e50
pub fn static_queries_pick_the_table_word_by_the_types_2(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: u32,
) {
    static_call(e, body_a, body_b, input, 0x9a8, &[collector]);
}

// Typed from 00d42ed0
pub fn hkp_transform_agent_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: u32,
) {
    with_child_body(e, body_a, |e, body| {
        let child = e.mem.u32(this.addr() + 0xc);
        e.vcall(child, 0xc, &args![body, body_b, input, collector]);
    });
}

// Typed from 00d42f40
pub fn static_queries_pick_the_table_word_by_the_types_1(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: u32,
) {
    static_call(e, body_a, body_b, input, 0x9a4, &[collector]);
}

// Typed from 00d43030
pub fn creation_makes_the_child_agent_and_fills_the_header_2(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    manager: u32,
) -> Ptr {
    create_transform_agent(
        e,
        body_b,
        body_a,
        input,
        manager,
        Some(SYMMETRIC_AGENT_VTABLE),
    )
}
