//! Native conversions for the `PathSmoother` functions of batch `unplaced-a-011` (`run_006ed510`,
//! 40 functions from `006ed510` through `006f2270`).
//!
//! Smoothing runs on both thread types. Float stores round at the same boundaries as
//! the original point operations and the intermediate angle and distance calculations.

use super::builder_build::copy_point;
use super::{
    builder_arrays, location, navmesh, navmesh_info_map, navmesh_util_grid, navmeshmath,
    navmeshrender, path_arrays, pathbuilder, pathfind_misc, pathfind_solvers_c, placement_new,
    point, pov, pov_search, pov_search_misc, search, smoother, smoother_pov, solution, FAMILY,
};
use crate::{ai, animation, cell_refs, dispatch, draw_f, extra_data, forms, scene, scripts};
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `PathSmoother` field offsets (PC layout).
const START_LOCATION: u32 = 0x08;
const GOAL_LOCATION: u32 = 0x14;
const TRIANGLES: u32 = 0x20;
const EDGES: u32 = 0x24;
const SOLUTION: u32 = 0x28;
const SMOOTHING_RADIUS: u32 = 0x2c;
const SCRAP_HEAP: u32 = 0x30;
const LEFT_VERTS: u32 = 0x40;
const RIGHT_VERTS: u32 = 0x54;
const LEFT_EDGES: u32 = 0x68;
const RIGHT_EDGES: u32 = 0x7c;
const PATH_EDGES: u32 = 0x90;
const STRAIGHTENED_PATH: u32 = 0xa4;

/// Translated-only and overridable callees kept as `e.call`.
const POINT_EQUAL: u32 = 0x0043_90c0;
const HANDLE_CONSTRUCT: u32 = 0x0062_40d0;
const LOCATION_FROM_POINT_AND_LOCATION: u32 = 0x006d_d0d0;
const SCRAP_ARRAY_CONSTRUCT: u32 = 0x006f_2510;
const NODE_LOCATION: u32 = 0x0071_7e50;
const SCRAP_ALLOCATE: u32 = 0x00aa_54a0;

/// Function-pointer callbacks passed as addresses.
const POINT_DEFAULT_ADDR: u32 = 0x0068_15c0;
const FLAG_COMPARE_ADDR: u32 = 0x006c_f760;

/// Read-only executable data addresses.
const ZERO_POINT: u32 = 0x011f_426c;
const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const SIDE_AXIS: u32 = 0x011a_9484;
const ANGLE_OFFSET: u32 = 0x0101_ff40;
const ANGLE_FACTOR: u32 = 0x0101_1588;
const STRAIGHT_LIMIT: u32 = 0x0102_17d8;
const RADIUS_FACTOR: u32 = 0x0101_6ff0;
const MIDPOINT_FACTOR: u32 = 0x0101_6248;
const SPREAD_FACTOR: u32 = 0x0101_3ea4;
const PROBE_OFFSET: u32 = 0x011a_946c;
const INSERT_PUSH_FACTOR: u32 = 0x0101_e2bc;
const NEAR_FACTOR: u32 = 0x0106_682c;
const BEND_LIMIT: u32 = 0x0101_8a90;
const TRIANGLE_TOLERANCE: u32 = 0x0106_b158;

#[inline]
fn array_is_empty(e: &mut Engine, array: u32) -> bool {
    typed_call!(
        scene::FAMILY,
        0x0076_b610,
        scene::helpers::word_8_is_zero(e, Ptr::new(array))
    )
}

#[inline]
fn append_edge_word(e: &mut Engine, array: u32, slot: u32) {
    typed_call!(
        ai::FAMILY,
        0x007c_b2e0,
        ai::components::hitdata_update_array_reserve_slot(e, Ptr::new(array), Ptr::new(slot))
    );
}

#[inline]
fn last_word(e: &mut Engine, array: u32) -> u32 {
    let slot = typed_call!(FAMILY, 0x006f_2270, array_last_element(e, Ptr::new(array)));
    e.mem.u32(slot)
}

#[inline]
fn last_of(e: &mut Engine, this: Ptr, offset: u32) -> u32 {
    last_word(e, this.addr().wrapping_add(offset))
}

#[inline]
fn first_of(e: &mut Engine, array: u32) -> u32 {
    let slot = typed_call!(
        FAMILY,
        0x006d_f160,
        search::first_element(e, crate::word_as(array))
    );
    e.mem.u32(slot)
}

#[inline]
fn path_edge(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let slot = super::obstacle_debug::array_at(e, this.addr().wrapping_add(PATH_EDGES), index);
    e.mem.u32(slot)
}

#[inline]
fn edge_field(e: &mut Engine, this: Ptr, index: u32, offset: u32) -> u32 {
    path_edge(e, this, index).wrapping_add(offset)
}

#[inline]
fn record_at(e: &mut Engine, array: u32, index: u32) -> u32 {
    let slot = typed_call!(
        FAMILY,
        0x006a_7ad0,
        search::element(e, Ptr::new(array), index)
    );
    e.mem.u32(slot)
}

#[inline]
fn point_sub(e: &mut Engine, lhs: u32, out: u32, rhs: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0043_9ef0,
        point::subtract(
            e,
            crate::word_as(lhs),
            crate::word_as(out),
            crate::word_as(rhs)
        )
    )
    .addr()
}

#[inline]
fn sum_points(e: &mut Engine, lhs: u32, out: u32, rhs: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0043_9e90,
        point::add(
            e,
            crate::word_as(lhs),
            crate::word_as(out),
            crate::word_as(rhs)
        )
    )
    .addr()
}

#[inline]
fn scale_on_right(e: &mut Engine, pt: u32, out: u32, scale_bits: u32) -> u32 {
    let scale = f32::from_bits(scale_bits);
    typed_call!(
        dispatch::FAMILY,
        0x0045_bb20,
        dispatch::math::times(e, crate::word_as(pt), crate::word_as(out), scale)
    )
    .addr()
}

#[inline]
fn scale_on_left(e: &mut Engine, out: u32, scale_bits: u32, pt: u32) -> u32 {
    let scale = f32::from_bits(scale_bits);
    typed_call!(
        FAMILY,
        0x004a_3760,
        point::scaled(e, crate::word_as(out), scale, crate::word_as(pt))
    )
    .addr()
}

#[inline]
fn point_dot_st0(e: &mut Engine, a: u32, b: u32) -> f64 {
    typed_call!(
        leaf::FAMILY,
        0x004b_6190,
        leaf::point3_dot(e, a, b);
        registers a, b
    )
    .st0
}

#[inline]
fn nav_mesh_handle(e: &mut Engine, mesh: u32) -> u32 {
    typed_call!(FAMILY, 0x0068_efb0, navmesh::info(e, crate::word_as(mesh)))
}

#[inline]
fn crosses_2d(e: &mut Engine, a: u32, b: u32, c: u32, d: u32) -> bool {
    typed_call!(
        FAMILY,
        0x0069_6540,
        navmesh_util_grid::segments_intersect_2d(
            e,
            Ptr::new(a),
            Ptr::new(b),
            Ptr::new(c),
            Ptr::new(d)
        )
    )
}

#[inline]
fn same_point(e: &mut Engine, pt: u32, other: u32) -> bool {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_90c0,
        crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
            e,
            crate::word_as(pt),
            crate::word_as(other)
        )
    ))
    .u8()
        != 0
}

#[inline]
fn scrap_block(e: &mut Engine, this: Ptr, size: u32) -> (u32, u32) {
    let align = e.global::<u32>(SCRAP_ALIGNMENT);
    let heap = this.addr().wrapping_add(SCRAP_HEAP);
    let block = e.call(SCRAP_ALLOCATE, &args![heap, size, align]).u32();
    let placed = typed_call!(
        FAMILY,
        0x006e_6da0,
        placement_new::placement_new(e, size, block)
    );
    (block, placed)
}

#[inline]
fn insert_edge_word(e: &mut Engine, array: u32, index: u32, value: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        typed_call!(
            ai::FAMILY,
            0x006f_23d0,
            ai::actor_state::bs_simple_array_update_append(e, Ptr::new(array), index, slot.addr())
        );
    });
}

#[inline]
fn set_vertex_triangle(e: &mut Engine, vertex: u32, record: u32) {
    let mesh = e.mem.u32(record);
    let handle = nav_mesh_handle(e, mesh);
    e.mem.set_u32(vertex.wrapping_add(0x24), handle);
    let tri = e.mem.u16(record.wrapping_add(4));
    e.mem.set_u16(vertex.wrapping_add(0x28), tri);
}

#[inline]
fn search_edge_points(e: &mut Engine, this: Ptr, index: u32, first: u32, second: u32) {
    let edges = e.mem.u32(this.addr().wrapping_add(EDGES));
    let edge = typed_call!(
        FAMILY,
        0x006a_7af0,
        navmesh::entry_12_of(e, crate::word_as(edges), index)
    );
    let edge_word = i32::from_ne_bytes(e.mem.u32(edge.wrapping_add(8)).to_ne_bytes());
    let edges = e.mem.u32(this.addr().wrapping_add(EDGES));
    let tri_rec = typed_call!(
        FAMILY,
        0x006a_7af0,
        navmesh::entry_12_of(e, crate::word_as(edges), index)
    );
    let tri_idx = e.mem.u16(tri_rec.wrapping_add(4));
    let edges = e.mem.u32(this.addr().wrapping_add(EDGES));
    let mesh_rec = typed_call!(
        FAMILY,
        0x006a_7af0,
        navmesh::entry_12_of(e, crate::word_as(edges), index)
    );
    let mesh = e.mem.u32(mesh_rec);
    typed_call!(
        FAMILY,
        0x0068_f0c0,
        navmesh::edge_points(
            e,
            crate::word_as(mesh),
            tri_idx,
            edge_word,
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

#[inline]
fn triangle_normal(e: &mut Engine, this: Ptr, index: u32, out: u32) {
    let triangles = e.mem.u32(this.addr().wrapping_add(TRIANGLES));
    let rec = typed_call!(
        FAMILY,
        0x006d_ad90,
        search::entry_14_of(e, crate::word_as(triangles), index)
    );
    let tri_idx = e.mem.u16(rec.wrapping_add(4));
    let triangles = e.mem.u32(this.addr().wrapping_add(TRIANGLES));
    let rec = typed_call!(
        FAMILY,
        0x006d_ad90,
        search::entry_14_of(e, crate::word_as(triangles), index)
    );
    let mesh = e.mem.u32(rec);
    typed_call!(
        FAMILY,
        0x0069_71e0,
        navmesh::plane_normal(e, crate::word_as(mesh), crate::word_as(out), tri_idx)
    );
}

#[inline]
fn location_destruct(e: &mut Engine, loc: u32) {
    typed_call!(
        forms::FAMILY,
        0x004f_f7e0,
        forms::fields::write_save_game_vtable(e, Ptr::new(loc))
    );
}

// Typed from 006ed510
/// Destroys the embedded `EdgeList` array at `UniqueVert + 0x2c` via `006f25d0` (`thiscall`).
pub fn unique_vert_destruct(e: &mut Engine, this: Ptr) {
    typed_call!(
        ai::FAMILY,
        0x006f_25d0,
        ai::operations::bs_simple_array_destruct(e, Ptr::new(this.addr().wrapping_add(0x2c)))
    );
}

// Typed from 006ed530
/// Top-level `PathSmoother` pass (`thiscall`): populates smoother inputs and radius, handles the
/// single-triangle fast path, reserves/clears working arrays, runs all smoothing/avoidance stages,
/// and writes the straightened path and tangents into `pSolution`.
#[allow(clippy::too_many_arguments)]
pub fn smooth_path(
    e: &mut Engine,
    this: Ptr,
    request: u32,
    triangles: u32,
    edges: u32,
    start: Ptr,
    goal: Ptr,
    solution_ptr: u32,
    bad_nodes: u32,
    always_finish: u8,
) -> u8 {
    let base = this.addr();
    e.mem.set_u32(base.wrapping_add(4), request);
    copy_point(e, base.wrapping_add(START_LOCATION), start.addr());
    copy_point(e, base.wrapping_add(GOAL_LOCATION), goal.addr());
    e.mem.set_u32(base.wrapping_add(TRIANGLES), triangles);
    e.mem.set_u32(base.wrapping_add(EDGES), edges);
    e.mem.set_u32(base.wrapping_add(SOLUTION), solution_ptr);
    e.mem.set_u32(base, bad_nodes);
    let req = e.mem.u32(base.wrapping_add(4));
    let radius = x87_store32(typed_call!(
        FAMILY,
        0x0069_ef80,
        search::request_radius(e, Ptr::new(req))
    ));
    e.mem.set_u32(base.wrapping_add(SMOOTHING_RADIUS), radius);
    if super::builder_build::array_size(e, triangles) == 1 {
        for pt in [start, goal] {
            let tri = typed_call!(
                FAMILY,
                0x006b_3160,
                search::entry_14(e, crate::word_as(triangles), 0u32)
            );
            let mesh = e.mem.u32(tri);
            let handle = nav_mesh_handle(e, mesh);
            typed_call!(
                FAMILY,
                0x006e_d730,
                add_point_to_solution(e, this, pt.addr(), handle)
            );
        }
        return 1;
    }
    for array in [LEFT_VERTS, RIGHT_VERTS, LEFT_EDGES, RIGHT_EDGES, PATH_EDGES] {
        let count = super::builder_build::array_size(e, edges);
        typed_call!(
            ai::FAMILY,
            0x0084_b5c0,
            ai::process_tasks::bs_simple_array_set_reserved_size(
                e,
                Ptr::new(base.wrapping_add(array)),
                count << 1
            )
        );
    }
    for array in [LEFT_VERTS, RIGHT_VERTS, LEFT_EDGES, RIGHT_EDGES, PATH_EDGES] {
        typed_call!(
            dispatch::FAMILY,
            0x0084_54f0,
            dispatch::refs::array_clear(e, Ptr::new(base.wrapping_add(array)), 0u8)
        );
    }
    typed_call!(FAMILY, 0x006e_d850, build_corridor_lists(e, this));
    typed_call!(FAMILY, 0x006e_ef80, shrink_all_vertices(e, this));
    let valid = typed_call!(FAMILY, 0x006e_f920, validate_shrunk_corridor(e, this));
    typed_call!(FAMILY, 0x006f_02e0, sync_path_edge_shrunk_points(e, this));
    typed_call!(FAMILY, 0x006f_03a0, compute_path_edge_centers(e, this));
    typed_call!(FAMILY, 0x006f_0450, compute_best_edge_points(e, this));
    typed_call!(FAMILY, 0x006f_0d20, mark_and_interpolate_water(e, this));
    typed_call!(FAMILY, 0x006f_10d0, straighten_corridor_path(e, this));
    typed_call!(FAMILY, 0x006f_1440, apply_obstacle_avoidance(e, this));
    if always_finish != 0 || array_is_empty(e, bad_nodes) {
        typed_call!(
            FAMILY,
            0x006f_1c10,
            append_straightened_to_solution(e, this, 1u8, 1u8)
        );
        typed_call!(FAMILY, 0x006f_1d30, compute_solution_tangents(e, this));
    }
    valid
}

// Typed from 006ed730
/// Constructs a stack `PathingLocation` from `(point, handle)`, appends it to `pSolution`, and
/// destroys the temporary (`thiscall`).
pub fn add_point_to_solution(e: &mut Engine, this: Ptr, pt: u32, handle: u32) {
    e.with_stack(0x28, |e, loc| {
        typed_call!(
            FAMILY,
            0x006d_cf20,
            location::new_in(
                e,
                crate::word_as(loc),
                crate::word_as(pt),
                crate::word_as(handle)
            )
        );
        typed_call!(
            FAMILY,
            0x006e_d7a0,
            append_location_to_solution(e, this, loc.addr())
        );
        location_destruct(e, loc.addr());
    });
}

// Typed from 006ed7a0
/// Appends `loc` with `ZERO_POINT` to the solution via `0069f920` (`thiscall`).
pub fn append_location_to_solution(e: &mut Engine, this: Ptr, loc: u32) {
    let sol = e.mem.u32(this.addr().wrapping_add(SOLUTION));
    typed_call!(
        FAMILY,
        0x0069_f920,
        pov_search_misc::append_node(e, Ptr::new(sol), loc, ZERO_POINT)
    );
}

// Typed from 006ed7d0
/// Tests whether segment `(a, b)` intersects the shrunk segment of every `PathEdge` in the
/// inclusive unsigned range `first..=last`, returning 0 on the first miss or 1 if all pass
/// (`thiscall`).
pub fn segment_crosses_edge_range(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    last: u32,
    a: u32,
    b: u32,
) -> u8 {
    let edges = this.addr().wrapping_add(PATH_EDGES);
    let mut index = first;
    while index <= last {
        let slot = super::obstacle_debug::array_at(e, edges, index);
        let right = e.mem.u32(slot).wrapping_add(0x2c);
        let slot = super::obstacle_debug::array_at(e, edges, index);
        let left = e.mem.u32(slot).wrapping_add(0x20);
        if !crosses_2d(e, left, right, a, b) {
            return 0;
        }
        index = index.wrapping_add(1);
    }
    1
}

/// Joins search edge `index` (endpoints at `EBP-0x10` and `EBP-0x1c`) to the left or right chain,
/// falling back to `NavMesh::GetMatchingEdge_ov3` when neither endpoint directly matches.
fn join_corridor_edge(e: &mut Engine, this: Ptr, frame: u32, index: u32) {
    let at = |k: u32| frame.wrapping_add(0x80).wrapping_sub(k);
    let (a, b) = (at(0x10), at(0x1c));
    let last_left = last_of(e, this, LEFT_VERTS);
    if same_point(e, a, last_left) {
        typed_call!(FAMILY, 0x006e_e390, add_right_vertex(e, this, b, index));
        return;
    }
    let last_right = last_of(e, this, RIGHT_VERTS);
    if same_point(e, a, last_right) {
        typed_call!(FAMILY, 0x006e_e150, add_left_vertex(e, this, b, index));
        return;
    }
    let last_left = last_of(e, this, LEFT_VERTS);
    if same_point(e, b, last_left) {
        typed_call!(FAMILY, 0x006e_e390, add_right_vertex(e, this, a, index));
        return;
    }
    let last_right = last_of(e, this, RIGHT_VERTS);
    if same_point(e, b, last_right) {
        typed_call!(FAMILY, 0x006e_e150, add_left_vertex(e, this, a, index));
        return;
    }
    let (mesh_out, tri_out, edge_out) = (at(0x64), at(0x38), at(0x48));
    e.mem.set_u32(mesh_out, 0);
    e.mem.set_u16(tri_out, 0xffff);
    e.mem.set_u32(edge_out, u32::MAX);
    let prev = index.wrapping_sub(1);
    let edges = e.mem.u32(this.addr().wrapping_add(EDGES));
    let prev_edge = typed_call!(
        FAMILY,
        0x006a_7af0,
        navmesh::entry_12_of(e, crate::word_as(edges), prev)
    );
    let edge_word = i32::from_ne_bytes(e.mem.u32(prev_edge.wrapping_add(8)).to_ne_bytes());
    let triangles = e.mem.u32(this.addr().wrapping_add(TRIANGLES));
    let prev_tri = typed_call!(
        FAMILY,
        0x006d_ad90,
        search::entry_14_of(e, crate::word_as(triangles), prev)
    );
    let tri_idx = e.mem.u16(prev_tri.wrapping_add(4));
    let triangles = e.mem.u32(this.addr().wrapping_add(TRIANGLES));
    let prev_tri = typed_call!(
        FAMILY,
        0x006d_ad90,
        search::entry_14_of(e, crate::word_as(triangles), prev)
    );
    let search_mesh = e.mem.u32(prev_tri);
    typed_call!(
        FAMILY,
        0x0068_f460,
        navmesh::matching_edge(
            e,
            crate::word_as(search_mesh),
            tri_idx,
            edge_word,
            Ptr::new(mesh_out),
            Ptr::new(tri_out),
            Ptr::new(edge_out)
        )
    );
    let (c, d) = (at(0x34), at(0x44));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, c));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, d));
    let match_mesh = e.mem.u32(mesh_out);
    let match_tri = e.mem.u16(tri_out);
    let match_edge = i32::from_ne_bytes(e.mem.u32(edge_out).to_ne_bytes());
    typed_call!(
        FAMILY,
        0x0068_f0c0,
        navmesh::edge_points(
            e,
            crate::word_as(match_mesh),
            match_tri,
            match_edge,
            crate::word_as(c),
            crate::word_as(d)
        )
    );
    let (left_pt, right_pt) = (at(0x60), at(0x54));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, left_pt));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, right_pt));
    let last_right = last_of(e, this, RIGHT_VERTS);
    if same_point(e, last_right, c) {
        copy_point(e, left_pt, d);
        copy_point(e, right_pt, c);
    } else {
        copy_point(e, left_pt, c);
        copy_point(e, right_pt, d);
    }
    if same_point(e, a, left_pt) {
        typed_call!(FAMILY, 0x006e_e390, add_right_vertex(e, this, b, index));
    } else if same_point(e, a, right_pt) {
        typed_call!(FAMILY, 0x006e_e150, add_left_vertex(e, this, b, index));
    } else if same_point(e, b, left_pt) {
        typed_call!(FAMILY, 0x006e_e390, add_right_vertex(e, this, a, index));
    } else if same_point(e, b, right_pt) {
        typed_call!(FAMILY, 0x006e_e150, add_left_vertex(e, this, a, index));
    }
}

