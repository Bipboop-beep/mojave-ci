//! The start of a close-point search (`006a8b60`).

use engine_core::prelude::*;
use engine_core::{entry, typed_call, AbiFn};

/// The zero point copied to `+0x208c` (`011f426c`, three words).
const ZERO_POINT: u32 = 0x011f_426c;

// Typed from 006a8b60
/// Starts a close-point search with a random least distance between the request's two; 1 when it
/// found something.
pub fn fn_006a8b60(
    e: &mut Engine,
    this: Ptr,
    request: u32,
    start: Ptr,
    results: u32,
    limit: u32,
) -> u32 {
    let base = this.addr();
    e.mem.set_u32(base + 0x2058, request);
    for i in 0..5 {
        let word = e.mem.u32(start.addr() + 4 * i);
        e.mem.set_u32(base + 0x205c + 4 * i, word);
    }
    let high = typed_call!(
        crate::pathing::FAMILY,
        0x006d_2c40,
        crate::pathing::pathfind_accessors::max_distance(e, crate::word_as(request))
    )
    .into_ret()
    .f64();
    let high = x87_store32(high);
    let low = typed_call!(
        crate::pathing::FAMILY,
        0x006d_2c20,
        crate::pathing::pathfind_accessors::min_distance(e, crate::word_as(request))
    )
    .into_ret()
    .f64();
    let low = x87_store32(low);
    let random = typed_call!(
        crate::forms::FAMILY,
        0x0047_6b70,
        crate::forms::operations::random_float(e, crate::word_as(low), crate::word_as(high))
    )
    .into_ret()
    .f64();
    e.mem.set_u32(base + 0x2070, x87_store32(random));
    e.with_stack(0x48, |e, frame| {
        let frame = frame.addr();
        let node_point = frame;
        let origin_point = frame + 0xc;
        let location = frame + 0x18;
        let offset = frame + 0x2c;
        let cost = frame + 0x38;
        let center = frame + 0x3c;

        let object = typed_call!(
            crate::animation::FAMILY,
            0x0048_d150,
            crate::animation::transform::rotate_of(e, crate::word_as(request))
        )
        .addr();
        typed_call!(
            crate::scripts::FAMILY,
            0x005c_3420,
            crate::scripts::quest_commands::copy_position_words(
                e,
                crate::word_as(object),
                crate::word_as(origin_point)
            )
        );
        for i in 0..3 {
            let word = e.global::<u32>(ZERO_POINT + 4 * i);
            e.mem.set_u32(base + 0x208c + 4 * i, word);
        }
        e.mem.set_u32(base + 0x2098, 0);
        let request = e.mem.u32(base + 0x2058);
        if typed_call!(
            crate::pathing::FAMILY,
            0x0069_e390,
            crate::pathing::search::first_word_at_94(e, crate::word_as(request))
        )
        .into_ret()
        .u32()
            != 0
        {
            let request = e.mem.u32(base + 0x2058);
            let object = typed_call!(
                crate::pathing::FAMILY,
                0x0069_e390,
                crate::pathing::search::first_word_at_94(e, crate::word_as(request))
            )
            .into_ret()
            .u32();
            let value = typed_call!(
                crate::pathing::FAMILY,
                0x006d_c9f0,
                crate::pathing::weighted_point::fn_006dc9f0(
                    e,
                    crate::word_as(object),
                    crate::word_as(origin_point),
                    crate::word_as(base + 0x208c)
                )
            )
            .into_ret()
            .f64();
            e.mem.set_u32(base + 0x2098, x87_store32(value));
        }
        let mesh = e.mem.u32(start.addr());
        e.mem.set_u32(location, mesh);
        let triangle = e.mem.u16(start.addr() + 4);
        e.mem.set_u16(location + 4, triangle);
        typed_call!(
            crate::pathing::FAMILY,
            0x0055_8220,
            crate::pathing::navmesh::center(
                e,
                crate::word_as(mesh),
                crate::word_as(center),
                crate::word_as(u32::from(triangle))
            )
        );
        for i in 0..3 {
            let word = x87_quiet_bits(e.mem.u32(center + 4 * i));
            e.mem.set_u32(location + 8 + 4 * i, word);
        }
        let point = typed_call!(
            crate::pathing::FAMILY,
            0x006a_6eb0,
            crate::pathing::search::location_center(
                e,
                crate::word_as(location),
                crate::word_as(node_point)
            )
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(point),
                crate::word_as(offset),
                crate::word_as(base + 0x208c)
            )
        );
        let distance = typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(offset))
        )
        .into_ret()
        .f64();
        let remaining = x87_sub(x87_m32(e.mem.u32(base + 0x2098)), distance);
        e.mem.set_u32(cost, x87_store32(remaining));
        let limit_value = x87_quiet_bits(e.mem.u32(base + 0x2098));
        typed_call!(
            crate::game_update::FAMILY,
            0x0053_30e0,
            crate::game_update::image_space::clamp(
                e,
                crate::word_as(cost),
                crate::word_as(0u32),
                crate::word_as(limit_value)
            )
        );
        let start_cost = x87_quiet_bits(e.mem.u32(cost));
        let mesh = e.mem.u32(location);
        let triangle = u32::from(e.mem.u16(location + 4));
        let node = typed_call!(
            crate::pathing::FAMILY,
            0x006a_94f0,
            crate::pathing::search::node_key(
                e,
                crate::word_as(base),
                crate::word_as(mesh),
                crate::word_as(triangle)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::pathing::FAMILY,
            0x006a_7c90,
            crate::pathing::navmesh_search::add_start_node(
                e,
                crate::word_as(base),
                crate::word_as(node),
                crate::word_as(location),
                crate::word_as(start_cost)
            )
        );
    });
    typed_call!(
        crate::pathing::FAMILY,
        0x006a_7d60,
        crate::pathing::navmesh_search::search(
            e,
            crate::word_as(base),
            crate::word_as(results),
            crate::word_as(limit),
            crate::word_as(1u32)
        )
    );
    let found = typed_call!(
        crate::scene::FAMILY,
        0x0076_b610,
        crate::scene::helpers::word_8_is_zero(e, crate::word_as(results))
    )
    .into_ret()
    .bool();
    u32::from(!found)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x006a_8b60, fn_006a8b60(Ptr, u32, Ptr, u32, u32) -> u32)]
}
