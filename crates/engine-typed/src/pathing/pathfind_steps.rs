//! Three of the path finder's steps (`006d3b40`, `006d4120`, `006d4570`).

use super::layout::PathingRequest;
use engine_core::prelude::*;
use engine_core::{args, entry, typed_call, AbiFn};

/// The stack frame of a translated function: a zeroed block standing in for
/// the game's stack, addressed by the `EBP`-relative offsets the code uses.
#[derive(Clone, Copy)]
struct Frame(u32);

/// Runs `body` with a zeroed frame of the size the function reserves
/// (`locals`, from its `SUB ESP` or `__alloca_probe` size) plus slack.
fn with_frame<R>(e: &mut Engine, locals: u32, body: impl FnOnce(&mut Engine, Frame) -> R) -> R {
    e.with_stack(locals + 0x80, |e, block| {
        body(e, Frame(block.addr() + locals + 0x40))
    })
}

/// `ECX` = location, stack (flag): `PathingLocation::ResolveNavMeshInfo`
/// (Xbox PDB), returns whether the location has navmesh info.
const LOCATION_RESOLVE_NAVMESH_INFO: u32 = 0x006d_d6f0;

/// `ECX` = triangle record: constructor (constructs the reference in its
/// first 8 bytes, a `NiPoint3`-style default constructor).
const TRIANGLE_RECORD_CONSTRUCT: u32 = 0x0062_40d0;
/// `ECX` = setting object (the radius `nearby_points` searches around a
/// location).
const NEARBY_RADIUS_SETTING: u32 = 0x011d_74dc;
/// `float` 0.1: how far from an edge point towards the triangle's center
/// `nearby_points` puts its candidate.
const CENTER_FRACTION: u32 = 0x0101_e2bc;
/// `float` `FLT_MAX`.
const FLOAT_LARGEST: u32 = 0x0101_6970;

/// Copies `count` words from `source` to `destination`.
fn copy_words(e: &mut Engine, destination: u32, source: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
}