// Typed from 006ed850
/// Builds the left/right vertex lists, bounds edges, and path edges from the search triangles
/// and portal edges (`thiscall`).
pub fn build_corridor_lists(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x006e_dbc0, add_start_vertex(e, this));
    e.with_stack(0x80, |e, frame| {
        let at = |k: u32| frame.addr().wrapping_add(0x80).wrapping_sub(k);
        let (a, b) = (at(0x10), at(0x1c));
        let mut index = 0u32;
        loop {
            let edges = e.mem.u32(this.addr().wrapping_add(EDGES));
            if index >= super::builder_build::array_size(e, edges) {
                break;
            }
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, a));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, b));
            search_edge_points(e, this, index, a, b);
            if index == 0 {
                let start = this.addr().wrapping_add(START_LOCATION);
                let to_start = point_sub(e, a, at(0x7c), start);
                let across = point_sub(e, a, at(0x70), b);
                typed_call!(
                    forms::FAMILY,
                    0x004b_3800,
                    forms::impact_records::compute_cross_product(
                        e,
                        crate::word_as(across),
                        Ptr::new(at(0x28)),
                        crate::word_as(to_start)
                    )
                );
                let z = x87_load32(e.mem.u32(at(0x20)));
                if z > e.global::<f64>(DOUBLE_ZERO) {
                    typed_call!(FAMILY, 0x006e_dd30, add_first_edge(e, this, b, a));
                } else {
                    typed_call!(FAMILY, 0x006e_dd30, add_first_edge(e, this, a, b));
                }
            } else {
                join_corridor_edge(e, this, frame.addr(), index);
            }
            index = index.wrapping_add(1);
        }
    });
    typed_call!(FAMILY, 0x006e_e5d0, add_goal_vertex(e, this));
}

// Typed from 006edbc0
/// Allocates the start `UniqueVert` on the first search triangle at `StartLocation` and appends
/// it to both `LeftVerts` and `RightVerts` (`thiscall`).
pub fn add_start_vertex(e: &mut Engine, this: Ptr) {
    let vert = typed_call!(FAMILY, 0x006e_dc40, alloc_unique_vert(e, this));
    let triangles = e.mem.u32(this.addr().wrapping_add(TRIANGLES));
    let first = typed_call!(
        FAMILY,
        0x006b_3180,
        smoother_pov::triangle_first(e, Ptr::new(triangles))
    )
    .addr();
    set_vertex_triangle(e, vert, first);
    copy_point(e, vert, this.addr().wrapping_add(START_LOCATION));
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), vert);
        append_edge_word(e, this.addr().wrapping_add(LEFT_VERTS), slot.addr());
        append_edge_word(e, this.addr().wrapping_add(RIGHT_VERTS), slot.addr());
    });
}

// Typed from 006edc40
/// Allocates a 0x40-byte `UniqueVert` from the smoother's scrap heap and placement-constructs it
/// via `006edce0` (`thiscall`).
pub fn alloc_unique_vert(e: &mut Engine, this: Ptr) -> u32 {
    let (block, placed) = scrap_block(e, this, 0x40);
    if placed != 0 {
        let heap = typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, this.addr().wrapping_add(SCRAP_HEAP))
        );
        typed_call!(
            FAMILY,
            0x006e_dce0,
            unique_vert_construct(e, Ptr::new(placed), heap)
        );
    }
    block
}

// Typed from 006edce0
/// Constructs a `UniqueVert` (`thiscall`): default-constructs its four embedded point/handle
/// fields and initializes the scrap edge list at `+0x2c`.
pub fn unique_vert_construct(e: &mut Engine, this: Ptr, heap: u32) -> Ptr {
    let base = this.addr();
    for offset in [0u32, 0xc, 0x18, 0x24] {
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, base.wrapping_add(offset))
        );
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x006f_2510,
        crate::ai::ai_059::fn_006f2510(
            e,
            crate::word_as(base.wrapping_add(0x2c)),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(heap)
        )
    );
    this
}

/// Initializes an opening `BoundsEdge` from the last vertex of `verts` to `end`.
fn fill_bounds_edge(e: &mut Engine, this: Ptr, bounds: u32, verts: u32, end: u32, edge: u32) {
    let start = last_of(e, this, verts);
    e.mem.set_u32(bounds, start);
    e.mem.set_u32(bounds.wrapping_add(4), end);
    let mesh = e.mem.u32(edge);
    let handle = nav_mesh_handle(e, mesh);
    e.mem.set_u32(bounds.wrapping_add(8), handle);
    let tri = e.mem.u16(edge.wrapping_add(4));
    e.mem.set_u16(bounds.wrapping_add(0xc), tri);
    e.mem.set_u32(bounds.wrapping_add(0x10), u32::MAX);
    e.mem.set_u32(bounds.wrapping_add(0x18), 0);
    e.mem.set_u8(bounds.wrapping_add(0x14), 1);
}

// Typed from 006edd30
/// Seeds the corridor with the first portal edge (`thiscall`): allocates left/right vertices,
/// opening bounds edges, and the initial `PathEdge` with triangle normal dot product.
pub fn add_first_edge(e: &mut Engine, this: Ptr, left: u32, right: u32) {
    let base = this.addr();
    e.with_stack(0x34, |e, frame| {
        let at = |k: u32| frame.addr().wrapping_add(0x34).wrapping_sub(k);
        let left_vert = typed_call!(FAMILY, 0x006e_dc40, alloc_unique_vert(e, this));
        e.mem.set_u32(at(0x30), left_vert);
        let edges = e.mem.u32(base.wrapping_add(EDGES));
        let edge = typed_call!(
            FAMILY,
            0x006c_ed70,
            builder_arrays::first_space(e, crate::word_as(edges))
        );
        set_vertex_triangle(e, left_vert, edge);
        copy_point(e, left_vert, left);
        let right_vert = typed_call!(FAMILY, 0x006e_dc40, alloc_unique_vert(e, this));
        e.mem.set_u32(at(0x2c), right_vert);
        set_vertex_triangle(e, right_vert, edge);
        copy_point(e, right_vert, right);
        let left_bounds = typed_call!(FAMILY, 0x006e_dfc0, alloc_bounds_edge(e, this));
        e.mem.set_u32(at(0x10), left_bounds);
        fill_bounds_edge(e, this, left_bounds, LEFT_VERTS, left_vert, edge);
        let right_bounds = typed_call!(FAMILY, 0x006e_dfc0, alloc_bounds_edge(e, this));
        e.mem.set_u32(at(0x14), right_bounds);
        fill_bounds_edge(e, this, right_bounds, RIGHT_VERTS, right_vert, edge);
        let path = typed_call!(FAMILY, 0x006e_e070, alloc_path_edge(e, this));
        e.mem.set_u32(at(0x1c), path);
        e.mem.set_u32(path, left_vert);
        e.mem.set_u32(path.wrapping_add(4), right_vert);
        let mesh = e.mem.u32(edge);
        let handle = nav_mesh_handle(e, mesh);
        e.mem.set_u32(path.wrapping_add(0x3c), handle);
        let tri = e.mem.u16(edge.wrapping_add(4));
        e.mem.set_u16(path.wrapping_add(0x40), tri);
        let word = e.mem.u32(edge.wrapping_add(8));
        e.mem.set_u32(path.wrapping_add(0x44), word);
        e.mem.set_u32(path.wrapping_add(0x48), 0);
        e.mem.set_u32(path.wrapping_add(0x4c), left_bounds);
        e.mem.set_u32(path.wrapping_add(0x50), right_bounds);
        append_edge_word(e, left_vert.wrapping_add(0x2c), at(0x1c));
        append_edge_word(e, right_vert.wrapping_add(0x2c), at(0x1c));
        triangle_normal(e, this, 0, at(0x28));
        triangle_normal(e, this, 1, at(0xc));
        let dot = point_dot_st0(e, at(0x28), at(0xc));
        e.mem.set_u32(path.wrapping_add(0x38), x87_store32(dot));
        append_edge_word(e, base.wrapping_add(LEFT_VERTS), at(0x30));
        append_edge_word(e, base.wrapping_add(RIGHT_VERTS), at(0x2c));
        append_edge_word(e, base.wrapping_add(LEFT_EDGES), at(0x10));
        append_edge_word(e, base.wrapping_add(RIGHT_EDGES), at(0x14));
        append_edge_word(e, base.wrapping_add(PATH_EDGES), at(0x1c));
    });
}

// Typed from 006edfc0
/// Allocates a 0x1c-byte `BoundsEdge` from the smoother's scrap heap and constructs it via
/// `006ee050` (`thiscall`).
pub fn alloc_bounds_edge(e: &mut Engine, this: Ptr) -> u32 {
    let (block, placed) = scrap_block(e, this, 0x1c);
    if placed != 0 {
        typed_call!(
            FAMILY,
            0x006e_e050,
            bounds_edge_construct(e, Ptr::new(placed))
        );
    }
    block
}

// Typed from 006ee050
/// Constructs a `BoundsEdge` by initializing its edge handle at `+8` (`thiscall`).
pub fn bounds_edge_construct(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_40d0,
        crate::havok::collision_listener::construct_record(
            e,
            crate::word_as(this.addr().wrapping_add(8))
        )
    );
    this
}

// Typed from 006ee070
/// Allocates a 0x58-byte `PathEdge` from the smoother's scrap heap and constructs it via
/// `006ee100` (`thiscall`).
pub fn alloc_path_edge(e: &mut Engine, this: Ptr) -> u32 {
    let (block, placed) = scrap_block(e, this, 0x58);
    if placed != 0 {
        typed_call!(
            FAMILY,
            0x006e_e100,
            path_edge_construct(e, Ptr::new(placed))
        );
    }
    block
}

// Typed from 006ee100
/// Constructs a `PathEdge`: initializes its four point members and the edge handle at `+0x3c`
/// (`thiscall`).
pub fn path_edge_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    for offset in [8u32, 0x14, 0x20, 0x2c] {
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, base.wrapping_add(offset))
        );
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_40d0,
        crate::havok::collision_listener::construct_record(
            e,
            crate::word_as(base.wrapping_add(0x3c))
        )
    );
    this
}

