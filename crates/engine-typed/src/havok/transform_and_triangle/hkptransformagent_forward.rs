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

fn create_function(e: &Engine, input: u32, type_a: u32, type_b: u32) -> u32 {
    let dispatcher = e.mem.u32(input);
    let row = if e.mem.u32(input + 0x14) == 0 {
        0x1a0
    } else {
        0x5a0
    };
    let index = u32::from(
        e.mem.u8((type_a << 5)
            .wrapping_add(dispatcher.wrapping_add(row))
            .wrapping_add(type_b)),
    );
    e.mem.u32(
        dispatcher
            .wrapping_add(index.wrapping_mul(0x14))
            .wrapping_add(0x9a0),
    )
}

fn set_cd_body(e: &mut Engine, body: u32, shape: u32, key: u32, motion: u32, parent: u32) {
    e.mem.set_u32(body, shape);
    e.mem.set_u32(body + 4, key);
    e.mem.set_u32(body + 8, motion);
    e.mem.set_u32(body + 0xc, parent);
}

fn with_child_body<R>(e: &mut Engine, body_a: Ptr, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    let shape = e.mem.u32(body_a.addr());
    let motion = e.mem.u32(body_a.addr() + 8);
    e.with_stack(0x50, |e, frame| {
        let body = frame.addr();
        let product = body + 0x10;
        typed_call!(
            FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(
                e,
                Ptr::new(product),
                Ptr::new(motion),
                Ptr::new(shape + 0x30)
            )
        );
        let child = e.mem.u32(shape + 0x14);
        set_cd_body(e, body, child, 0, product, body_a.addr());
        f(e, body)
    })
}

fn static_call(e: &mut Engine, body_a: Ptr, body_b: Ptr, input: Ptr, slot: u32, rest: &[u32]) {
    with_child_body(e, body_a, |e, body| {
        let child = e.mem.u32(body);
        let type_a = e.mem.u32(child + 0xc);
        let other_shape = e.mem.u32(body_b.addr());
        let type_b = e.mem.u32(other_shape + 0xc);
        let function = static_function(e, input.addr(), type_a, type_b, slot);
        let mut words = vec![body, body_b.addr(), input.addr()];
        words.extend_from_slice(rest);
        e.call(function, &words);
    });
}

fn static_function(e: &Engine, input: u32, type_a: u32, type_b: u32, slot: u32) -> u32 {
    let dispatcher = e.mem.u32(input);
    let index = u32::from(
        e.mem.u8((type_a.wrapping_add(0xd) << 5)
            .wrapping_add(dispatcher)
            .wrapping_add(type_b)),
    );
    e.mem.u32(
        dispatcher
            .wrapping_add(index.wrapping_mul(0x14))
            .wrapping_add(slot),
    )
}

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