// Typed from 006d3b40
/// A point for a safe straight line: the point search first, then a solved path's last node, then
/// a random close point. The callers' third word is never read.
pub fn safe_straight_line_find(e: &mut Engine, request: Ptr<PathingRequest>, out: Ptr) -> bool {
    with_frame(e, 0x2330, |e, f| {
        let origin = typed_call!(
            crate::animation::FAMILY,
            0x0048_d150,
            crate::animation::transform::rotate_of(e, crate::word_as(request))
        )
        .addr();
        if !typed_call!(
            crate::pathing::FAMILY,
            0x006d_dc00,
            crate::pathing::location::resolve_closest(e, crate::word_as(origin))
        )
        .into_ret()
        .bool()
        {
            return false;
        }
        let start_holder = f.at(-0x28);
        let start_triangle = f.at(-0x2160);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, crate::word_as(start_holder))
        );
        e.mem.set_u16(start_triangle, 0xffff);
        let origin = typed_call!(
            crate::animation::FAMILY,
            0x0048_d150,
            crate::animation::transform::rotate_of(e, crate::word_as(request))
        )
        .addr();
        if !typed_call!(
            crate::pathing::FAMILY,
            0x006d_d640,
            crate::pathing::location::mesh_and_triangle(
                e,
                crate::word_as(origin),
                crate::word_as(start_holder),
                crate::word_as(start_triangle)
            )
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(start_holder))
            );
            return false;
        }
        let start = f.at(-0x24);
        let navmesh = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8b50,
            crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(start_holder))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(start, navmesh);
        let triangle = e.mem.u16(start_triangle);
        e.mem.set_u16(start + 4, triangle);

        let destination = typed_call!(
            crate::pathing::FAMILY,
            0x006a_9540,
            crate::pathing::search::at_34(e, crate::word_as(request))
        )
        .into_ret()
        .u32();
        if !typed_call!(
            crate::pathing::FAMILY,
            0x006d_dc00,
            crate::pathing::location::resolve_closest(e, crate::word_as(destination))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(start_holder))
            );
            return false;
        }
        let goal_holder = f.at(-0x215c);
        let goal_triangle = f.at(-0x10);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, crate::word_as(goal_holder))
        );
        e.mem.set_u16(goal_triangle, 0xffff);
        let destination = typed_call!(
            crate::pathing::FAMILY,
            0x006a_9540,
            crate::pathing::search::at_34(e, crate::word_as(request))
        )
        .into_ret()
        .u32();
        if !typed_call!(
            crate::pathing::FAMILY,
            0x006d_d640,
            crate::pathing::location::mesh_and_triangle(
                e,
                crate::word_as(destination),
                crate::word_as(goal_holder),
                crate::word_as(goal_triangle)
            )
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(goal_holder))
            );
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(start_holder))
            );
            return false;
        }
        let goal = f.at(-0x2158);
        let navmesh = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8b50,
            crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(goal_holder))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(goal, navmesh);
        let triangle = e.mem.u16(goal_triangle);
        e.mem.set_u16(goal + 4, triangle);

        let search = f.at(-0x2134);
        typed_call!(
            crate::pathing::FAMILY,
            0x006a_c0e0,
            crate::pathing::search::sl_point_search_new(e, crate::word_as(search))
        );
        let list = f.at(-0x2144);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_f800,
            crate::extra_data::arrays::navmesh_array_new(e, crate::word_as(list))
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_91d0,
            crate::pathing::pathfind_solvers_c::fill_navmesh_list(e, crate::word_as(list))
        );
        let found = typed_call!(
            crate::pathing::FAMILY,
            0x006a_c220,
            crate::pathing::slpoint::sl_point_run(
                e,
                crate::word_as(search),
                crate::word_as(request),
                crate::word_as(start),
                crate::word_as(goal)
            )
        )
        .into_ret()
        .bool();
        if found {
            typed_call!(
                crate::pathing::FAMILY,
                0x006d_3ff0,
                crate::pathing::pathfind_request_fields::copy_search_point(
                    e,
                    crate::word_as(Ptr::<()>::new(search)),
                    crate::word_as(out)
                )
            );
            safe_line_release(e, list, search, goal_holder, start_holder);
            return true;
        }

        let copy = f.at(-0x225c);
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_2420,
            crate::pathing::requests::request_construct(e, crate::word_as(copy))
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_2750,
            crate::pathing::requests::request_copy_to(
                e,
                crate::word_as(request),
                crate::word_as(copy)
            )
        );
        let solution = f.at(-0x21ac);
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_7650,
            crate::pathing::search::cache_new(e, crate::word_as(solution))
        );
        let mut result = false;
        if typed_call!(
            crate::pathing::FAMILY,
            0x006d_0b10,
            crate::pathing::pathfind_solvers_a::solve_base(
                e,
                crate::word_as(Ptr::<()>::new(copy)),
                crate::word_as(Ptr::<()>::new(solution))
            )
        )
        .into_ret()
        .bool()
        {
            let minimum = typed_call!(
                crate::pathing::FAMILY,
                0x006d_2c20,
                crate::pathing::pathfind_accessors::min_distance(e, crate::word_as(request))
            )
            .into_ret()
            .f32();
            let node_count = typed_call!(
                crate::ai::FAMILY,
                0x008b_6800,
                crate::ai::actor_steps::count_at_20(e, crate::word_as(solution))
            )
            .into_ret()
            .u32();
            let last_index = f32::from_bits(x87_store32(f64::from(node_count.wrapping_sub(1))));
            let scratch = f.at(-0x2260);
            if typed_call!(
                crate::pathing::FAMILY,
                0x006e_7e70,
                crate::pathing::solution::walk(
                    e,
                    crate::word_as(solution),
                    crate::word_as(last_index),
                    crate::word_as(minimum),
                    crate::word_as(0u32),
                    crate::word_as(scratch),
                    crate::word_as(out)
                )
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_7720,
                    crate::pathing::solution::destructor(e, crate::word_as(solution))
                );
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_2620,
                    crate::pathing::requests::request_dtor(e, crate::word_as(copy))
                );
                safe_line_release(e, list, search, goal_holder, start_holder);
                return true;
            }
            let close = f.at(-0x231c);
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_3f30,
                crate::pathing::requests::close_point_new(e, crate::word_as(close))
            );
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_2750,
                crate::pathing::requests::request_copy_to(
                    e,
                    crate::word_as(request),
                    crate::word_as(close)
                )
            );
            let destination = typed_call!(
                crate::pathing::FAMILY,
                0x006a_9540,
                crate::pathing::search::at_34(e, crate::word_as(request))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::pathing::FAMILY,
                0x006d_3ac0,
                crate::pathing::pathfind_array_entries::set_origin(
                    e,
                    crate::word_as(Ptr::<()>::new(close)),
                    crate::word_as(Ptr::<()>::new(destination))
                )
            );
            let minimum = typed_call!(
                crate::pathing::FAMILY,
                0x006d_2c20,
                crate::pathing::pathfind_accessors::min_distance(e, crate::word_as(request))
            )
            .into_ret()
            .f32();
            typed_call!(
                crate::forms::FAMILY,
                0x0050_7610,
                crate::forms::unplaced_a_004::set_float_b0(
                    e,
                    crate::word_as(close),
                    crate::word_as(minimum)
                )
            );
            let maximum = typed_call!(
                crate::pathing::FAMILY,
                0x006d_2c40,
                crate::pathing::pathfind_accessors::max_distance(e, crate::word_as(request))
            )
            .into_ret()
            .f32();
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_5ee0,
                crate::pathing::requests::opt_set_max(
                    e,
                    crate::word_as(close),
                    crate::word_as(maximum)
                )
            );
            result = typed_call!(
                crate::pathing::FAMILY,
                0x006d_34d0,
                crate::pathing::pathfind_cover::fn_006d34d0(
                    e,
                    crate::word_as(Ptr::<()>::new(close)),
                    crate::word_as(out)
                )
            )
            .into_ret()
            .bool();
            typed_call!(
                crate::pathing::FAMILY,
                0x006d_ad70,
                crate::pathing::pathfind_solvers_a::request_base_destruct(e, crate::word_as(close))
            );
        }
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_7720,
            crate::pathing::solution::destructor(e, crate::word_as(solution))
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_2620,
            crate::pathing::requests::request_dtor(e, crate::word_as(copy))
        );
        safe_line_release(e, list, search, goal_holder, start_holder);
        result
    })
}