/// Appends a vertex, bounds edge, and path edge on either the left (`left = true`) or right side.
fn add_side_vertex(e: &mut Engine, this: Ptr, pt: u32, index: u32, left: bool) {
    let base = this.addr();
    let (verts, other_verts, side_edges, other_edges, step) = if left {
        (LEFT_VERTS, RIGHT_VERTS, LEFT_EDGES, RIGHT_EDGES, 1i32)
    } else {
        (RIGHT_VERTS, LEFT_VERTS, RIGHT_EDGES, LEFT_EDGES, 2i32)
    };
    e.with_stack(0x2c, |e, frame| {
        let at = |k: u32| frame.addr().wrapping_add(0x2c).wrapping_sub(k);
        let vert = typed_call!(FAMILY, 0x006e_dc40, alloc_unique_vert(e, this));
        e.mem.set_u32(at(0x28), vert);
        let edges = e.mem.u32(base.wrapping_add(EDGES));
        let edge = typed_call!(
            FAMILY,
            0x006a_7af0,
            navmesh::entry_12_of(e, crate::word_as(edges), index)
        );
        set_vertex_triangle(e, vert, edge);
        copy_point(e, vert, pt);
        let bounds = typed_call!(FAMILY, 0x006e_dfc0, alloc_bounds_edge(e, this));
        e.mem.set_u32(at(0x24), bounds);
        let start = last_of(e, this, verts);
        e.mem.set_u32(bounds, start);
        e.mem.set_u32(bounds.wrapping_add(4), vert);
        let mesh = e.mem.u32(edge);
        let handle = nav_mesh_handle(e, mesh);
        e.mem.set_u32(bounds.wrapping_add(8), handle);
        let tri = e.mem.u16(edge.wrapping_add(4));
        e.mem.set_u16(bounds.wrapping_add(0xc), tri);
        let word = i32::from_ne_bytes(e.mem.u32(edge.wrapping_add(8)).to_ne_bytes());
        let next_edge = word.wrapping_add(step).wrapping_rem(3);
        e.mem.set_u32(
            bounds.wrapping_add(0x10),
            u32::from_ne_bytes(next_edge.to_ne_bytes()),
        );
        let edge_idx = i32::from_ne_bytes(e.mem.u32(bounds.wrapping_add(0x10)).to_ne_bytes());
        let tri = e.mem.u16(edge.wrapping_add(4));
        let mesh = e.mem.u32(edge);
        let cell_tri = typed_call!(
            FAMILY,
            0x0055_82f0,
            navmesh::triangle(e, crate::word_as(mesh), tri)
        );
        let open = typed_call!(
            FAMILY,
            0x0068_f200,
            navmesh::has_link(e, cell_tri, edge_idx)
        );
        e.mem.set_u8(bounds.wrapping_add(0x14), u8::from(open));
        let side_count = super::builder_build::array_size(e, base.wrapping_add(side_edges));
        e.mem.set_u32(bounds.wrapping_add(0x18), side_count);
        let path = typed_call!(FAMILY, 0x006e_e070, alloc_path_edge(e, this));
        e.mem.set_u32(at(0x14), path);
        if left {
            e.mem.set_u32(path, vert);
            let other = last_of(e, this, other_verts);
            e.mem.set_u32(path.wrapping_add(4), other);
        } else {
            let other = last_of(e, this, other_verts);
            e.mem.set_u32(path, other);
            e.mem.set_u32(path.wrapping_add(4), vert);
        }
        let mesh = e.mem.u32(edge);
        let handle = nav_mesh_handle(e, mesh);
        e.mem.set_u32(path.wrapping_add(0x3c), handle);
        let tri = e.mem.u16(edge.wrapping_add(4));
        e.mem.set_u16(path.wrapping_add(0x40), tri);
        let word = e.mem.u32(edge.wrapping_add(8));
        e.mem.set_u32(path.wrapping_add(0x44), word);
        let path_count = super::builder_build::array_size(e, base.wrapping_add(PATH_EDGES));
        e.mem.set_u32(path.wrapping_add(0x48), path_count);
        if left {
            e.mem.set_u32(path.wrapping_add(0x4c), bounds);
            let other = last_of(e, this, other_edges);
            e.mem.set_u32(path.wrapping_add(0x50), other);
        } else {
            let other = last_of(e, this, other_edges);
            e.mem.set_u32(path.wrapping_add(0x4c), other);
            e.mem.set_u32(path.wrapping_add(0x50), bounds);
        }
        append_edge_word(e, vert.wrapping_add(0x2c), at(0x14));
        let other = last_of(e, this, other_verts);
        append_edge_word(e, other.wrapping_add(0x2c), at(0x14));
        triangle_normal(e, this, index, at(0x20));
        triangle_normal(e, this, index.wrapping_add(1), at(0xc));
        let dot = point_dot_st0(e, at(0x20), at(0xc));
        e.mem.set_u32(path.wrapping_add(0x38), x87_store32(dot));
        append_edge_word(e, base.wrapping_add(verts), at(0x28));
        append_edge_word(e, base.wrapping_add(side_edges), at(0x24));
        append_edge_word(e, base.wrapping_add(PATH_EDGES), at(0x14));
    });
}

// Typed from 006ee150
/// Appends a new left-side vertex, bounds edge, and path edge for search edge `index` (`thiscall`).
pub fn add_left_vertex(e: &mut Engine, this: Ptr, pt: u32, index: u32) {
    add_side_vertex(e, this, pt, index, true);
}

// Typed from 006ee390
/// Appends a new right-side vertex, bounds edge, and path edge for search edge `index` (`thiscall`).
pub fn add_right_vertex(e: &mut Engine, this: Ptr, pt: u32, index: u32) {
    add_side_vertex(e, this, pt, index, false);
}

/// Initializes one closing `BoundsEdge` terminating at the goal vertex.
fn fill_closing_edge(
    e: &mut Engine,
    this: Ptr,
    bounds: u32,
    verts: u32,
    side_edges: u32,
    vert: u32,
    tri_rec: u32,
) {
    let start = last_of(e, this, verts);
    e.mem.set_u32(bounds, start);
    e.mem.set_u32(bounds.wrapping_add(4), vert);
    e.mem.set_u8(bounds.wrapping_add(0x14), 1);
    let mesh = e.mem.u32(tri_rec);
    let handle = nav_mesh_handle(e, mesh);
    e.mem.set_u32(bounds.wrapping_add(8), handle);
    let tri = e.mem.u16(tri_rec.wrapping_add(4));
    e.mem.set_u16(bounds.wrapping_add(0xc), tri);
    e.mem.set_u32(bounds.wrapping_add(0x10), u32::MAX);
    let count = super::builder_build::array_size(e, this.addr().wrapping_add(side_edges));
    e.mem.set_u32(bounds.wrapping_add(0x18), count);
}

// Typed from 006ee5d0
/// Allocates the goal `UniqueVert` on the last search triangle, closes both bounds chains onto
/// it, and appends the vertex and closing bounds edges to their arrays (`thiscall`).
pub fn add_goal_vertex(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x14, |e, frame| {
        let at = |k: u32| frame.addr().wrapping_add(0x14).wrapping_sub(k);
        let vert = typed_call!(FAMILY, 0x006e_dc40, alloc_unique_vert(e, this));
        e.mem.set_u32(at(0x4), vert);
        let triangles = e.mem.u32(base.wrapping_add(TRIANGLES));
        let last_tri = typed_call!(
            FAMILY,
            0x006b_31a0,
            smoother_pov::triangle_last(e, Ptr::new(triangles))
        )
        .addr();
        set_vertex_triangle(e, vert, last_tri);
        copy_point(e, vert, base.wrapping_add(GOAL_LOCATION));
        let left = typed_call!(FAMILY, 0x006e_dfc0, alloc_bounds_edge(e, this));
        e.mem.set_u32(at(0xc), left);
        fill_closing_edge(e, this, left, LEFT_VERTS, LEFT_EDGES, vert, last_tri);
        let right = typed_call!(FAMILY, 0x006e_dfc0, alloc_bounds_edge(e, this));
        e.mem.set_u32(at(0x8), right);
        fill_closing_edge(e, this, right, RIGHT_VERTS, RIGHT_EDGES, vert, last_tri);
        append_edge_word(e, base.wrapping_add(LEFT_VERTS), at(0x4));
        append_edge_word(e, base.wrapping_add(RIGHT_VERTS), at(0x4));
        append_edge_word(e, base.wrapping_add(LEFT_EDGES), at(0xc));
        append_edge_word(e, base.wrapping_add(RIGHT_EDGES), at(0x8));
    });
}

// Typed from 006ee740
/// Splits corridor vertex `index` on the left or right side into two vertices with the supplied
/// shrunk positions, partitioning its path edges and inserting new bounds and path edges
/// (`thiscall`). Returns the newly created vertex.
pub fn split_corridor_vertex(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    left: u8,
    old_shrunk: Ptr,
    new_shrunk: Ptr,
) -> u32 {
    let base = this.addr();
    let (verts, side_edges) = if left != 0 {
        (LEFT_VERTS, LEFT_EDGES)
    } else {
        (RIGHT_VERTS, RIGHT_EDGES)
    };
    e.with_stack(0x40, |e, frame| {
        let at = |k: u32| frame.addr().wrapping_add(0x40).wrapping_sub(k);
        let old_slot = super::obstacle_debug::array_at(e, base.wrapping_add(verts), index);
        let old = e.mem.u32(old_slot);
        let new = typed_call!(FAMILY, 0x006e_dc40, alloc_unique_vert(e, this));
        e.mem.set_u32(at(0x10), new);
        copy_point(e, new, old);
        typed_call!(
            FAMILY,
            0x0069_a690,
            pov::triangle_ref_copy(
                e,
                crate::word_as(new.wrapping_add(0x24)),
                crate::word_as(old.wrapping_add(0x24))
            )
        );
        let old_list = old.wrapping_add(0x2c);
        let new_list = new.wrapping_add(0x2c);
        let count = super::builder_build::array_size(e, old_list);
        copy_point(e, old.wrapping_add(0xc), old_shrunk.addr());
        let delta = point_sub(e, old.wrapping_add(0xc), at(0x2c), old);
        copy_point(e, old.wrapping_add(0x18), delta);
        copy_point(e, new.wrapping_add(0xc), new_shrunk.addr());
        let delta = point_sub(e, new.wrapping_add(0xc), at(0x38), new);
        copy_point(e, new.wrapping_add(0x18), delta);
        if count == 1 {
            let slot = super::obstacle_debug::array_at(e, old_list, 0);
            append_edge_word(e, new_list, slot);
        } else {
            let half = count >> 1;
            let mut moving = half;
            while moving < count {
                let slot = super::obstacle_debug::array_at(e, old_list, moving);
                let edge = e.mem.u32(slot);
                if left != 0 {
                    e.mem.set_u32(edge, new);
                } else {
                    e.mem.set_u32(edge.wrapping_add(4), new);
                }
                let slot = super::obstacle_debug::array_at(e, old_list, moving);
                append_edge_word(e, new_list, slot);
                moving = moving.wrapping_add(1);
            }
            typed_call!(
                ai::FAMILY,
                0x006f_2290,
                ai::process_tasks::bs_simple_array_tes_object_weap_set_size(
                    e,
                    Ptr::new(old_list),
                    half,
                    1u8
                )
            );
        }
        typed_call!(
            ai::FAMILY,
            0x006f_23d0,
            ai::actor_state::bs_simple_array_update_append(
                e,
                Ptr::new(base.wrapping_add(verts)),
                index.wrapping_add(1),
                at(0x10)
            )
        );
        let bounds = typed_call!(FAMILY, 0x006e_dfc0, alloc_bounds_edge(e, this));
        e.mem.set_u32(bounds, old);
        e.mem.set_u32(bounds.wrapping_add(4), new);
        typed_call!(
            FAMILY,
            0x006e_ec00,
            insert_bounds_edge(e, this, index, bounds, left)
        );
        let side_slot = super::obstacle_debug::array_at(e, base.wrapping_add(side_edges), index);
        let side = e.mem.u32(side_slot);
        typed_call!(
            FAMILY,
            0x006b_c870,
            pov::mesh_edge_copy(
                e,
                crate::word_as(bounds.wrapping_add(8)),
                crate::word_as(side.wrapping_add(8))
            )
        );
        let side_slot = super::obstacle_debug::array_at(e, base.wrapping_add(side_edges), index);
        let side = e.mem.u32(side_slot);
        let open = e.mem.u8(side.wrapping_add(0x14));
        e.mem.set_u8(bounds.wrapping_add(0x14), open);
        let next_slot = super::obstacle_debug::array_at(
            e,
            base.wrapping_add(side_edges),
            index.wrapping_add(1),
        );
        let next = e.mem.u32(next_slot);
        e.mem.set_u32(next, new);
        let path = typed_call!(FAMILY, 0x006e_e070, alloc_path_edge(e, this));
        let first = first_of(e, new_list);
        let far = if left != 0 {
            e.mem.u32(first.wrapping_add(4))
        } else {
            e.mem.u32(first)
        };
        let separated = crosses_2d(
            e,
            old.wrapping_add(0xc),
            far.wrapping_add(0xc),
            new,
            new.wrapping_add(0xc),
        );
        match (left != 0, separated) {
            (true, true) => {
                e.mem.set_u32(path, new);
                let last = last_word(e, old_list);
                let right_v = e.mem.u32(last.wrapping_add(4));
                e.mem.set_u32(path.wrapping_add(4), right_v);
                e.mem.set_u32(path.wrapping_add(0x4c), bounds);
                let last = last_word(e, old_list);
                let prev_right = e.mem.u32(last.wrapping_add(0x50));
                e.mem.set_u32(path.wrapping_add(0x50), prev_right);
            }
            (true, false) => {
                e.mem.set_u32(path, old);
                let first = first_of(e, new_list);
                let right_v = e.mem.u32(first.wrapping_add(4));
                e.mem.set_u32(path.wrapping_add(4), right_v);
                let last = last_word(e, old_list);
                let prev_left = e.mem.u32(last.wrapping_add(0x4c));
                e.mem.set_u32(path.wrapping_add(0x4c), prev_left);
                let first = first_of(e, new_list);
                let prev_right = e.mem.u32(first.wrapping_add(0x50));
                e.mem.set_u32(path.wrapping_add(0x50), prev_right);
            }
            (false, true) => {
                let last = last_word(e, old_list);
                let left_v = e.mem.u32(last);
                e.mem.set_u32(path, left_v);
                e.mem.set_u32(path.wrapping_add(4), new);
                let last = last_word(e, old_list);
                let prev_left = e.mem.u32(last.wrapping_add(0x4c));
                e.mem.set_u32(path.wrapping_add(0x4c), prev_left);
                e.mem.set_u32(path.wrapping_add(0x50), bounds);
            }
            (false, false) => {
                let first = first_of(e, new_list);
                let left_v = e.mem.u32(first);
                e.mem.set_u32(path, left_v);
                e.mem.set_u32(path.wrapping_add(4), old);
                let first = first_of(e, new_list);
                let prev_left = e.mem.u32(first.wrapping_add(0x4c));
                e.mem.set_u32(path.wrapping_add(0x4c), prev_left);
                let last = last_word(e, old_list);
                let prev_right = e.mem.u32(last.wrapping_add(0x50));
                e.mem.set_u32(path.wrapping_add(0x50), prev_right);
            }
        }
        let first = first_of(e, new_list);
        let path_idx = e.mem.u32(first.wrapping_add(0x48));
        let indexed_slot =
            super::obstacle_debug::array_at(e, base.wrapping_add(PATH_EDGES), path_idx);
        let indexed = e.mem.u32(indexed_slot);
        typed_call!(
            FAMILY,
            0x006b_c870,
            pov::mesh_edge_copy(
                e,
                crate::word_as(path.wrapping_add(0x3c)),
                crate::word_as(indexed.wrapping_add(0x3c))
            )
        );
        e.mem.set_u32(path.wrapping_add(0x38), 0x3f80_0000);
        typed_call!(
            FAMILY,
            0x006e_ecc0,
            insert_path_edge(e, this, path_idx, path)
        );
        new
    })
}

// Typed from 006eec00
/// Inserts `bounds` at `index` of `LeftEdges` or `RightEdges` and renumbers `iEdgeIndex` (+0x18)
/// from `index` onward (`thiscall`).
pub fn insert_bounds_edge(e: &mut Engine, this: Ptr, index: u32, bounds: u32, left: u8) {
    let array = this
        .addr()
        .wrapping_add(if left != 0 { LEFT_EDGES } else { RIGHT_EDGES });
    insert_edge_word(e, array, index, bounds);
    let mut at = index;
    while at < super::builder_build::array_size(e, array) {
        let slot = super::obstacle_debug::array_at(e, array, at);
        let edge = e.mem.u32(slot);
        e.mem.set_u32(edge.wrapping_add(0x18), at);
        at = at.wrapping_add(1);
    }
}

// Typed from 006eecc0
/// Inserts `path` at `index` of `PathEdges` and renumbers `iPathEdgeIndex` (+0x48) from `index`
/// onward (`thiscall`).
pub fn insert_path_edge(e: &mut Engine, this: Ptr, index: u32, path: u32) {
    let array = this.addr().wrapping_add(PATH_EDGES);
    insert_edge_word(e, array, index, path);
    let mut at = index;
    while at < super::builder_build::array_size(e, array) {
        let slot = super::obstacle_debug::array_at(e, array, at);
        let edge = e.mem.u32(slot);
        e.mem.set_u32(edge.wrapping_add(0x48), at);
        at = at.wrapping_add(1);
    }
}

// Typed from 006eed30
/// Splits bounds edge `index` on the left or right chain by duplicating its start vertex,
/// inserting a new `BoundsEdge` and `PathEdge`, and returning the duplicate vertex (`thiscall`).
pub fn split_bounds_edge(e: &mut Engine, this: Ptr, index: u32, left: u8) -> u32 {
    let base = this.addr();
    let (array, verts) = if left != 0 {
        (base.wrapping_add(LEFT_EDGES), base.wrapping_add(LEFT_VERTS))
    } else {
        (
            base.wrapping_add(RIGHT_EDGES),
            base.wrapping_add(RIGHT_VERTS),
        )
    };
    let split = record_at(e, array, index);
    let start = e.mem.u32(split);
    let end = e.mem.u32(split.wrapping_add(4));
    let start_list = start.wrapping_add(0x2c);
    let end_list = end.wrapping_add(0x2c);
    let chosen = if array_is_empty(e, start_list) {
        first_of(e, end_list)
    } else {
        last_word(e, start_list)
    };
    e.with_stack(0x2c, |e, frame| {
        let at = |k: u32| frame.addr().wrapping_add(0x2c).wrapping_sub(k);
        let copy = typed_call!(FAMILY, 0x006e_dc40, alloc_unique_vert(e, this));
        e.mem.set_u32(at(0x14), copy);
        copy_point(e, copy, start);
        typed_call!(
            FAMILY,
            0x0069_a690,
            pov::triangle_ref_copy(
                e,
                crate::word_as(copy.wrapping_add(0x24)),
                crate::word_as(start.wrapping_add(0x24))
            )
        );
        typed_call!(
            ai::FAMILY,
            0x006f_23d0,
            ai::actor_state::bs_simple_array_update_append(
                e,
                Ptr::new(verts),
                index.wrapping_add(1),
                at(0x14)
            )
        );
        let bounds = typed_call!(FAMILY, 0x006e_dfc0, alloc_bounds_edge(e, this));
        e.mem.set_u32(bounds, start);
        e.mem.set_u32(bounds.wrapping_add(4), copy);
        let split = record_at(e, array, index);
        typed_call!(
            FAMILY,
            0x006b_c870,
            pov::mesh_edge_copy(
                e,
                crate::word_as(bounds.wrapping_add(8)),
                crate::word_as(split.wrapping_add(8))
            )
        );
        let split = record_at(e, array, index);
        let open = e.mem.u8(split.wrapping_add(0x14));
        e.mem.set_u8(bounds.wrapping_add(0x14), open);
        let split = record_at(e, array, index);
        e.mem.set_u32(split, copy);
        typed_call!(
            FAMILY,
            0x006e_ec00,
            insert_bounds_edge(e, this, index, bounds, left)
        );
        let path = typed_call!(FAMILY, 0x006e_e070, alloc_path_edge(e, this));
        e.mem.set_u32(path.wrapping_add(0x38), 0x3f80_0000);
        typed_call!(
            FAMILY,
            0x006b_c870,
            pov::mesh_edge_copy(
                e,
                crate::word_as(path.wrapping_add(0x3c)),
                crate::word_as(chosen.wrapping_add(0x3c))
            )
        );
        if left != 0 {
            e.mem.set_u32(path, copy);
            let right_v = e.mem.u32(chosen.wrapping_add(4));
            e.mem.set_u32(path.wrapping_add(4), right_v);
            let prev_right = e.mem.u32(chosen.wrapping_add(0x50));
            e.mem.set_u32(path.wrapping_add(0x50), prev_right);
            e.mem.set_u32(path.wrapping_add(0x4c), bounds);
        } else {
            let left_v = e.mem.u32(chosen);
            e.mem.set_u32(path, left_v);
            let prev_left = e.mem.u32(chosen.wrapping_add(0x4c));
            e.mem.set_u32(path.wrapping_add(0x4c), prev_left);
            e.mem.set_u32(path.wrapping_add(4), copy);
            e.mem.set_u32(path.wrapping_add(0x50), bounds);
        }
        if array_is_empty(e, start_list) {
            let first = first_of(e, end_list);
            let path_idx = e.mem.u32(first.wrapping_add(0x48));
            typed_call!(
                FAMILY,
                0x006e_ecc0,
                insert_path_edge(e, this, path_idx, path)
            );
        } else {
            let last = last_word(e, start_list);
            let path_idx = e.mem.u32(last.wrapping_add(0x48)).wrapping_add(1);
            typed_call!(
                FAMILY,
                0x006e_ecc0,
                insert_path_edge(e, this, path_idx, path)
            );
        }
        copy
    })
}

// Typed from 006eef80
/// Shrinks all inner left and right corridor vertices by `fSmoothingRadius`, leaving the first
/// and last vertices of each side fixed at their unshrunk locations (`thiscall`).
pub fn shrink_all_vertices(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for verts in [LEFT_VERTS, RIGHT_VERTS] {
        let src = first_of(e, base.wrapping_add(verts));
        let dst = first_of(e, base.wrapping_add(verts));
        copy_point(e, dst.wrapping_add(0xc), src);
    }
    for (verts, left) in [(LEFT_VERTS, 1u8), (RIGHT_VERTS, 0u8)] {
        let mut index = 1u32;
        loop {
            let count = super::builder_build::array_size(e, base.wrapping_add(verts));
            if index >= count.wrapping_sub(1) {
                break;
            }
            let radius = f32::from_bits(x87_quiet_bits(
                e.mem.u32(base.wrapping_add(SMOOTHING_RADIUS)),
            ));
            index = typed_call!(
                FAMILY,
                0x006e_f0c0,
                shrink_vertex(e, this, index, radius, left)
            );
        }
    }
    for verts in [LEFT_VERTS, RIGHT_VERTS] {
        let src = last_of(e, this, verts);
        let dst = last_of(e, this, verts);
        copy_point(e, dst.wrapping_add(0xc), src);
    }
}

/// Computes `verts[from] - verts[at]` into `out` and copies the result into `to`.
fn vertex_diff(e: &mut Engine, verts: u32, at: u32, from: u32, out: u32, to: u32) {
    let center = record_at(e, verts, at);
    let other = record_at(e, verts, from);
    let diff = point_sub(e, other, out, center);
    copy_point(e, to, diff);
}

// Typed from 006ef0c0
/// Shrinks corridor vertex `index` inward by `radius`, splitting sharp corners via `006ee740`
/// and clamping open-edge vertices via `006f0050` with crossover resolution (`thiscall`).
/// Returns the next vertex index to visit.
pub fn shrink_vertex(e: &mut Engine, this: Ptr, index: u32, radius: f32, left: u8) -> u32 {
    let base = this.addr();
    let (verts, side_edges) = if left != 0 {
        (base.wrapping_add(LEFT_VERTS), base.wrapping_add(LEFT_EDGES))
    } else {
        (
            base.wrapping_add(RIGHT_VERTS),
            base.wrapping_add(RIGHT_EDGES),
        )
    };
    let radius_bits = x87_quiet_bits(radius.to_bits());
    e.with_stack(0x260, |e, frame| {
        let at = |k: u32| frame.addr().wrapping_add(0x260).wrapping_sub(k);
        let (before, after) = (at(0x18), at(0x24));
        let (after_normal, before_normal) = (at(0x34), at(0x4c));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, before));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, after));
        let prev = index.wrapping_sub(1);
        vertex_diff(e, verts, index, prev, at(0x98), before);
        vertex_diff(e, verts, index, index.wrapping_add(1), at(0xa4), after);
        if same_point(e, before, ZERO_POINT) && index > 1 {
            vertex_diff(e, verts, index, index.wrapping_sub(2), at(0xb0), before);
        }
        if same_point(e, after, ZERO_POINT) {
            let count = super::builder_build::array_size(e, verts);
            if index < count.wrapping_sub(2) {
                vertex_diff(e, verts, index, index.wrapping_add(2), at(0xbc), after);
            }
        }
        e.mem.set_u32(before.wrapping_add(8), 0);
        e.mem.set_u32(after.wrapping_add(8), 0);
        typed_call!(
            dispatch::FAMILY,
            0x004a_0c10,
            dispatch::math::normalize(e, crate::word_as(before))
        );
        typed_call!(
            dispatch::FAMILY,
            0x004a_0c10,
            dispatch::math::normalize(e, crate::word_as(after))
        );
        typed_call!(
            forms::FAMILY,
            0x004b_3800,
            forms::impact_records::compute_cross_product(
                e,
                crate::word_as(after),
                Ptr::new(after_normal),
                crate::word_as(SIDE_AXIS)
            )
        );
        typed_call!(
            forms::FAMILY,
            0x004b_3800,
            forms::impact_records::compute_cross_product(
                e,
                crate::word_as(before),
                Ptr::new(before_normal),
                crate::word_as(SIDE_AXIS)
            )
        );
        let across = x87_store32(point_dot_st0(e, before, after_normal));
        e.mem.set_u32(at(0xc), across);
        let along = x87_store32(point_dot_st0(e, before, after));
        e.mem.set_u32(at(0x8), along);
        let angle = f64::from(typed_call!(
            scene::FAMILY,
            0x004b_5570,
            scene::unplaced_a_004::atan2f_outer(
                e,
                f32::from_bits(x87_quiet_bits(across)),
                f32::from_bits(x87_quiet_bits(along))
            )
        ));
        let offset_angle = x87_sub(e.global::<f64>(ANGLE_OFFSET), angle);
        let half = x87_store32(x87_mul(offset_angle, e.global::<f64>(ANGLE_FACTOR)));
        e.mem.set_u32(at(0x4), half);
        let half_arg = f32::from_bits(x87_quiet_bits(half));
        let shaped = typed_call!(
            forms::FAMILY,
            0x0057_dd70,
            forms::fallout_shared::sqrt_estimate(e, half_arg);
            registers half_arg
        )
        .st0;
        let offset = x87_store32(x87_mul(shaped, x87_m32(radius_bits)));
        e.mem.set_u32(at(0x40), offset);
        let vert = record_at(e, verts, index);
        let edge_dir = at(0x58);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, edge_dir));
        let list = vert.wrapping_add(0x2c);
        let first_slot = super::obstacle_debug::array_at(e, list, 0);
        let first = e.mem.u32(first_slot);
        if left != 0 {
            let from = e.mem.u32(first);
            let edge_slot = super::obstacle_debug::array_at(e, list, 0);
            let edge = e.mem.u32(edge_slot);
            let to = e.mem.u32(edge.wrapping_add(4));
            let dir = point_sub(e, to, at(0xc8), from);
            copy_point(e, edge_dir, dir);
        } else {
            let from = e.mem.u32(first.wrapping_add(4));
            let edge_slot = super::obstacle_debug::array_at(e, list, 0);
            let edge = e.mem.u32(edge_slot);
            let to = e.mem.u32(edge);
            let dir = point_sub(e, to, at(0xd4), from);
            copy_point(e, edge_dir, dir);
        }
        if x87_load32(along) >= e.global::<f64>(STRAIGHT_LIMIT) {
            let first_side = point_dot_st0(e, before_normal, edge_dir);
            let second_side = point_dot_st0(e, after_normal, edge_dir);
            if x87_mul(second_side, first_side) > e.global::<f64>(DOUBLE_ZERO) {
                let (old_pt, new_pt) = (at(0x64), at(0x70));
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, old_pt));
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, new_pt));
                let far = |e: &Engine| {
                    x87_quiet_bits(x87_store32(x87_mul(
                        x87_load32(radius_bits),
                        e.global::<f64>(RADIUS_FACTOR),
                    )))
                };
                if left != 0 {
                    let distance = far(e);
                    let a1 = scale_on_left(e, at(0xf8), distance, before);
                    let a2 = scale_on_left(e, at(0xe0), radius_bits, before_normal);
                    let moved = point_sub(e, vert, at(0xec), a2);
                    let pt = point_sub(e, moved, at(0x104), a1);
                    copy_point(e, old_pt, pt);
                    let distance = far(e);
                    let b1 = scale_on_left(e, at(0x128), distance, after);
                    let b2 = scale_on_left(e, at(0x110), radius_bits, after_normal);
                    let moved = sum_points(e, vert, at(0x11c), b2);
                    let pt = point_sub(e, moved, at(0x134), b1);
                    copy_point(e, new_pt, pt);
                } else {
                    let distance = far(e);
                    let a1 = scale_on_left(e, at(0x158), distance, before);
                    let a2 = scale_on_left(e, at(0x140), radius_bits, before_normal);
                    let moved = sum_points(e, vert, at(0x14c), a2);
                    let pt = point_sub(e, moved, at(0x164), a1);
                    copy_point(e, old_pt, pt);
                    let distance = far(e);
                    let b1 = scale_on_left(e, at(0x188), distance, after);
                    let b2 = scale_on_left(e, at(0x170), radius_bits, after_normal);
                    let moved = point_sub(e, vert, at(0x17c), b2);
                    let pt = point_sub(e, moved, at(0x194), b1);
                    copy_point(e, new_pt, pt);
                }
                typed_call!(
                    FAMILY,
                    0x006e_e740,
                    split_corridor_vertex(e, this, index, left, Ptr::new(old_pt), Ptr::new(new_pt))
                );
                return index.wrapping_add(2);
            }
        }
        let push = vert.wrapping_add(0x18);
        if left != 0 {
            let normal_part = scale_on_right(e, after_normal, at(0x1ac), radius_bits);
            let along_part = scale_on_right(e, after, at(0x1a0), x87_quiet_bits(offset));
            let delta = sum_points(e, along_part, at(0x1b8), normal_part);
            copy_point(e, push, delta);
        } else {
            let normal_part = scale_on_right(e, after_normal, at(0x1dc), radius_bits);
            let neg_after = typed_call!(
                FAMILY,
                0x004a_0bd0,
                point::negated(e, crate::word_as(after), crate::word_as(at(0x1c4)))
            )
            .addr();
            let along_part = scale_on_right(e, neg_after, at(0x1d0), x87_quiet_bits(offset));
            let delta = point_sub(e, along_part, at(0x1e8), normal_part);
            copy_point(e, push, delta);
        }
        let shrunk = vert.wrapping_add(0xc);
        let prev_edge = record_at(e, side_edges, prev);
        let mut open = e.mem.u8(prev_edge.wrapping_add(0x14)) != 0;
        if open {
            let cur_edge = record_at(e, side_edges, index);
            open = e.mem.u8(cur_edge.wrapping_add(0x14)) != 0;
        }
        let placed = if open {
            let next_v = record_at(e, verts, index.wrapping_add(1));
            let prev_v = record_at(e, verts, prev);
            let handle = e.with_stack(8, |e, slot| {
                typed_call!(
                    FAMILY,
                    0x0069_a690,
                    pov::triangle_ref_copy(
                        e,
                        crate::word_as(slot),
                        crate::word_as(vert.wrapping_add(0x24))
                    )
                );
                (
                    e.mem.u32(slot.addr()),
                    e.mem.u32(slot.addr().wrapping_add(4)),
                )
            });
            typed_call!(
                FAMILY,
                0x006f_0050,
                place_open_shrunk_vertex(
                    e,
                    this,
                    Ptr::new(vert),
                    Ptr::new(shrunk),
                    handle.0,
                    handle.1,
                    Ptr::new(push),
                    Ptr::new(prev_v.wrapping_add(0xc)),
                    Ptr::new(next_v)
                )
            )
        } else {
            let loc = sum_points(e, vert, at(0x1f8), push);
            copy_point(e, shrunk, loc);
            1
        };
        if placed != 0 {
            let cur = record_at(e, verts, index);
            let cur_shrunk = record_at(e, verts, index).wrapping_add(0xc);
            let prior = record_at(e, verts, prev);
            let prior_shrunk = record_at(e, verts, prev).wrapping_add(0xc);
            if crosses_2d(e, prior_shrunk, prior, cur_shrunk, cur) {
                let prior_shrunk = record_at(e, verts, prev).wrapping_add(0xc);
                let cur_shrunk = record_at(e, verts, index).wrapping_add(0xc);
                let gap = at(0x8c);
                point_sub(e, cur_shrunk, gap, prior_shrunk);
                let cur_shrunk = record_at(e, verts, index).wrapping_add(0xc);
                let prior_shrunk = record_at(e, verts, prev).wrapping_add(0xc);
                let sum = sum_points(e, prior_shrunk, at(0x204), cur_shrunk);
                let half = x87_quiet_bits(e.mem.u32(MIDPOINT_FACTOR));
                let middle = at(0x80);
                scale_on_right(e, sum, middle, half);
                let spread = x87_quiet_bits(e.mem.u32(SPREAD_FACTOR));
                let part = scale_on_right(e, gap, at(0x210), spread);
                let moved = sum_points(e, middle, at(0x21c), part);
                let prior_shrunk = record_at(e, verts, prev).wrapping_add(0xc);
                copy_point(e, prior_shrunk, moved);
                let spread = x87_quiet_bits(e.mem.u32(SPREAD_FACTOR));
                let part = scale_on_right(e, gap, at(0x228), spread);
                let moved = point_sub(e, middle, at(0x234), part);
                let cur_shrunk = record_at(e, verts, index).wrapping_add(0xc);
                copy_point(e, cur_shrunk, moved);
            }
        }
        index.wrapping_add(1)
    })
}