/// The common exit of `safe_straight_line_find`: destroys the navmesh list, the point
/// search and the two navmesh holders, in that order.
fn safe_line_release(e: &mut Engine, list: u32, search: u32, goal_holder: u32, start_holder: u32) {
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f830,
        crate::extra_data::arrays::navmesh_array_drop(e, crate::word_as(list))
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x006a_c1b0,
        crate::pathing::slpoint::sl_point_dtor(e, crate::word_as(search))
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_fa40,
        crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(goal_holder))
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_fa40,
        crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(start_holder))
    );
}

// Typed from 006d4120
/// Up to `limit` points on open triangle edges near a location that is off the mesh, the best
/// first. 1 when it is on one, 2 when points were found, else 0.
pub fn nearby_points(e: &mut Engine, location: Ptr, limit: u32, out: Ptr) -> u32 {
    with_frame(e, 0x110, |e, f| {
        e.call(LOCATION_RESOLVE_NAVMESH_INFO, &args![location, 0u32]);
        if typed_call!(
            crate::pathing::FAMILY,
            0x006d_d6a0,
            crate::pathing::location::has_triangle(e, crate::word_as(location))
        )
        .into_ret()
        .bool()
        {
            return 1;
        }
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(NEARBY_RADIUS_SETTING))
        )
        .into_ret()
        .u32();
        let radius = x87_load32(e.mem.u32(setting));
        let radius_squared = x87_quiet(f32::from_bits(x87_store32(x87_mul(radius, radius))));
        let radius = f32::from_bits(x87_store32(radius));
        let list = f.at(-0x34);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_f800,
            crate::extra_data::arrays::navmesh_array_new(e, crate::word_as(list))
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_8a00,
            crate::pathing::pathfind_misc::collect_navmeshes(
                e,
                crate::word_as(location),
                crate::word_as(radius),
                crate::word_as(list)
            )
        );
        let candidates = f.at(-0x1c);
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_b3b0,
            crate::pathing::pathfind_cover_arrays::candidate_array_ctor(
                e,
                crate::word_as(candidates)
            )
        );
        let holder = f.at(-0x40);
        let mut navmesh_index = 0u32;
        loop {
            let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list));
            if navmesh_index >= count {
                break;
            }
            let entry = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, list, navmesh_index)
            );
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa20,
                crate::extra_data::arrays::navmesh_ptr_copy_new(
                    e,
                    crate::word_as(holder),
                    crate::word_as(entry)
                )
            );
            let mut triangle = 0u32;
            loop {
                let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                let triangle_count = typed_call!(
                    crate::pathing::FAMILY,
                    0x0055_8200,
                    crate::pathing::navmesh::triangle_count(e, crate::word_as(navmesh))
                )
                .into_ret()
                .u32();
                if triangle >= triangle_count {
                    break;
                }
                let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                let record = typed_call!(
                    crate::pathing::FAMILY,
                    0x0055_82f0,
                    crate::pathing::navmesh::triangle(
                        e,
                        crate::word_as(navmesh),
                        crate::word_as(triangle & 0xffff)
                    )
                )
                .addr();
                for edge in 0..3u32 {
                    let neighbour = typed_call!(
                        crate::pathing::FAMILY,
                        0x0068_f2c0,
                        crate::pathing::navmesh::link(
                            e,
                            crate::word_as(record),
                            crate::word_as(edge)
                        )
                    )
                    .into_ret()
                    .u16();
                    if neighbour != 0xffff {
                        continue;
                    }
                    let corner = typed_call!(
                        crate::pathing::FAMILY,
                        0x0055_82d0,
                        crate::pathing::navmesh::vertex(
                            e,
                            crate::word_as(record),
                            crate::word_as(edge)
                        )
                    )
                    .into_ret()
                    .u16() as u32;
                    let navmesh =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                    let start = typed_call!(
                        crate::pathing::FAMILY,
                        0x0068_f0a0,
                        crate::pathing::navmesh::vertex_point(
                            e,
                            crate::word_as(navmesh),
                            crate::word_as(corner)
                        )
                    )
                    .addr();
                    let next_edge = if edge + 1 == 3 { 0 } else { edge + 1 };
                    let corner = typed_call!(
                        crate::pathing::FAMILY,
                        0x0055_82d0,
                        crate::pathing::navmesh::vertex(
                            e,
                            crate::word_as(record),
                            crate::word_as(next_edge)
                        )
                    )
                    .into_ret()
                    .u16() as u32;
                    let navmesh =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                    let end = typed_call!(
                        crate::pathing::FAMILY,
                        0x0068_f0a0,
                        crate::pathing::navmesh::vertex_point(
                            e,
                            crate::word_as(navmesh),
                            crate::word_as(corner)
                        )
                    )
                    .addr();
                    let position = typed_call!(
                        crate::scripts::FAMILY,
                        0x005c_3420,
                        crate::scripts::quest_commands::copy_position_words(
                            e,
                            crate::word_as(location),
                            crate::word_as(f.at(-0xa4))
                        )
                    )
                    .addr();
                    let closest = f.at(-0x5c);
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006b_9c20,
                        crate::pathing::geometry::closest_on_segment(
                            e,
                            crate::word_as(closest),
                            crate::word_as(position),
                            crate::word_as(start),
                            crate::word_as(end)
                        )
                    );
                    let position = typed_call!(
                        crate::scripts::FAMILY,
                        0x005c_3420,
                        crate::scripts::quest_commands::copy_position_words(
                            e,
                            crate::word_as(location),
                            crate::word_as(f.at(-0xb0))
                        )
                    )
                    .addr();
                    let difference = f.at(-0x74);
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x0043_9ef0,
                        crate::pathing::point::subtract(
                            e,
                            crate::word_as(position),
                            crate::word_as(difference),
                            crate::word_as(closest)
                        )
                    );
                    let distance = typed_call!(
                        crate::pathing::FAMILY,
                        0x0059_5c80,
                        crate::pathing::point::length_xy_squared(e, crate::word_as(difference))
                    )
                    .into_ret()
                    .f32();
                    let within_radius = distance < radius_squared;
                    if !within_radius {
                        continue;
                    }
                    let candidate = f.at(-0x94);
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006d_4550,
                        crate::pathing::pathfind_solvers_a::path_point_construct(
                            e,
                            crate::word_as(Ptr::<()>::new(candidate))
                        )
                    );
                    let navmesh =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                    e.mem.set_u32(candidate, navmesh);
                    e.mem.set_u16(candidate + 4, triangle as u16);
                    e.mem.set_u32(candidate + 8, edge);
                    let navmesh =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                    let center = typed_call!(
                        crate::pathing::FAMILY,
                        0x0055_8220,
                        crate::pathing::navmesh::center(
                            e,
                            crate::word_as(navmesh),
                            crate::word_as(f.at(-0xbc)),
                            crate::word_as(triangle & 0xffff)
                        )
                    )
                    .addr();
                    let from_closest = typed_call!(
                        crate::pathing::FAMILY,
                        0x0043_9ef0,
                        crate::pathing::point::subtract(
                            e,
                            crate::word_as(center),
                            crate::word_as(f.at(-0xc8)),
                            crate::word_as(closest)
                        )
                    )
                    .addr();
                    let fraction = x87_quiet(e.global::<f32>(CENTER_FRACTION));
                    let step = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0045_bb20,
                        crate::dispatch::math::times(
                            e,
                            crate::word_as(from_closest),
                            crate::word_as(f.at(-0xd4)),
                            crate::word_as(fraction)
                        )
                    )
                    .addr();
                    let moved = typed_call!(
                        crate::pathing::FAMILY,
                        0x0043_9e90,
                        crate::pathing::point::add(
                            e,
                            crate::word_as(closest),
                            crate::word_as(f.at(-0xe0)),
                            crate::word_as(step)
                        )
                    )
                    .addr();
                    copy_words(e, candidate + 0xc, moved, 3);
                    e.mem.set_f32(candidate + 0x18, distance);
                    let height = x87_quiet(e.mem.f32(difference + 8));
                    e.mem.set_f32(candidate + 0x1c, height);
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006d_b400,
                        crate::pathing::pathfind_solvers_b::candidate_array_add(
                            e,
                            crate::word_as(candidates),
                            crate::word_as(candidate)
                        )
                    );
                }
                triangle += 1;
            }
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(holder))
            );
            navmesh_index += 1;
        }
        if typed_call!(
            crate::scene::FAMILY,
            0x0076_b610,
            crate::scene::helpers::word_8_is_zero(e, crate::word_as(candidates))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::pathing::FAMILY,
                0x006d_b3e0,
                crate::pathing::pathfind_cover_arrays::candidate_array_dtor(
                    e,
                    crate::word_as(candidates)
                )
            );
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_f830,
                crate::extra_data::arrays::navmesh_array_drop(e, crate::word_as(list))
            );
            return 0;
        }
        let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, candidates));
        let base = typed_call!(
            crate::pathing::FAMILY,
            0x006b_3120,
            crate::pathing::smoother_pov::edge_vert_at(
                e,
                crate::word_as(candidates),
                crate::word_as(0u32)
            )
        )
        .addr();
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_6f20,
            crate::crt::sort::qsort(
                e,
                crate::word_as(base),
                crate::word_as(count),
                crate::word_as(0x20u32),
                crate::word_as(0x006d_4020u32)
            )
        );
        let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, candidates));
        let taken = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_f5a0,
            crate::extra_data::arrays::min_word(e, crate::word_as(limit), crate::word_as(count))
        )
        .into_ret()
        .u32();
        for index in 0..taken {
            let candidate = typed_call!(
                crate::pathing::FAMILY,
                0x006b_3120,
                crate::pathing::smoother_pov::edge_vert_at(
                    e,
                    crate::word_as(candidates),
                    crate::word_as(index)
                )
            )
            .addr();
            let point = typed_call!(
                crate::pathing::FAMILY,
                0x0069_df60,
                crate::pathing::path_messages::copy_triangle_point(
                    e,
                    crate::word_as(f.at(-0xfc)),
                    crate::word_as(candidate)
                )
            )
            .addr();
            typed_call!(
                crate::pathing::FAMILY,
                0x006d_b450,
                crate::pathing::pathfind_solvers_a::path_point_array_add(
                    e,
                    crate::word_as(out),
                    crate::word_as(point)
                )
            );
        }
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_b3e0,
            crate::pathing::pathfind_cover_arrays::candidate_array_dtor(
                e,
                crate::word_as(candidates)
            )
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_f830,
            crate::extra_data::arrays::navmesh_array_drop(e, crate::word_as(list))
        );
        if taken == 0 {
            0
        } else {
            2
        }
    })
}