/// Logs path edge `index` into `pBadNodes` if `pBadNodes` is non-null and its navmesh resolves.
fn report_bad_edge(e: &mut Engine, this: Ptr, index: u32, record: u32, holder: u32) {
    let base = this.addr();
    if e.mem.u32(base) == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x006e_fd50,
        bad_edge_record_construct(e, Ptr::new(record))
    );
    typed_call!(
        extra_data::FAMILY,
        0x0042_fb00,
        extra_data::arrays::navmesh_ptr_null(e, holder)
    );
    let edge = path_edge(e, this, index);
    let mesh_info = e.mem.u32(edge.wrapping_add(0x3c));
    if typed_call!(
        FAMILY,
        0x0069_ad00,
        navmesh::resolve(e, crate::word_as(mesh_info), Ptr::new(holder))
    ) {
        let resolved = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        e.mem.set_u32(record, resolved);
        let edge = path_edge(e, this, index);
        let tri = e.mem.u16(edge.wrapping_add(0x40));
        e.mem.set_u16(record.wrapping_add(4), tri);
        let edge = path_edge(e, this, index);
        let word = e.mem.u32(edge.wrapping_add(0x44));
        e.mem.set_u32(record.wrapping_add(8), word);
        let bad_nodes = e.mem.u32(base);
        typed_call!(
            FAMILY,
            0x006c_f4c0,
            path_arrays::append_12(e, crate::word_as(bad_nodes), Ptr::new(record))
        );
    }
    typed_call!(
        extra_data::FAMILY,
        0x0042_fa40,
        extra_data::arrays::navmesh_ptr_drop(e, holder)
    );
}

#[inline]
fn path_bounds(e: &mut Engine, this: Ptr, index: u32) -> (u32, u32) {
    let edges = this.addr().wrapping_add(PATH_EDGES);
    let left_slot = super::obstacle_debug::array_at(e, edges, index);
    let left = e.mem.u32(e.mem.u32(left_slot).wrapping_add(0x4c));
    let right_slot = super::obstacle_debug::array_at(e, edges, index);
    let right = e.mem.u32(e.mem.u32(right_slot).wrapping_add(0x50));
    (left, right)
}

// Typed from 006ef920
/// Validates the shrunk corridor against self-crossings (`thiscall`): checks consecutive edges
/// via `006efd80`, then verifies left and right shrunk bounds never cross; reports the first
/// failing edge to `pBadNodes` and returns 0, or 1 if valid.
pub fn validate_shrunk_corridor(e: &mut Engine, this: Ptr) -> u8 {
    let edges = this.addr().wrapping_add(PATH_EDGES);
    e.with_stack(0xac, |e, frame| {
        let at = |k: u32| frame.addr().wrapping_add(0xac).wrapping_sub(k);
        let (mut prev_left, mut prev_right) = path_bounds(e, this, 0);
        let mut index = 1u32;
        while index < super::builder_build::array_size(e, edges) {
            let (left, right) = path_bounds(e, this, index);
            if left == prev_left
                && typed_call!(
                    FAMILY,
                    0x006e_fd80,
                    check_bounds_edge_clearance(e, this, right, left, 0u8)
                ) == 0
            {
                report_bad_edge(e, this, index, at(0x48), at(0x24));
                return 0;
            }
            if right == prev_right
                && typed_call!(
                    FAMILY,
                    0x006e_fd80,
                    check_bounds_edge_clearance(e, this, left, right, 1u8)
                ) == 0
            {
                report_bad_edge(e, this, index, at(0x70), at(0x4c));
                return 0;
            }
            prev_left = left;
            prev_right = right;
            index = index.wrapping_add(1);
        }
        let mut index = 0u32;
        while index < super::builder_build::array_size(e, edges) {
            let (left, right) = path_bounds(e, this, index);
            let left_start = e.mem.u32(left).wrapping_add(0xc);
            let left_end = e.mem.u32(left.wrapping_add(4)).wrapping_add(0xc);
            let right_start = e.mem.u32(right).wrapping_add(0xc);
            let right_end = e.mem.u32(right.wrapping_add(4)).wrapping_add(0xc);
            if crosses_2d(e, left_start, left_end, right_start, right_end) {
                report_bad_edge(e, this, index, at(0xa4), at(0x80));
                return 0;
            }
            index = index.wrapping_add(1);
        }
        1
    })
}

// Typed from 006efd50
/// Constructs a 0x24-byte bad-edge record by default-constructing its two `NiPoint3` members at
/// `+0x0c` via `00401050` (`thiscall`).
pub fn bad_edge_record_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        dispatch::FAMILY,
        0x0040_1050,
        dispatch::math::construct_array(
            e,
            this.addr().wrapping_add(0xc),
            0xcu32,
            2i32,
            POINT_DEFAULT_ADDR
        )
    );
    this
}

// Typed from 006efd80
/// Checks whether shrunk bounds edge `edge` clears `other` (`thiscall`). If `other`'s end vertex
/// push crosses `edge`, probes line-of-sight and splits `edge` via `006eed30` when clear;
/// otherwise returns 1 iff `other` and `edge` do not cross.
pub fn check_bounds_edge_clearance(
    e: &mut Engine,
    this: Ptr,
    edge: u32,
    other: u32,
    left: u8,
) -> u8 {
    e.with_stack(0xf4, |e, frame| {
        let at = |k: u32| frame.addr().wrapping_add(0xf4).wrapping_sub(k);
        let (start, end) = (at(0x24), at(0x18));
        copy_point(e, start, e.mem.u32(edge).wrapping_add(0xc));
        copy_point(e, end, e.mem.u32(edge.wrapping_add(4)).wrapping_add(0xc));
        let vert = e.mem.u32(other.wrapping_add(4));
        let shrunk = vert.wrapping_add(0xc);
        if !crosses_2d(e, start, end, vert, shrunk) {
            let other_start = e.mem.u32(other).wrapping_add(0xc);
            let other_end = e.mem.u32(other.wrapping_add(4)).wrapping_add(0xc);
            let crosses = crosses_2d(e, start, end, other_start, other_end);
            return u8::from(!crosses);
        }
        let push = at(0x5c);
        point_sub(e, shrunk, push, vert);
        let (here, ahead, behind) = (at(0x50), at(0x84), at(0xac));
        let handle = e.mem.u32(vert.wrapping_add(0x24));
        typed_call!(
            FAMILY,
            0x006d_cf20,
            location::new_in(
                e,
                crate::word_as(here),
                crate::word_as(shrunk),
                crate::word_as(handle)
            )
        );
        let probe = sum_points(e, shrunk, at(0xbc), push);
        let visible = typed_call!(
            FAMILY,
            0x006d_7490,
            pathfind_misc::check_line_of_sight(
                e,
                Ptr::new(here),
                Ptr::new(probe),
                Ptr::new(0),
                Ptr::new(0)
            )
        );
        let mut ok = 0u8;
        if visible {
            let handle = e.mem.u32(vert.wrapping_add(0x24));
            let pt = sum_points(e, shrunk, at(0xc8), push);
            typed_call!(
                FAMILY,
                0x006d_cf20,
                location::new_in(
                    e,
                    crate::word_as(ahead),
                    crate::word_as(pt),
                    crate::word_as(handle)
                )
            );
            let handle = e.mem.u32(vert.wrapping_add(0x24));
            let pt = sum_points(e, shrunk, at(0xd4), push);
            typed_call!(
                FAMILY,
                0x006d_cf20,
                location::new_in(
                    e,
                    crate::word_as(behind),
                    crate::word_as(pt),
                    crate::word_as(handle)
                )
            );
            let sees_start = typed_call!(
                FAMILY,
                0x006d_7490,
                pathfind_misc::check_line_of_sight(
                    e,
                    Ptr::new(ahead),
                    Ptr::new(start),
                    Ptr::new(0),
                    Ptr::new(0)
                )
            );
            let sees_both = sees_start
                && typed_call!(
                    FAMILY,
                    0x006d_7490,
                    pathfind_misc::check_line_of_sight(
                        e,
                        Ptr::new(behind),
                        Ptr::new(end),
                        Ptr::new(0),
                        Ptr::new(0)
                    )
                );
            if sees_both {
                let edge_idx = e.mem.u32(edge.wrapping_add(0x18));
                let inserted = typed_call!(
                    FAMILY,
                    0x006e_ed30,
                    split_bounds_edge(e, this, edge_idx, left)
                );
                copy_point(e, inserted, shrunk);
                let factor = x87_quiet_bits(e.mem.u32(INSERT_PUSH_FACTOR));
                let scaled = scale_on_right(e, push, at(0xe0), factor);
                let moved = sum_points(e, shrunk, at(0xec), scaled);
                copy_point(e, inserted.wrapping_add(0xc), moved);
                ok = 1;
            }
            location_destruct(e, behind);
            location_destruct(e, ahead);
        }
        location_destruct(e, here);
        ok
    })
}

// Typed from 006f0050
/// Places a vertex's shrunk position across an open bounds corner by probing line-of-sight on the
/// navmesh (`thiscall`). Returns 0 when the unshrunk vertex stays in place, or 1 when shifted.
#[allow(clippy::too_many_arguments)]
pub fn place_open_shrunk_vertex(
    e: &mut Engine,
    _this: Ptr,
    vertex: Ptr,
    shrunk: Ptr,
    handle_mesh: u32,
    _handle_tri: u32,
    push: Ptr,
    previous: Ptr,
    next: Ptr,
) -> u8 {
    let (vertex, push) = (vertex.addr(), push.addr());
    e.with_stack(0xf4, |e, frame| {
        let at = |k: u32| frame.addr().wrapping_add(0xf4).wrapping_sub(k);
        let (near, far, hit) = (at(0x84), at(0x34), at(0x5c));
        let ws = typed_call!(
            FAMILY,
            0x0069_0800,
            navmesh::parent_world_space(e, crate::word_as(handle_mesh))
        );
        let cell = typed_call!(
            FAMILY,
            0x006b_7770,
            navmesh_info_map::cell_of(e, Ptr::new(handle_mesh))
        );
        let spread = x87_quiet_bits(e.mem.u32(SPREAD_FACTOR));
        let scaled = scale_on_right(e, push, at(0x94), spread);
        let moved = sum_points(e, vertex, at(0xa0), scaled);
        let probe = sum_points(e, moved, at(0xac), PROBE_OFFSET);
        typed_call!(
            FAMILY,
            0x006d_cee0,
            location::new_at(e, crate::word_as(near), probe, cell, ws)
        );
        let ws = typed_call!(
            FAMILY,
            0x0069_0800,
            navmesh::parent_world_space(e, crate::word_as(handle_mesh))
        );
        let cell = typed_call!(
            FAMILY,
            0x006b_7770,
            navmesh_info_map::cell_of(e, Ptr::new(handle_mesh))
        );
        let moved = point_sub(e, vertex, at(0xb8), push);
        let probe = sum_points(e, moved, at(0xc4), PROBE_OFFSET);
        typed_call!(
            FAMILY,
            0x006d_cee0,
            location::new_at(e, crate::word_as(far), probe, cell, ws)
        );
        typed_call!(FAMILY, 0x006d_cbb0, location::new(e, crate::word_as(hit)));
        let clear = typed_call!(
            FAMILY,
            0x006d_7350,
            pathfind_solvers_c::check_line_of_sight(
                e,
                Ptr::new(near),
                Ptr::new(far),
                Ptr::new(hit),
                Ptr::new(0)
            )
        );
        let answer = if clear {
            copy_point(e, shrunk.addr(), vertex);
            let mut sees_both = typed_call!(
                FAMILY,
                0x006d_7490,
                pathfind_misc::check_line_of_sight(
                    e,
                    Ptr::new(far),
                    previous,
                    Ptr::new(0),
                    Ptr::new(0)
                )
            );
            if sees_both {
                sees_both = typed_call!(
                    FAMILY,
                    0x006d_7490,
                    pathfind_misc::check_line_of_sight(
                        e,
                        Ptr::new(far),
                        next,
                        Ptr::new(0),
                        Ptr::new(0)
                    )
                );
            }
            if sees_both {
                0
            } else {
                let loc = sum_points(e, vertex, at(0xd0), push);
                copy_point(e, shrunk.addr(), loc);
                1
            }
        } else {
            let pt = typed_call!(
                scripts::FAMILY,
                0x005c_3420,
                scripts::quest_commands::copy_position_words(e, Ptr::new(hit), Ptr::new(at(0xe0)))
            )
            .addr();
            let loc = sum_points(e, pt, at(0xec), push);
            copy_point(e, shrunk.addr(), loc);
            1
        };
        for loc in [hit, far, near] {
            location_destruct(e, loc);
        }
        answer
    })
}

// Typed from 006f02e0
/// Copies each `PathEdge`'s left and right vertex `ShrunkLocation`s into its cached
/// `LeftShrunkLocation` (+0x20) and `RightShrunkLocation` (+0x2c) fields (`thiscall`).
pub fn sync_path_edge_shrunk_points(e: &mut Engine, this: Ptr) {
    let edges = this.addr().wrapping_add(PATH_EDGES);
    let mut index = 0u32;
    while index < super::builder_build::array_size(e, edges) {
        for (vert_off, dst_off) in [(0u32, 0x20u32), (4, 0x2c)] {
            let edge = path_edge(e, this, index);
            let src = e.mem.u32(edge.wrapping_add(vert_off)).wrapping_add(0xc);
            let edge = path_edge(e, this, index);
            copy_point(e, edge.wrapping_add(dst_off), src);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 006f03a0
/// Sets each `PathEdge`'s `Center` (+0x08) to the midpoint `(left + right) * 0.5` of its shrunk
/// endpoints (`thiscall`).
pub fn compute_path_edge_centers(e: &mut Engine, this: Ptr) {
    let edges = this.addr().wrapping_add(PATH_EDGES);
    e.with_stack(0x20, |e, frame| {
        let at = |k: u32| frame.addr().wrapping_add(0x20).wrapping_sub(k);
        let mut index = 0u32;
        while index < super::builder_build::array_size(e, edges) {
            let half = x87_quiet_bits(e.mem.u32(MIDPOINT_FACTOR));
            let right = edge_field(e, this, index, 0x2c);
            let left = edge_field(e, this, index, 0x20);
            let sum = sum_points(e, left, at(0x10), right);
            let center = scale_on_right(e, sum, at(0x1c), half);
            let edge = path_edge(e, this, index);
            copy_point(e, edge.wrapping_add(8), center);
            index = index.wrapping_add(1);
        }
    });
}

/// Averages the centers of path edges at `index + offset` for `offsets`, substituting start/goal
/// at the boundary indices and falling back to `fallback` when no samples exist.
fn average_centers(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    index: i32,
    offsets: std::ops::RangeInclusive<i32>,
    fallback: u32,
) {
    let base = this.addr();
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, out, 0u32, 0u32, 0u32)
    );
    let mut found = 0u32;
    for offset in offsets {
        let pos = index.wrapping_add(offset);
        if pos == -1 {
            found = found.wrapping_add(1);
            typed_call!(
                FAMILY,
                0x0063_c8a0,
                point::add_to(
                    e,
                    crate::word_as(out),
                    crate::word_as(base.wrapping_add(START_LOCATION))
                )
            );
        } else if pos
            == i32::from_ne_bytes(
                super::builder_build::array_size(e, base.wrapping_add(PATH_EDGES)).to_ne_bytes(),
            )
        {
            found = found.wrapping_add(1);
            typed_call!(
                FAMILY,
                0x0063_c8a0,
                point::add_to(
                    e,
                    crate::word_as(out),
                    crate::word_as(base.wrapping_add(GOAL_LOCATION))
                )
            );
        } else if pos >= 0
            && pos
                < i32::from_ne_bytes(
                    super::builder_build::array_size(e, base.wrapping_add(PATH_EDGES))
                        .to_ne_bytes(),
                )
        {
            found = found.wrapping_add(1);
            let center = edge_field(e, this, u32::from_ne_bytes(pos.to_ne_bytes()), 8);
            typed_call!(
                FAMILY,
                0x0063_c8a0,
                point::add_to(e, crate::word_as(out), crate::word_as(center))
            );
        }
    }
    if found != 0 {
        let divisor = f32::from_bits(x87_store32(f64::from(found)));
        typed_call!(
            animation::FAMILY,
            0x0049_41c0,
            animation::anim_object::vector_scale_inverse(e, Ptr::new(out), divisor)
        );
    } else {
        copy_point(e, out, fallback);
    }
}

/// Blends `left * left_factor + right * right_factor` into `BestPointOnEdge` (+0x14).
fn blend_best(
    e: &mut Engine,
    this: Ptr,
    frame_at: &dyn Fn(u32) -> u32,
    index: u32,
    right_factor: u32,
    left_factor: u32,
    outs: [u32; 3],
) {
    let rf = x87_quiet_bits(e.mem.u32(right_factor));
    let right = edge_field(e, this, index, 0x2c);
    let right_part = scale_on_right(e, right, frame_at(outs[0]), rf);
    let lf = x87_quiet_bits(e.mem.u32(left_factor));
    let left = edge_field(e, this, index, 0x20);
    let left_part = scale_on_right(e, left, frame_at(outs[1]), lf);
    let best = sum_points(e, left_part, frame_at(outs[2]), right_part);
    let target = edge_field(e, this, index, 0x14);
    copy_point(e, target, best);
}

// Typed from 006f0450
/// Places each `PathEdge`'s `BestPointOnEdge` (+0x14) using local 4-edge center averages,
/// `NavMeshMath::SegmentLine`, endpoint-nudging/parallel blending, and the request's side bias
/// weight (`thiscall`).
pub fn compute_best_edge_points(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x148, |e, frame| {
        let at = |k: u32| frame.addr().wrapping_add(0x148).wrapping_sub(k);
        let (before, after) = (at(0x14), at(0x34));
        let mut index = 0i32;
        while index
            < i32::from_ne_bytes(
                super::builder_build::array_size(e, base.wrapping_add(PATH_EDGES)).to_ne_bytes(),
            )
        {
            let i = u32::from_ne_bytes(index.to_ne_bytes());
            average_centers(
                e,
                this,
                before,
                index,
                -4..=-1,
                base.wrapping_add(START_LOCATION),
            );
            average_centers(
                e,
                this,
                after,
                index,
                1..=4,
                base.wrapping_add(GOAL_LOCATION),
            );
            let right = edge_field(e, this, i, 0x2c);
            let left = edge_field(e, this, i, 0x20);
            let best = typed_call!(
                FAMILY,
                0x006b_a550,
                navmeshmath::segment_line(
                    e,
                    crate::word_as(at(0x88)),
                    crate::word_as(left),
                    crate::word_as(right),
                    crate::word_as(before),
                    crate::word_as(after)
                )
            )
            .addr();
            let target = edge_field(e, this, i, 0x14);
            copy_point(e, target, best);
            let left = edge_field(e, this, i, 0x20);
            let best_at = edge_field(e, this, i, 0x14);
            let mut on_end = same_point(e, best_at, left);
            if !on_end {
                let right = edge_field(e, this, i, 0x2c);
                let best_at = edge_field(e, this, i, 0x14);
                on_end = same_point(e, best_at, right);
            }
            if on_end {
                let way = at(0x50);
                point_sub(e, after, way, before);
                typed_call!(
                    dispatch::FAMILY,
                    0x004a_0c10,
                    dispatch::math::normalize(e, crate::word_as(way))
                );
                let right = edge_field(e, this, i, 0x2c);
                let left = edge_field(e, this, i, 0x20);
                let across = at(0x5c);
                point_sub(e, left, across, right);
                typed_call!(
                    dispatch::FAMILY,
                    0x004a_0c10,
                    dispatch::math::normalize(e, crate::word_as(across))
                );
                let parallel = index > 0 && {
                    let dot = f32::from_bits(x87_store32(point_dot_st0(e, way, across)));
                    let abs_dot = typed_call!(
                        FAMILY,
                        0x0040_8840,
                        point::abs(e, dot);
                        registers dot
                    )
                    .st0;
                    abs_dot > e.global::<f64>(STRAIGHT_LIMIT)
                };
                if parallel {
                    let prev_best = edge_field(e, this, i.wrapping_sub(1), 0x14);
                    let left = edge_field(e, this, i, 0x20);
                    let to_left = point_sub(e, left, at(0x94), prev_best);
                    let left_dist = x87_store32(
                        typed_call!(
                            FAMILY,
                            0x0059_5c80,
                            point::length_xy_squared(e, crate::word_as(to_left));
                            registers to_left
                        )
                        .st0,
                    );
                    e.mem.set_u32(at(0x60), left_dist);
                    let prev_best = edge_field(e, this, i.wrapping_sub(1), 0x14);
                    let right = edge_field(e, this, i, 0x2c);
                    let to_right = point_sub(e, right, at(0xa0), prev_best);
                    let right_dist = x87_store32(
                        typed_call!(
                            FAMILY,
                            0x0059_5c80,
                            point::length_xy_squared(e, crate::word_as(to_right));
                            registers to_right
                        )
                        .st0,
                    );
                    e.mem.set_u32(at(0x64), right_dist);
                    if x87_load32(right_dist) > x87_load32(left_dist) {
                        blend_best(
                            e,
                            this,
                            &at,
                            i,
                            SPREAD_FACTOR,
                            NEAR_FACTOR,
                            [0xb8, 0xac, 0xc4],
                        );
                    } else {
                        blend_best(
                            e,
                            this,
                            &at,
                            i,
                            NEAR_FACTOR,
                            SPREAD_FACTOR,
                            [0xdc, 0xd0, 0xe8],
                        );
                    }
                } else {
                    let left = edge_field(e, this, i, 0x20);
                    let best_at = edge_field(e, this, i, 0x14);
                    if same_point(e, best_at, left) {
                        let left = edge_field(e, this, i, 0x20);
                        let right = edge_field(e, this, i, 0x2c);
                        let step = at(0x70);
                        point_sub(e, right, step, left);
                        let spread = x87_quiet_bits(e.mem.u32(SPREAD_FACTOR));
                        let part = scale_on_right(e, step, at(0xf4), spread);
                        let best_at = edge_field(e, this, i, 0x14);
                        typed_call!(
                            FAMILY,
                            0x0063_c8a0,
                            point::add_to(e, crate::word_as(best_at), crate::word_as(part))
                        );
                    } else {
                        let right = edge_field(e, this, i, 0x2c);
                        let best_at = edge_field(e, this, i, 0x14);
                        if same_point(e, best_at, right) {
                            let right = edge_field(e, this, i, 0x2c);
                            let left = edge_field(e, this, i, 0x20);
                            let step = at(0x7c);
                            point_sub(e, left, step, right);
                            let spread = x87_quiet_bits(e.mem.u32(SPREAD_FACTOR));
                            let part = scale_on_right(e, step, at(0x100), spread);
                            let best_at = edge_field(e, this, i, 0x14);
                            typed_call!(
                                FAMILY,
                                0x0063_c8a0,
                                point::add_to(e, crate::word_as(best_at), crate::word_as(part))
                            );
                        }
                    }
                }
            }
            let req = e.mem.u32(base.wrapping_add(4));
            let weight = x87_store32(
                typed_call!(
                    forms::FAMILY,
                    0x0051_b8e0,
                    forms::fallout_shared::float_88(e, req);
                    registers req
                )
                .st0,
            );
            e.mem.set_u32(at(0x28), weight);
            let toward = if x87_load32(weight) > e.global::<f64>(DOUBLE_ZERO) {
                let best_at = edge_field(e, this, i, 0x14);
                let right = edge_field(e, this, i, 0x2c);
                point_sub(e, right, at(0x110), best_at)
            } else {
                let best_at = edge_field(e, this, i, 0x14);
                let left = edge_field(e, this, i, 0x20);
                point_sub(e, left, at(0x11c), best_at)
            };
            let dir = at(0x24);
            copy_point(e, dir, toward);
            let weight_arg = f32::from_bits(x87_quiet_bits(weight));
            let shaped = x87_store32(
                typed_call!(
                    FAMILY,
                    0x0040_8840,
                    point::abs(e, weight_arg);
                    registers weight_arg
                )
                .st0,
            );
            e.mem.set_u32(at(0x28), shaped);
            let amount = x87_store32(x87_mul(x87_load32(shaped), e.global::<f64>(ANGLE_FACTOR)));
            let part = scale_on_left(e, at(0x128), x87_quiet_bits(amount), dir);
            let best_at = edge_field(e, this, i, 0x14);
            typed_call!(
                FAMILY,
                0x0063_c8a0,
                point::add_to(e, crate::word_as(best_at), crate::word_as(part))
            );
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 006f0d20
/// Marks water-entry (`1`) and water-exit (`2`) transitions on `PathEdge::eEnterLeaveWater`
/// (+0x54) and linearly interpolates `BestPointOnEdge.z` across each contiguous water span by
/// horizontal distance (`thiscall`).
pub fn mark_and_interpolate_water(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let edges = base.wrapping_add(PATH_EDGES);
    e.with_stack(0xa8, |e, frame| {
        let at = |k: u32| frame.addr().wrapping_add(0xa8).wrapping_sub(k);
        let flags = at(0x20);
        let count = super::builder_build::array_size(e, edges);
        typed_call!(
            FAMILY,
            0x006f_2ca0,
            smoother::bool_scrap_array_new_2ca0(e, Ptr::new(flags), count)
        );
        let mut index = 0u32;
        while index < super::builder_build::array_size(e, edges) {
            let holder = at(0x2c);
            typed_call!(
                extra_data::FAMILY,
                0x0042_fb00,
                extra_data::arrays::navmesh_ptr_null(e, holder)
            );
            let mesh_info_addr = edge_field(e, this, index, 0x3c);
            let mesh_info = e.mem.u32(mesh_info_addr);
            if typed_call!(
                FAMILY,
                0x0069_ad00,
                navmesh::resolve(e, crate::word_as(mesh_info), Ptr::new(holder))
            ) {
                let edge = path_edge(e, this, index);
                let tri = e.mem.u16(edge.wrapping_add(0x40));
                let resolved = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                let cell_tri = typed_call!(
                    FAMILY,
                    0x0055_82f0,
                    navmesh::triangle(e, crate::word_as(resolved), tri)
                );
                let water = typed_call!(FAMILY, 0x006a_5ec0, navmesh::flag_200(e, cell_tri));
                let flag_slot = typed_call!(
                    FAMILY,
                    0x006a_62f0,
                    navmeshrender::byte_array_at(e, Ptr::new(flags), index)
                );
                e.mem.set_u8(flag_slot, u8::from(water));
            }
            let edge = path_edge(e, this, index);
            e.mem.set_u32(edge.wrapping_add(0x54), 0);
            typed_call!(
                extra_data::FAMILY,
                0x0042_fa40,
                extra_data::arrays::navmesh_ptr_drop(e, holder)
            );
            index = index.wrapping_add(1);
        }
        let find_water_flag = |e: &mut Engine, value_at: u32, value: u8, from: u32| -> u32 {
            e.mem.set_u8(value_at, value);
            typed_call!(
                FAMILY,
                0x006c_f700,
                path_arrays::byte_array_find(
                    e,
                    crate::word_as(flags),
                    value_at,
                    from,
                    FLAG_COMPARE_ADDR
                )
            )
        };
        let mut start = find_water_flag(e, at(0x61), 1, 0);
        while start != u32::MAX {
            let mut end = find_water_flag(e, at(0x62), 0, start.wrapping_add(1));
            if end == u32::MAX {
                end = super::builder_build::array_size(e, flags).wrapping_sub(1);
            } else {
                end = end.wrapping_sub(1);
            }
            let prev = if start == 0 {
                0
            } else {
                path_edge(e, this, start.wrapping_sub(1))
            };
            let last = super::builder_build::array_size(e, flags).wrapping_sub(1);
            let next = if end == last {
                0
            } else {
                path_edge(e, this, end.wrapping_add(1))
            };
            if prev != 0 {
                e.mem.set_u32(prev.wrapping_add(0x54), 1);
            }
            if next != 0 {
                e.mem.set_u32(next.wrapping_add(0x54), 2);
            }
            let (from, to) = (at(0x54), at(0x48));
            let from_src = if prev != 0 {
                prev.wrapping_add(0x14)
            } else {
                base.wrapping_add(START_LOCATION)
            };
            copy_point(e, from, from_src);
            let to_src = if next != 0 {
                next.wrapping_add(0x14)
            } else {
                base.wrapping_add(GOAL_LOCATION)
            };
            copy_point(e, to, to_src);
            let rise = x87_store32(x87_sub(
                x87_load32(e.mem.u32(to.wrapping_add(8))),
                x87_m32(e.mem.u32(from.wrapping_add(8))),
            ));
            e.mem.set_u32(at(0x58), rise);
            let span = point_sub(e, to, at(0x78), from);
            let total = x87_store32(
                typed_call!(
                    FAMILY,
                    0x0058_9850,
                    point::length_2d(e, crate::word_as(span));
                    registers span
                )
                .st0,
            );
            e.mem.set_u32(at(0x30), total);
            let mut step = start;
            while step <= end {
                let best = edge_field(e, this, step, 0x14);
                let offset = point_sub(e, best, at(0x84), from);
                let dist = x87_store32(
                    typed_call!(
                        FAMILY,
                        0x0058_9850,
                        point::length_2d(e, crate::word_as(offset));
                        registers offset
                    )
                    .st0,
                );
                e.mem.set_u32(at(0x60), dist);
                let scaled = x87_mul(x87_load32(rise), x87_m32(dist));
                let height = x87_add(
                    x87_div(scaled, x87_m32(total)),
                    x87_m32(e.mem.u32(from.wrapping_add(8))),
                );
                let edge = path_edge(e, this, step);
                e.mem.set_u32(edge.wrapping_add(0x1c), x87_store32(height));
                step = step.wrapping_add(1);
            }
            let last = super::builder_build::array_size(e, flags).wrapping_sub(1);
            start = if end != last {
                find_water_flag(e, at(0x85), 1, end.wrapping_add(1))
            } else {
                u32::MAX
            };
        }
        typed_call!(
            FAMILY,
            0x006c_f610,
            path_arrays::scrap_bool_array_drop(e, crate::word_as(flags))
        );
    });
}

/// Appends a temporary `PathingLocation(pt, handle)` to `StraightenedPath` and destroys it.
fn add_straightened(e: &mut Engine, this: Ptr, loc: u32, pt: u32, handle: u32) {
    typed_call!(
        FAMILY,
        0x006d_cf20,
        location::new_in(
            e,
            crate::word_as(loc),
            crate::word_as(pt),
            crate::word_as(handle)
        )
    );
    typed_call!(
        FAMILY,
        0x006c_f1b0,
        pathbuilder::location_array_add(
            e,
            crate::word_as(this.addr().wrapping_add(STRAIGHTENED_PATH)),
            Ptr::new(loc)
        )
    );
    location_destruct(e, loc);
}

#[inline]
fn first_triangle_handle(e: &mut Engine, this: Ptr) -> u32 {
    let triangles = e.mem.u32(this.addr().wrapping_add(TRIANGLES));
    let tri = typed_call!(
        FAMILY,
        0x006b_3180,
        smoother_pov::triangle_first(e, Ptr::new(triangles))
    )
    .addr();
    nav_mesh_handle(e, e.mem.u32(tri))
}

#[inline]
fn last_triangle_handle(e: &mut Engine, this: Ptr) -> u32 {
    let triangles = e.mem.u32(this.addr().wrapping_add(TRIANGLES));
    let tri = typed_call!(
        FAMILY,
        0x006b_31a0,
        smoother_pov::triangle_last(e, Ptr::new(triangles))
    )
    .addr();
    nav_mesh_handle(e, e.mem.u32(tri))
}

// Typed from 006f10d0
/// Populates `StraightenedPath` by keeping waypoints where accumulated normal bend exceeds
/// `01018a90`, water transitions occur, or a straight line misses an intermediate `PathEdge`
/// (`thiscall`).
pub fn straighten_corridor_path(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let edges = base.wrapping_add(PATH_EDGES);
    e.with_stack(0xc8, |e, frame| {
        let at = |k: u32| frame.addr().wrapping_add(0xc8).wrapping_sub(k);
        let handle = first_triangle_handle(e, this);
        add_straightened(e, this, at(0x40), base.wrapping_add(START_LOCATION), handle);
        let mut last = -1i32;
        let mut index = 1i32;
        let mut bends = 0u32;
        while index
            < i32::from_ne_bytes(
                super::builder_build::array_size(e, edges)
                    .wrapping_add(1)
                    .to_ne_bytes(),
            )
        {
            let j = u32::from_ne_bytes(index.to_ne_bytes());
            if j != super::builder_build::array_size(e, edges) {
                let delta_at = edge_field(e, this, j.wrapping_sub(1), 0x38);
                let delta = x87_load32(e.mem.u32(delta_at));
                bends = x87_store32(x87_add(x87_sub(1.0, delta), x87_m32(bends)));
            }
            let mut keep = x87_load32(bends) > e.global::<f64>(BEND_LIMIT);
            if !keep {
                let next = if j == super::builder_build::array_size(e, edges) {
                    0
                } else {
                    path_edge(e, this, j)
                };
                if next != 0 && e.mem.u32(next.wrapping_add(0x54)) != 0 {
                    keep = true;
                } else {
                    let (from, to) = (at(0x60), at(0x54));
                    let from_src = if last == -1 {
                        base.wrapping_add(START_LOCATION)
                    } else {
                        edge_field(e, this, u32::from_ne_bytes(last.to_ne_bytes()), 0x14)
                    };
                    copy_point(e, from, from_src);
                    let to_src = if j == super::builder_build::array_size(e, edges) {
                        base.wrapping_add(GOAL_LOCATION)
                    } else {
                        edge_field(e, this, j, 0x14)
                    };
                    copy_point(e, to, to_src);
                    let first = u32::from_ne_bytes(last.to_ne_bytes()).wrapping_add(1);
                    keep = typed_call!(
                        FAMILY,
                        0x006e_d7d0,
                        segment_crosses_edge_range(e, this, first, j.wrapping_sub(1), from, to)
                    ) == 0;
                }
            }
            if keep {
                let handle_addr = edge_field(e, this, j.wrapping_sub(1), 0x3c);
                let handle = e.mem.u32(handle_addr);
                let pt = edge_field(e, this, j.wrapping_sub(1), 0x14);
                add_straightened(e, this, at(0x88), pt, handle);
                bends = 0;
                last = index.wrapping_sub(1);
            }
            index = index.wrapping_add(1);
        }
        let handle = last_triangle_handle(e, this);
        add_straightened(e, this, at(0xb0), base.wrapping_add(GOAL_LOCATION), handle);
    });
}

#[inline]
fn straightened_point(e: &mut Engine, this: Ptr, index: u32, out: u32) -> u32 {
    let loc = typed_call!(
        FAMILY,
        0x0069_1750,
        navmesh::element_28(
            e,
            crate::word_as(this.addr().wrapping_add(STRAIGHTENED_PATH)),
            index
        )
    );
    typed_call!(
        scripts::FAMILY,
        0x005c_3420,
        scripts::quest_commands::copy_position_words(e, loc, Ptr::new(out))
    )
    .addr()
}

#[inline]
fn avoidance_record(e: &mut Engine, avoid: u32, index: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0055_8dd0,
        navmesh::triangle_at(e, crate::word_as(avoid), index)
    )
    .addr()
}

fn circle_tangents_for_point(
    e: &mut Engine,
    this: Ptr,
    avoid: u32,
    node_idx: u32,
    point_idx: u32,
    out: u32,
    first: u32,
) -> bool {
    typed_call!(
        dispatch::FAMILY,
        0x0040_1050,
        dispatch::math::construct_array(e, first, 0xcu32, 2i32, POINT_DEFAULT_ADDR)
    );
    let pt = straightened_point(e, this, point_idx, out);
    let node = avoidance_record(e, avoid, node_idx);
    let radius = f32::from_bits(x87_quiet_bits(e.mem.u32(node.wrapping_add(0xc))));
    let node = avoidance_record(e, avoid, node_idx);
    typed_call!(
        FAMILY,
        0x006b_a8c0,
        navmeshmath::circle_tangents(
            e,
            crate::word_as(node),
            radius,
            crate::word_as(pt),
            crate::word_as(first),
            crate::word_as(first.wrapping_add(0xc))
        )
    )
}

// Typed from 006f1440
/// Routes `StraightenedPath` around the request's circular avoidance obstacles by replacing
/// intersecting spans with valid tangent detours (`thiscall`).
pub fn apply_obstacle_avoidance(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let req = e.mem.u32(base.wrapping_add(4));
    let obstacles = typed_call!(
        FAMILY,
        0x0069_e390,
        search::first_word_at_94(e, Ptr::new(req))
    );
    if obstacles == 0 {
        return;
    }
    let path = base.wrapping_add(STRAIGHTENED_PATH);
    e.with_stack(0x1c0, |e, frame| {
        let at = |k: u32| frame.addr().wrapping_add(0x1c0).wrapping_sub(k);
        let avoid = at(0x24);
        typed_call!(
            FAMILY,
            0x006f_2d80,
            smoother::avoid_scrap_array_new_2d80(e, Ptr::new(avoid))
        );
        let mut index = 0u32;
        while index < super::builder_build::array_size(e, obstacles) {
            let src = typed_call!(
                FAMILY,
                0x006a_1400,
                pov_search::element_24_forward(e, Ptr::new(obstacles), index)
            );
            let obs = at(0x50);
            for w in 0..9u32 {
                let val = e.mem.u32(src.wrapping_add(4 * w));
                e.mem.set_u32(obs.wrapping_add(4 * w), val);
            }
            let node = at(0x60);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x0062_40d0,
                crate::havok::collision_listener::construct_record(e, crate::word_as(node))
            );
            let center = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, obs));
            copy_point(e, node, center);
            let radius = x87_store32(
                typed_call!(
                    ai::FAMILY,
                    0x004a_7bd0,
                    ai::records::virtual_actor_path_handler_get_distance_traveled(
                        e,
                        Ptr::new(obs)
                    );
                    registers obs
                )
                .st0,
            );
            e.mem.set_u32(at(0x54), radius);
            typed_call!(
                FAMILY,
                0x006f_2d20,
                smoother::avoid_push_2d20(e, Ptr::new(avoid), Ptr::new(node))
            );
            index = index.wrapping_add(1);
        }
        let mut node_idx = 0u32;
        while node_idx < super::builder_build::array_size(e, avoid) {
            let mut seg = 0u32;
            loop {
                let count = super::builder_build::array_size(e, path);
                if seg >= count.wrapping_sub(1) {
                    break;
                }
                let node = avoidance_record(e, avoid, node_idx);
                let radius = f32::from_bits(x87_quiet_bits(e.mem.u32(node.wrapping_add(0xc))));
                let node = avoidance_record(e, avoid, node_idx);
                let to = straightened_point(e, this, seg.wrapping_add(1), at(0xcc));
                let from = straightened_point(e, this, seg, at(0xd8));
                if !typed_call!(
                    FAMILY,
                    0x006b_a9e0,
                    navmeshmath::segment_circle_intersection(
                        e,
                        crate::word_as(from),
                        crate::word_as(to),
                        crate::word_as(node),
                        radius
                    )
                ) {
                    seg = seg.wrapping_add(1);
                    continue;
                }
                let (near_first, near_second) = (at(0x80), at(0x74));
                if !circle_tangents_for_point(e, this, avoid, node_idx, seg, at(0xe4), near_first) {
                    let pt = straightened_point(e, this, seg, at(0xf0));
                    copy_point(e, near_second, pt);
                    copy_point(e, near_first, near_second);
                }
                let pt = straightened_point(e, this, seg, at(0xfc));
                let first_near = typed_call!(
                    FAMILY,
                    0x006f_1e90,
                    segment_fits_corridor(e, this, pt, near_first)
                );
                let pt = straightened_point(e, this, seg, at(0x108));
                let second_near = typed_call!(
                    FAMILY,
                    0x006f_1e90,
                    segment_fits_corridor(e, this, pt, near_second)
                );
                let mut far = seg.wrapping_add(1);
                while far < super::builder_build::array_size(e, path) {
                    let pt = straightened_point(e, this, far, at(0x114));
                    let node = avoidance_record(e, avoid, node_idx);
                    if typed_call!(
                        FAMILY,
                        0x006f_1bc0,
                        point_inside_avoid_circle(e, Ptr::new(node), pt)
                    ) == 0
                    {
                        break;
                    }
                    far = far.wrapping_add(1);
                }
                if far >= super::builder_build::array_size(e, path) {
                    seg = seg.wrapping_add(1);
                    continue;
                }
                let (far_first, far_second) = (at(0xa0), at(0x94));
                if !circle_tangents_for_point(e, this, avoid, node_idx, far, at(0x120), far_first) {
                    seg = seg.wrapping_add(1);
                    continue;
                }
                let pt = straightened_point(e, this, far, at(0x12c));
                let first_far = typed_call!(
                    FAMILY,
                    0x006f_1e90,
                    segment_fits_corridor(e, this, pt, far_first)
                );
                let pt = straightened_point(e, this, far, at(0x138));
                let second_far = typed_call!(
                    FAMILY,
                    0x006f_1e90,
                    segment_fits_corridor(e, this, pt, far_second)
                );
                let first_side = first_near != 0 && second_far != 0;
                let second_side = second_near != 0 && first_far != 0;
                let chosen = if first_side && !second_side {
                    Some((0u32, 1u32))
                } else if second_side && !first_side {
                    Some((1, 0))
                } else if first_side && second_side {
                    let gap = point_sub(e, near_first, at(0x144), far_second);
                    let first_len = x87_store32(
                        typed_call!(
                            FAMILY,
                            0x004a_7290,
                            point::length_squared(e, crate::word_as(gap));
                            registers gap
                        )
                        .st0,
                    );
                    let gap = point_sub(e, near_second, at(0x150), far_first);
                    let second_len = x87_store32(
                        typed_call!(
                            FAMILY,
                            0x004a_7290,
                            point::length_squared(e, crate::word_as(gap));
                            registers gap
                        )
                        .st0,
                    );
                    if x87_load32(second_len) > x87_load32(first_len) {
                        Some((0, 1))
                    } else {
                        Some((1, 0))
                    }
                } else {
                    None
                };
                let Some((near_pick, far_pick)) = chosen else {
                    seg = far;
                    continue;
                };
                if far > seg.wrapping_add(1) {
                    let removed = far.wrapping_sub(seg).wrapping_sub(1);
                    typed_call!(
                        FAMILY,
                        0x006f_29e0,
                        super::unplaced_a_012::location_array_remove(
                            e,
                            Ptr::new(path),
                            seg.wrapping_add(1),
                            removed,
                            0
                        )
                    );
                }
                for (pt, slot, insert_at) in [
                    (
                        near_first.wrapping_add(near_pick.wrapping_mul(0xc)),
                        at(0x178),
                        seg.wrapping_add(1),
                    ),
                    (
                        far_first.wrapping_add(far_pick.wrapping_mul(0xc)),
                        at(0x1a0),
                        seg.wrapping_add(2),
                    ),
                ] {
                    let loc = typed_call!(
                        FAMILY,
                        0x0069_1750,
                        navmesh::element_28(e, crate::word_as(path), seg)
                    );
                    let made = e
                        .call(LOCATION_FROM_POINT_AND_LOCATION, &args![slot, pt, loc])
                        .u32();
                    typed_call!(
                        FAMILY,
                        0x006f_28a0,
                        super::unplaced_a_012::location_array_insert(
                            e,
                            Ptr::new(path),
                            insert_at,
                            Ptr::new(made)
                        )
                    );
                    location_destruct(e, slot);
                }
                break;
            }
            node_idx = node_idx.wrapping_add(1);
        }
        typed_call!(
            FAMILY,
            0x006f_2e40,
            smoother::avoid_scrap_array_dtor_2e40(e, Ptr::new(avoid))
        );
    });
}