// Typed from 006d4570
/// Finds a point for `location` within `radius` and stores it in `out`
/// (navmesh info, triangle `u16` at +4, edge at +8, position at +0xC).
///
/// A location without navmesh info asks `nearby_points` for one point and
/// copies it. Otherwise it floods the triangles within `radius` of the
/// location: starting from the location's own triangle it marks, per
/// triangle, which of the three edges lie closer than `radius` to the
/// location (`mark_near_edges`), and follows the marked edges that have a
/// neighbour to triangles not yet in the visited list. The marked edges
/// without a neighbour go to a list; the one whose closest point is
/// nearest to the location (squared length) is the result. Fails when the
/// location has no triangle or no such edge exists.
pub fn point_near(e: &mut Engine, location: Ptr, radius: f32, out: Ptr) -> bool {
    with_frame(e, 0x180, |e, f| {
        e.call(LOCATION_RESOLVE_NAVMESH_INFO, &args![location, 0u32]);
        if !typed_call!(
            crate::pathing::FAMILY,
            0x006d_d6a0,
            crate::pathing::location::has_triangle(e, crate::word_as(location))
        )
        .into_ret()
        .bool()
        {
            let found = f.at(-0x1c);
            typed_call!(
                crate::pathing::FAMILY,
                0x006c_f200,
                crate::pathing::pathbuilder::edge_array_new(e, crate::word_as(found))
            );
            typed_call!(
                crate::pathing::FAMILY,
                0x006d_4120,
                crate::pathing::pathfind_steps::nearby_points(
                    e,
                    crate::word_as(location),
                    crate::word_as(1u32),
                    crate::word_as(Ptr::<()>::new(found))
                )
            );
            let result = if typed_call!(
                crate::scene::FAMILY,
                0x0076_b610,
                crate::scene::helpers::word_8_is_zero(e, crate::word_as(found))
            )
            .into_ret()
            .bool()
            {
                false
            } else {
                let first = typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_ee10,
                    crate::pathing::builder_arrays::edge_element(
                        e,
                        crate::word_as(found),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_f900,
                    crate::pathing::path_arrays::path_point_assign(
                        e,
                        crate::word_as(out),
                        crate::word_as(first)
                    )
                );
                true
            };
            typed_call!(
                crate::pathing::FAMILY,
                0x006c_f230,
                crate::pathing::pathbuilder::edge_array_dtor(e, crate::word_as(found))
            );
            return result;
        }
        let border_edges = f.at(-0x4c);
        typed_call!(
            crate::pathing::FAMILY,
            0x0069_b2c0,
            crate::pathing::search::edge_array_new(e, crate::word_as(border_edges))
        );
        let visited = f.at(-0x2c);
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_b4a0,
            crate::pathing::pathfind_cover_arrays::tri_fan_array_ctor(e, crate::word_as(visited))
        );
        let holder = f.at(-0x50);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, crate::word_as(holder))
        );
        let triangle = f.at(-0x58);
        let release = |e: &mut Engine| {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(holder))
            );
            typed_call!(
                crate::pathing::FAMILY,
                0x006d_b4d0,
                crate::pathing::pathfind_array_deleters::tri_fan_array_dtor(
                    e,
                    crate::word_as(visited)
                )
            );
            typed_call!(
                crate::pathing::FAMILY,
                0x0069_b2f0,
                crate::pathing::search::edge_array_drop(e, crate::word_as(border_edges))
            );
        };
        if !typed_call!(
            crate::pathing::FAMILY,
            0x006d_d640,
            crate::pathing::location::mesh_and_triangle(
                e,
                crate::word_as(location),
                crate::word_as(holder),
                crate::word_as(triangle)
            )
        )
        .into_ret()
        .bool()
        {
            release(e);
            return false;
        }
        let start = f.at(-0x3c);
        e.call(TRIANGLE_RECORD_CONSTRUCT, &args![start]);
        let start_triangle = e.mem.u16(triangle) as u32;
        let navmesh = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8b50,
            crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(holder))
        )
        .into_ret()
        .u32();
        let reference = typed_call!(
            crate::pathing::FAMILY,
            0x0069_a660,
            crate::pathing::pov::triangle_ref_set(
                e,
                crate::word_as(f.at(-0x128)),
                crate::word_as(navmesh),
                crate::word_as(start_triangle)
            )
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x0069_a690,
            crate::pathing::pov::triangle_ref_copy(
                e,
                crate::word_as(start),
                crate::word_as(reference)
            )
        );
        let marks = EdgeMarks {
            location,
            radius,
            first_scratch: -0x68,
            second_scratch: -0x74,
            position_scratch: -0x134,
        };
        mark_near_edges(
            e,
            f,
            &marks,
            MarkSource::Holder(holder),
            start_triangle,
            start,
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_b4f0,
            crate::pathing::search::append_edge(e, crate::word_as(visited), crate::word_as(start))
        );

        let mut index = 0u32;
        loop {
            let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, visited));
            if index >= count {
                break;
            }
            let current = f.at(-0x84);
            let element = typed_call!(
                crate::pathing::FAMILY,
                0x006a_1440,
                crate::pathing::navmesh::entry_12(
                    e,
                    crate::word_as(visited),
                    crate::word_as(index)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::pathing::FAMILY,
                0x006d_4ce0,
                crate::pathing::pathfind_cover_objects::assign_triangle_record(
                    e,
                    crate::word_as(Ptr::<()>::new(current)),
                    crate::word_as(Ptr::<()>::new(element))
                )
            );
            for edge in 0..3u32 {
                if e.mem.u8(current + 8 + edge) == 0 {
                    continue;
                }
                let current_navmesh = e.mem.u32(current);
                let current_triangle = e.mem.u16(current + 4) as u32;
                let record = typed_call!(
                    crate::pathing::FAMILY,
                    0x0055_82f0,
                    crate::pathing::navmesh::triangle(
                        e,
                        crate::word_as(current_navmesh),
                        crate::word_as(current_triangle)
                    )
                )
                .addr();
                let edge_reference = f.at(-0x94);
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0069_a6c0,
                    crate::pathing::pov::mesh_edge_set(
                        e,
                        crate::word_as(edge_reference),
                        crate::word_as(current_navmesh),
                        crate::word_as(current_triangle),
                        crate::word_as(edge)
                    )
                );
                let neighbour = typed_call!(
                    crate::pathing::FAMILY,
                    0x0068_f2c0,
                    crate::pathing::navmesh::link(e, crate::word_as(record), crate::word_as(edge))
                )
                .into_ret()
                .u16();
                if neighbour == 0xffff {
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x0069_b310,
                        crate::pathing::simple_arrays::append_fast_edge(
                            e,
                            crate::word_as(border_edges),
                            crate::word_as(edge_reference)
                        )
                    );
                    continue;
                }
                let other = f.at(-0xa4);
                e.call(TRIANGLE_RECORD_CONSTRUCT, &args![other]);
                let current_navmesh = e.mem.u32(current);
                if !typed_call!(
                    crate::pathing::FAMILY,
                    0x0068_f670,
                    crate::pathing::navmesh::matching_edge_of(
                        e,
                        crate::word_as(current_navmesh),
                        crate::word_as(edge_reference),
                        crate::word_as(other)
                    )
                )
                .into_ret()
                .bool()
                {
                    continue;
                }
                let mut seen = false;
                let mut probe = 0u32;
                loop {
                    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, visited));
                    if probe >= count {
                        break;
                    }
                    let element = typed_call!(
                        crate::pathing::FAMILY,
                        0x006a_1440,
                        crate::pathing::navmesh::entry_12(
                            e,
                            crate::word_as(visited),
                            crate::word_as(probe)
                        )
                    )
                    .into_ret()
                    .u32();
                    if typed_call!(
                        crate::pathing::FAMILY,
                        0x006d_4ca0,
                        crate::pathing::search::edges_equal(
                            e,
                            crate::word_as(element),
                            crate::word_as(other)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        seen = true;
                        break;
                    }
                    probe += 1;
                }
                if seen {
                    continue;
                }
                let next = f.at(-0xb8);
                e.call(TRIANGLE_RECORD_CONSTRUCT, &args![next]);
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0069_a690,
                    crate::pathing::pov::triangle_ref_copy(
                        e,
                        crate::word_as(next),
                        crate::word_as(other)
                    )
                );
                let other_triangle = e.mem.u16(other + 4) as u32;
                let marks = EdgeMarks {
                    location,
                    radius,
                    first_scratch: -0xc8,
                    second_scratch: -0xd4,
                    position_scratch: -0x140,
                };
                mark_near_edges(
                    e,
                    f,
                    &marks,
                    MarkSource::Reference(other),
                    other_triangle,
                    next,
                );
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_b4f0,
                    crate::pathing::search::append_edge(
                        e,
                        crate::word_as(visited),
                        crate::word_as(next)
                    )
                );
            }
            index += 1;
        }

        if typed_call!(
            crate::scene::FAMILY,
            0x0076_b610,
            crate::scene::helpers::word_8_is_zero(e, crate::word_as(border_edges))
        )
        .into_ret()
        .bool()
        {
            release(e);
            return false;
        }
        let best = f.at(-0xf0);
        e.call(TRIANGLE_RECORD_CONSTRUCT, &args![best]);
        let best_point = f.at(-0xe4);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, best_point));
        let mut best_distance = e.global::<f32>(FLOAT_LARGEST);
        let mut index = 0u32;
        loop {
            let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, border_edges));
            if index >= count {
                break;
            }
            let end_a = f.at(-0x100);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, end_a));
            let end_b = f.at(-0x11c);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, end_b));
            let element = typed_call!(
                crate::pathing::FAMILY,
                0x006a_1440,
                crate::pathing::navmesh::entry_12(
                    e,
                    crate::word_as(border_edges),
                    crate::word_as(index)
                )
            )
            .into_ret()
            .u32();
            let edge = e.mem.u32(element + 8);
            let element = typed_call!(
                crate::pathing::FAMILY,
                0x006a_1440,
                crate::pathing::navmesh::entry_12(
                    e,
                    crate::word_as(border_edges),
                    crate::word_as(index)
                )
            )
            .into_ret()
            .u32();
            let edge_triangle = e.mem.u16(element + 4) as u32;
            let element = typed_call!(
                crate::pathing::FAMILY,
                0x006a_1440,
                crate::pathing::navmesh::entry_12(
                    e,
                    crate::word_as(border_edges),
                    crate::word_as(index)
                )
            )
            .into_ret()
            .u32();
            let edge_navmesh = e.mem.u32(element);
            typed_call!(
                crate::pathing::FAMILY,
                0x0068_f0c0,
                crate::pathing::navmesh::edge_points(
                    e,
                    crate::word_as(edge_navmesh),
                    crate::word_as(edge_triangle),
                    crate::word_as(edge),
                    crate::word_as(end_a),
                    crate::word_as(end_b)
                )
            );
            let closest = f.at(-0x110);
            let position = typed_call!(
                crate::scripts::FAMILY,
                0x005c_3420,
                crate::scripts::quest_commands::copy_position_words(
                    e,
                    crate::word_as(location),
                    crate::word_as(f.at(-0x14c))
                )
            )
            .addr();
            typed_call!(
                crate::pathing::FAMILY,
                0x006b_9c20,
                crate::pathing::geometry::closest_on_segment(
                    e,
                    crate::word_as(closest),
                    crate::word_as(position),
                    crate::word_as(end_a),
                    crate::word_as(end_b)
                )
            );
            let position = typed_call!(
                crate::scripts::FAMILY,
                0x005c_3420,
                crate::scripts::quest_commands::copy_position_words(
                    e,
                    crate::word_as(location),
                    crate::word_as(f.at(-0x158))
                )
            )
            .addr();
            let difference = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(closest),
                    crate::word_as(f.at(-0x164)),
                    crate::word_as(position)
                )
            )
            .addr();
            let distance = typed_call!(
                crate::pathing::FAMILY,
                0x004a_7290,
                crate::pathing::point::length_squared(e, crate::word_as(difference))
            )
            .into_ret()
            .f32();
            if distance < best_distance {
                best_distance = distance;
                copy_words(e, best_point, closest, 3);
                let element = typed_call!(
                    crate::pathing::FAMILY,
                    0x006a_1440,
                    crate::pathing::navmesh::entry_12(
                        e,
                        crate::word_as(border_edges),
                        crate::word_as(index)
                    )
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006b_c870,
                    crate::pathing::pov::mesh_edge_copy(
                        e,
                        crate::word_as(best),
                        crate::word_as(element)
                    )
                );
            }
            index += 1;
        }
        let best_navmesh = e.mem.u32(best);
        let info = typed_call!(
            crate::pathing::FAMILY,
            0x0068_efb0,
            crate::pathing::navmesh::info(e, crate::word_as(best_navmesh))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(out.addr(), info);
        let best_triangle = e.mem.u16(best + 4);
        e.mem.set_u16(out.addr() + 4, best_triangle);
        let best_edge = e.mem.u32(best + 8);
        e.mem.set_u32(out.addr() + 8, best_edge);
        copy_words(e, out.addr() + 0xc, best_point, 3);
        release(e);
        true
    })
}