// Typed from 006f1bc0
/// Returns 1 if `pt` lies strictly inside the avoid node's circle (`radius^2 > |pt - center|^2`),
/// else 0 (`thiscall`).
pub fn point_inside_avoid_circle(e: &mut Engine, this: Ptr, pt: u32) -> u8 {
    e.with_stack(0xc, |e, out| {
        let offset = point_sub(e, pt, out.addr(), this.addr());
        let len_sq = typed_call!(
            FAMILY,
            0x004a_7290,
            point::length_squared(e, crate::word_as(offset));
            registers offset
        )
        .st0;
        let radius = e.mem.u32(this.addr().wrapping_add(0xc));
        let radius_sq = x87_mul(x87_load32(radius), x87_m32(radius));
        u8::from(radius_sq > len_sq)
    })
}

/// Appends a start or goal endpoint location to `pSolution` and destroys the temporary.
fn add_end_location(e: &mut Engine, this: Ptr, slot: u32, pt: u32, first: bool) {
    let handle = if first {
        first_triangle_handle(e, this)
    } else {
        last_triangle_handle(e, this)
    };
    typed_call!(
        FAMILY,
        0x006d_cf20,
        location::new_in(
            e,
            crate::word_as(slot),
            crate::word_as(pt),
            crate::word_as(handle)
        )
    );
    typed_call!(
        FAMILY,
        0x006e_d7a0,
        append_location_to_solution(e, this, slot)
    );
    location_destruct(e, slot);
}