/// Where `mark_near_edges` takes the navmesh from.
enum MarkSource {
    /// A navmesh holder (read through `NiPointer::Get`).
    Holder(u32),
    /// A triangle reference whose first word is the navmesh.
    Reference(u32),
}

/// What `mark_near_edges` needs besides the engine and the frame: the
/// location, the radius and the `EBP`-relative offsets of the scratch
/// locals the two call sites use.
struct EdgeMarks {
    location: Ptr,
    radius: f32,
    first_scratch: i32,
    second_scratch: i32,
    position_scratch: i32,
}

/// The part of `point_near` that marks the edges of a triangle that lie
/// closer than the radius to the location: for each of the three edges it
/// gets the edge's end points (`0068f0c0`, into two scratch points) and sets
/// the byte `record + 8 + edge` when the radius is greater than the
/// distance from the location to the segment (`006b9b10`, compared in
/// `ST0`). The game has this code twice in the function (for the first
/// triangle and for each new neighbour); only the scratch locals differ.
fn mark_near_edges(
    e: &mut Engine,
    f: Frame,
    marks: &EdgeMarks,
    source: MarkSource,
    triangle: u32,
    record: u32,
) {
    for edge in 0..3u32 {
        let end_a = f.at(marks.first_scratch);
        let end_b = f.at(marks.second_scratch);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, end_a));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, end_b));
        let navmesh = match source {
            MarkSource::Holder(holder) => {
                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder))
            }
            MarkSource::Reference(reference) => e.mem.u32(reference),
        };
        typed_call!(
            crate::pathing::FAMILY,
            0x0068_f0c0,
            crate::pathing::navmesh::edge_points(
                e,
                crate::word_as(navmesh),
                crate::word_as(triangle),
                crate::word_as(edge),
                crate::word_as(end_a),
                crate::word_as(end_b)
            )
        );
        let position = typed_call!(
            crate::scripts::FAMILY,
            0x005c_3420,
            crate::scripts::quest_commands::copy_position_words(
                e,
                crate::word_as(marks.location),
                crate::word_as(f.at(marks.position_scratch))
            )
        )
        .addr();
        let distance = typed_call!(
            crate::pathing::FAMILY,
            0x006b_9b10,
            crate::pathing::pov::distance_to_segment(
                e,
                crate::word_as(position),
                crate::word_as(end_a),
                crate::word_as(end_b),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .f64();
        e.mem
            .set_u8(record + 8 + edge, ((marks.radius as f64) > distance) as u8);
    }
}

impl Frame {
    /// The address of the local at `EBP + offset` (the offsets are negative
    /// for locals).
    fn at(self, offset: i32) -> u32 {
        self.0.wrapping_add(offset as u32)
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x006d_3b40,
            safe_straight_line_find(Ptr<PathingRequest>, Ptr) -> bool
        ),
        entry!(0x006d_4120, nearby_points(Ptr, u32, Ptr) -> u32),
        entry!(0x006d_4570, point_near(Ptr, f32, Ptr) -> bool),
    ]
}