// Typed from 006f1c10
/// Copies the optional start point, inner `StraightenedPath` locations, and optional goal point
/// into `pSolution` (`thiscall`).
pub fn append_straightened_to_solution(e: &mut Engine, this: Ptr, with_start: u8, with_goal: u8) {
    let base = this.addr();
    let path = base.wrapping_add(STRAIGHTENED_PATH);
    e.with_stack(0x64, |e, frame| {
        let at = |k: u32| frame.addr().wrapping_add(0x64).wrapping_sub(k);
        if with_start != 0 {
            add_end_location(e, this, at(0x34), base.wrapping_add(START_LOCATION), true);
        }
        let mut index = 1u32;
        loop {
            let count = super::builder_build::array_size(e, path);
            if index >= count.wrapping_sub(1) {
                break;
            }
            let loc = typed_call!(
                FAMILY,
                0x0069_1750,
                navmesh::element_28(e, crate::word_as(path), index)
            )
            .addr();
            typed_call!(
                FAMILY,
                0x006e_d7a0,
                append_location_to_solution(e, this, loc)
            );
            index = index.wrapping_add(1);
        }
        if with_goal != 0 {
            add_end_location(e, this, at(0x60), base.wrapping_add(GOAL_LOCATION), false);
        }
    });
}

fn solution_point(e: &mut Engine, this: Ptr, index: u32, out: u32) -> u32 {
    let sol = e.mem.u32(this.addr().wrapping_add(SOLUTION));
    let node = typed_call!(
        FAMILY,
        0x006e_7970,
        solution::current_node(e, crate::word_as(sol), index)
    );
    let loc = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(node))
    );
    typed_call!(
        scripts::FAMILY,
        0x005c_3420,
        scripts::quest_commands::copy_position_words(e, Ptr::new(loc), Ptr::new(out))
    )
    .addr()
}

// Typed from 006f1d30
/// Computes and assigns smoothed tangent directions for every interior node in `pSolution`
/// (`thiscall`).
pub fn compute_solution_tangents(e: &mut Engine, this: Ptr) {
    e.with_stack(0x80, |e, frame| {
        let at = |k: u32| frame.addr().wrapping_add(0x80).wrapping_sub(k);
        let (ahead, behind) = (at(0x10), at(0x24));
        let mut index = 1u32;
        loop {
            let sol = e.mem.u32(this.addr().wrapping_add(SOLUTION));
            let count = typed_call!(
                ai::FAMILY,
                0x008b_6800,
                ai::actor_steps::count_at_20(e, Ptr::new(sol))
            );
            if index >= count.wrapping_sub(1) {
                break;
            }
            let here = solution_point(e, this, index, at(0x40));
            let next = solution_point(e, this, index.wrapping_add(1), at(0x34));
            point_sub(e, next, ahead, here);
            let ahead_len = x87_store32(
                typed_call!(
                    cell_refs::FAMILY,
                    0x0045_7910,
                    cell_refs::tes::ni_point3_unitize_get_length(e, crate::word_as(ahead));
                    registers ahead
                )
                .st0,
            );
            e.mem.set_u32(at(0x14), ahead_len);
            let prev = solution_point(e, this, index.wrapping_sub(1), at(0x58));
            let here = solution_point(e, this, index, at(0x4c));
            point_sub(e, here, behind, prev);
            let behind_len = x87_store32(
                typed_call!(
                    cell_refs::FAMILY,
                    0x0045_7910,
                    cell_refs::tes::ni_point3_unitize_get_length(e, crate::word_as(behind));
                    registers behind
                )
                .st0,
            );
            e.mem.set_u32(at(0x28), behind_len);
            let a_arg = f32::from_bits(x87_quiet_bits(ahead_len));
            let b_arg = f32::from_bits(x87_quiet_bits(behind_len));
            let factor = x87_store32(
                typed_call!(
                    draw_f::FAMILY,
                    0x0040_ebd0,
                    draw_f::helpers::float_min(e, a_arg, b_arg);
                    registers a_arg, b_arg
                )
                .st0,
            );
            e.mem.set_u32(at(0x18), factor);
            let half = x87_quiet_bits(e.mem.u32(MIDPOINT_FACTOR));
            let sum = sum_points(e, ahead, at(0x64), behind);
            let scaled = scale_on_right(e, sum, at(0x70), x87_quiet_bits(factor));
            let dir = scale_on_right(e, scaled, at(0x7c), half);
            let sol = e.mem.u32(this.addr().wrapping_add(SOLUTION));
            let node = typed_call!(
                FAMILY,
                0x006e_7970,
                solution::current_node(e, crate::word_as(sol), index)
            );
            typed_call!(
                FAMILY,
                0x006b_0570,
                smoother_pov::set_node_point(e, Ptr::new(node.addr()), Ptr::new(dir))
            );
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 006f1e90
/// Returns 1 if `to` lies within the shrunk corridor (`006f1fc0`) and segment `(from, to)`
/// crosses no corridor bounds edge (`006f1ed0`), else 0 (`thiscall`).
pub fn segment_fits_corridor(e: &mut Engine, this: Ptr, from: u32, to: u32) -> u8 {
    if typed_call!(FAMILY, 0x006f_1fc0, point_in_corridor(e, this, to)) != 0
        && typed_call!(
            FAMILY,
            0x006f_1ed0,
            segment_clears_bounds(e, this, from, to)
        ) != 0
    {
        1
    } else {
        0
    }
}

// Typed from 006f1ed0
/// Returns 1 if segment `(from, to)` crosses none of the shrunk left or right `BoundsEdge`s,
/// else 0 (`thiscall`).
pub fn segment_clears_bounds(e: &mut Engine, this: Ptr, from: u32, to: u32) -> u8 {
    for side in [LEFT_EDGES, RIGHT_EDGES] {
        let array = this.addr().wrapping_add(side);
        let mut index = 0u32;
        while index < super::builder_build::array_size(e, array) {
            let end_slot = super::obstacle_debug::array_at(e, array, index);
            let end = e
                .mem
                .u32(e.mem.u32(end_slot).wrapping_add(4))
                .wrapping_add(0xc);
            let start_slot = super::obstacle_debug::array_at(e, array, index);
            let start = e.mem.u32(e.mem.u32(start_slot)).wrapping_add(0xc);
            if crosses_2d(e, from, to, start, end) {
                return 0;
            }
            index = index.wrapping_add(1);
        }
    }
    1
}

#[inline]
fn in_triangle(e: &mut Engine, corners: [u32; 3], pt: u32, out: u32) -> bool {
    let last = f32::from_bits(x87_quiet_bits(e.mem.u32(TRIANGLE_TOLERANCE)));
    let first = f32::from_bits(x87_quiet_bits(e.mem.u32(TRIANGLE_TOLERANCE)));
    typed_call!(
        FAMILY,
        0x006b_9cf0,
        pov::height_in(
            e,
            crate::word_as(corners[0]),
            crate::word_as(corners[1]),
            crate::word_as(corners[2]),
            crate::word_as(pt),
            Ptr::new(out),
            first,
            last
        )
    )
}

#[inline]
fn edge_shrunk(e: &mut Engine, this: Ptr, index: u32, side: u32) -> u32 {
    let edge = path_edge(e, this, index);
    e.mem.u32(edge.wrapping_add(side)).wrapping_add(0xc)
}

// Typed from 006f1fc0
/// Returns 1 if `pt` lies inside any triangle of the shrunk corridor (or if `PathEdges` is
/// empty), else 0 (`thiscall`).
pub fn point_in_corridor(e: &mut Engine, this: Ptr, pt: u32) -> u8 {
    let base = this.addr();
    let edges = base.wrapping_add(PATH_EDGES);
    if array_is_empty(e, edges) {
        return 1;
    }
    e.with_stack(4, |e, out| {
        let out = out.addr();
        let left = edge_shrunk(e, this, 0, 0);
        let right = edge_shrunk(e, this, 0, 4);
        if in_triangle(e, [base.wrapping_add(START_LOCATION), right, left], pt, out) {
            return 1;
        }
        let mut index = 0u32;
        loop {
            let count = super::builder_build::array_size(e, edges);
            if index >= count.wrapping_sub(1) {
                break;
            }
            let cur = path_edge(e, this, index);
            let next = path_edge(e, this, index.wrapping_add(1));
            if e.mem.u32(cur) == e.mem.u32(next) {
                let next_right = edge_shrunk(e, this, index.wrapping_add(1), 4);
                let cur_right = edge_shrunk(e, this, index, 4);
                let cur_left = edge_shrunk(e, this, index, 0);
                if in_triangle(e, [cur_left, cur_right, next_right], pt, out) {
                    return 1;
                }
            } else {
                let cur = path_edge(e, this, index);
                let next = path_edge(e, this, index.wrapping_add(1));
                if e.mem.u32(cur.wrapping_add(4)) == e.mem.u32(next.wrapping_add(4)) {
                    let next_left = edge_shrunk(e, this, index.wrapping_add(1), 0);
                    let cur_right = edge_shrunk(e, this, index, 4);
                    let cur_left = edge_shrunk(e, this, index, 0);
                    if in_triangle(e, [cur_left, cur_right, next_left], pt, out) {
                        return 1;
                    }
                }
            }
            index = index.wrapping_add(1);
        }
        let last = last_word(e, edges);
        let last_right = e.mem.u32(last.wrapping_add(4)).wrapping_add(0xc);
        let last = last_word(e, edges);
        let last_left = e.mem.u32(last).wrapping_add(0xc);
        u8::from(in_triangle(
            e,
            [base.wrapping_add(GOAL_LOCATION), last_left, last_right],
            pt,
            out,
        ))
    })
}

// Typed from 006f2270
/// Returns the address of the last element (`count - 1`) of a `BSSimpleArray` via `00877a30`
/// (`thiscall`).
pub fn array_last_element(e: &mut Engine, this: Ptr) -> u32 {
    let last_index = e.mem.u32(this.addr().wrapping_add(8)).wrapping_sub(1);
    typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, this, last_index)
    )
}

/// Native entries for the `PathSmoother` functions of batch `unplaced-a-011`.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006e_d510, unique_vert_destruct(Ptr)),
        entry!(
            0x006e_d530,
            smooth_path(Ptr, u32, u32, u32, Ptr, Ptr, u32, u32, u8) -> u8
        ),
        entry!(0x006e_d730, add_point_to_solution(Ptr, u32, u32)),
        entry!(0x006e_d7a0, append_location_to_solution(Ptr, u32)),
        entry!(0x006e_d7d0, segment_crosses_edge_range(Ptr, u32, u32, u32, u32) -> u8),
        entry!(0x006e_d850, build_corridor_lists(Ptr)),
        entry!(0x006e_dbc0, add_start_vertex(Ptr)),
        entry!(0x006e_dc40, alloc_unique_vert(Ptr) -> u32),
        entry!(0x006e_dce0, unique_vert_construct(Ptr, u32) -> Ptr),
        entry!(0x006e_dd30, add_first_edge(Ptr, u32, u32)),
        entry!(0x006e_dfc0, alloc_bounds_edge(Ptr) -> u32),
        entry!(0x006e_e050, bounds_edge_construct(Ptr) -> Ptr),
        entry!(0x006e_e070, alloc_path_edge(Ptr) -> u32),
        entry!(0x006e_e100, path_edge_construct(Ptr) -> Ptr),
        entry!(0x006e_e150, add_left_vertex(Ptr, u32, u32)),
        entry!(0x006e_e390, add_right_vertex(Ptr, u32, u32)),
        entry!(0x006e_e5d0, add_goal_vertex(Ptr)),
        entry!(0x006e_e740, split_corridor_vertex(Ptr, u32, u8, Ptr, Ptr) -> u32),
        entry!(0x006e_ec00, insert_bounds_edge(Ptr, u32, u32, u8)),
        entry!(0x006e_ecc0, insert_path_edge(Ptr, u32, u32)),
        entry!(0x006e_ed30, split_bounds_edge(Ptr, u32, u8) -> u32),
        entry!(0x006e_ef80, shrink_all_vertices(Ptr)),
        entry!(0x006e_f0c0, shrink_vertex(Ptr, u32, f32, u8) -> u32),
        entry!(0x006e_f920, validate_shrunk_corridor(Ptr) -> u8),
        entry!(0x006e_fd50, bad_edge_record_construct(Ptr) -> Ptr),
        entry!(0x006e_fd80, check_bounds_edge_clearance(Ptr, u32, u32, u8) -> u8),
        entry!(
            0x006f_0050,
            place_open_shrunk_vertex(Ptr, Ptr, Ptr, u32, u32, Ptr, Ptr, Ptr) -> u8
        ),
        entry!(0x006f_02e0, sync_path_edge_shrunk_points(Ptr)),
        entry!(0x006f_03a0, compute_path_edge_centers(Ptr)),
        entry!(0x006f_0450, compute_best_edge_points(Ptr)),
        entry!(0x006f_0d20, mark_and_interpolate_water(Ptr)),
        entry!(0x006f_10d0, straighten_corridor_path(Ptr)),
        entry!(0x006f_1440, apply_obstacle_avoidance(Ptr)),
        entry!(0x006f_1bc0, point_inside_avoid_circle(Ptr, u32) -> u8),
        entry!(0x006f_1c10, append_straightened_to_solution(Ptr, u8, u8)),
        entry!(0x006f_1d30, compute_solution_tangents(Ptr)),
        entry!(0x006f_1e90, segment_fits_corridor(Ptr, u32, u32) -> u8),
        entry!(0x006f_1ed0, segment_clears_bounds(Ptr, u32, u32) -> u8),
        entry!(0x006f_1fc0, point_in_corridor(Ptr, u32) -> u8),
        entry!(0x006f_2270, array_last_element(Ptr) -> u32),
    ]
}
