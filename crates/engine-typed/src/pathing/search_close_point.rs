//! The close-point search's steps: a node's heuristic (`006a8d20`), its neighbours (`006a8dc0`) and
//! the goal test (`006a90a0`).

use engine_core::prelude::*;
use engine_core::{entry, layout, typed_call, AbiFn};

layout! {
    /// `NavMeshSearchClosePoint` (Xbox PDB), 0x209C bytes on PC; only the
    /// members this unit touches (PC offsets).
    pub struct NavMeshSearchClosePoint: 0x209C {
        /// `pCurrentRequest` (Xbox PDB): `const PathingRequestClosePoint *`.
        0x2058 pCurrentRequest: Ptr,
        /// `fMinDistance` (Xbox PDB).
        0x2070 fMinDistance: f32,
        /// `fDistanceUpperBound` (Xbox PDB).
        0x2098 fDistanceUpperBound: f32,
    }
}

layout! {
    /// `AStarNode<NavMeshSearchNode, NavMeshSearchLink>` (Xbox PDB), 0x3C
    /// bytes; only the members this unit touches.
    pub struct AStarNodeNavMeshSearch: 0x3C {
        /// `fHeuristic` (Xbox PDB).
        0x04 fHeuristic: f32,
        /// `NodeData.pNavMesh` (Xbox PDB).
        0x08 pNavMesh: Ptr,
        /// `NodeData.sTriangle` (Xbox PDB).
        0x0C sTriangle: u16,
        /// `NodeData.CenterX` (Xbox PDB).
        0x10 CenterX: f32,
        /// `NodeData.CenterY` (Xbox PDB).
        0x14 CenterY: f32,
        /// `NodeData.CenterZ` (Xbox PDB).
        0x18 CenterZ: f32,
        /// `ParentLink.pNavMesh` (Xbox PDB).
        0x1C ParentLink_pNavMesh: Ptr,
        /// `ParentLink.sTriangle` (Xbox PDB).
        0x20 ParentLink_sTriangle: u16,
        /// `ParentLink.iEdgeIndex` (Xbox PDB).
        0x24 ParentLink_iEdgeIndex: u32,
    }
}

/// Triangle flag that marks a closed door.
const TRIANGLE_DOOR_FLAG: u32 = 0x1000;
/// Triangle flag the actor radius check tests.
const TRIANGLE_BLOCKED_FLAG: u32 = 0x10;
/// The cost of a door the actor may open when it is minimal-use (`100.0f`).
const MINIMAL_USE_DOOR_COST: u32 = 0x0101_6410;
/// The settings object whose float `GetNodeConnections` compares with the
/// actor radius.
const RADIUS_SETTING: u32 = 0x011d_6ef0;
/// The double `1.0`.
const ONE: u32 = 0x0101_2070;
/// The double `0.0`.
const ZERO: u32 = 0x0101_2060;

/// Offset of the `NiPoint3` the search measures its heuristic from.
const AVOID_NODE_CENTER: u32 = 0x208c;

/// A float the exe copies through `FLD` and `FSTP`: a signaling NaN comes
/// out quiet.
fn quiet(value: f32) -> f32 {
    let bits = value.to_bits();
    if bits & 0x7f80_0000 == 0x7f80_0000 && bits & 0x007f_ffff != 0 {
        f32::from_bits(bits | 0x0040_0000)
    } else {
        value
    }
}

// Typed from 006a8d20
/// `NavMeshSearchClosePoint::SetNodeData`. The heuristic is the bound less the distance to the
/// centre of the places to avoid, kept within `0..=bound`.
pub fn nav_mesh_search_close_point_set_node_data(
    e: &mut Engine,
    this: Ptr<NavMeshSearchClosePoint>,
    node: Ptr<AStarNodeNavMeshSearch>,
    mesh: Ptr,
    triangle: u16,
) {
    e.set(node, AStarNodeNavMeshSearch::pNavMesh, mesh);
    e.set(node, AStarNodeNavMeshSearch::sTriangle, triangle);
    let scratch = e.mem.alloc(0x20);
    let center = scratch;
    let offset = scratch + 0xc;
    let heuristic = scratch + 0x18;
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
    for (field, delta) in [
        (AStarNodeNavMeshSearch::CenterX, 0u32),
        (AStarNodeNavMeshSearch::CenterY, 4),
        (AStarNodeNavMeshSearch::CenterZ, 8),
    ] {
        let value = e.mem.f32(center + delta);
        e.set(node, field, quiet(value));
    }
    let avoid_center = this.addr().wrapping_add(AVOID_NODE_CENTER);
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(center),
            crate::word_as(offset),
            crate::word_as(avoid_center)
        )
    );
    let length = typed_call!(
        crate::pathing::FAMILY,
        0x0045_7990,
        crate::pathing::point::length(e, crate::word_as(offset))
    )
    .into_ret()
    .f64();
    let upper_bound = e.get(this, NavMeshSearchClosePoint::fDistanceUpperBound);
    let value = x87_store32(x87_sub(x87_m32(upper_bound.to_bits()), length));
    e.mem.set_u32(heuristic, value);
    typed_call!(
        crate::game_update::FAMILY,
        0x0053_30e0,
        crate::game_update::image_space::clamp(
            e,
            crate::word_as(heuristic),
            crate::word_as(0.0f32),
            crate::word_as(quiet(upper_bound))
        )
    );
    let value = e.mem.f32(heuristic);
    e.set(node, AStarNodeNavMeshSearch::fHeuristic, quiet(value));
    e.mem.free(scratch);
}

/// The scratch words `GetNodeConnections` keeps on the stack for the edge it
/// is looking at: the new node's address, the neighbouring navmesh, a third
/// output word and the neighbouring triangle.
struct EdgeScratch {
    node: u32,
    mesh: u32,
    other: u32,
    triangle: u32,
}

/// The navmesh and triangle of a search node, as they are now.
fn node_place(e: &Engine, node: Ptr<AStarNodeNavMeshSearch>) -> (Ptr, u32) {
    let mesh = e.get(node, AStarNodeNavMeshSearch::pNavMesh);
    let triangle = u32::from(e.get(node, AStarNodeNavMeshSearch::sTriangle));
    (mesh, triangle)
}

/// Expands one edge of the node: the body of the loop of `GetNodeConnections`.
#[allow(clippy::too_many_arguments)]
fn expand_edge(
    e: &mut Engine,
    this: Ptr<NavMeshSearchClosePoint>,
    node: Ptr<AStarNodeNavMeshSearch>,
    list: Ptr,
    edge: u32,
    scratch: &EdgeScratch,
    lock: u32,
    flag: u32,
) {
    // The game reads the node's mesh and triangle and the request again for every use.
    let (node_mesh, node_triangle) = node_place(e, node);
    let found = typed_call!(
        crate::pathing::FAMILY,
        0x0068_f460,
        crate::pathing::navmesh::matching_edge(
            e,
            crate::word_as(node_mesh),
            crate::word_as(node_triangle),
            crate::word_as(edge),
            crate::word_as(scratch.mesh),
            crate::word_as(scratch.triangle),
            crate::word_as(scratch.other)
        )
    )
    .into_ret()
    .bool();
    if !found {
        return;
    }
    let (node_mesh, node_triangle) = node_place(e, node);
    let extra = typed_call!(
        crate::pathing::FAMILY,
        0x0068_f230,
        crate::pathing::navmesh::edge_info(
            e,
            crate::word_as(node_mesh),
            crate::word_as(node_triangle),
            crate::word_as(edge)
        )
    )
    .into_ret()
    .u32();
    if extra != 0 && e.mem.u32(extra) == 1 {
        return;
    }
    let mut cost = 1.0f32;
    let neighbour_mesh = e.mem.u32(scratch.mesh);
    let neighbour_triangle = u32::from(e.mem.u16(scratch.triangle));
    let record = typed_call!(
        crate::pathing::FAMILY,
        0x0055_82f0,
        crate::pathing::navmesh::triangle(
            e,
            crate::word_as(neighbour_mesh),
            crate::word_as(neighbour_triangle)
        )
    )
    .addr();
    if typed_call!(
        crate::pathing::FAMILY,
        0x0069_1140,
        crate::pathing::navmesh::has_flags(
            e,
            crate::word_as(record),
            crate::word_as(TRIANGLE_DOOR_FLAG)
        )
    )
    .into_ret()
    .bool()
    {
        let request = e.get(this, NavMeshSearchClosePoint::pCurrentRequest);
        if typed_call!(
            crate::interface::FAMILY,
            0x0073_cb80,
            crate::interface::caravan_menu::fn_0073cb80(e, crate::word_as(request))
        )
        .into_ret()
        .bool()
        {
            return;
        }
        let door_info = typed_call!(
            crate::pathing::FAMILY,
            0x0069_9af0,
            crate::pathing::navmesh_util_doors::nav_mesh_get_closed_door_info_for_triangle(
                e,
                crate::word_as(neighbour_mesh),
                crate::word_as(neighbour_triangle)
            )
        )
        .addr();
        let door_id = e.mem.u32(door_info);
        let door = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(door_id))
        )
        .into_ret()
        .u32();
        if door != 0 {
            typed_call!(
                crate::door_lock::FAMILY,
                0x0050_1d20,
                crate::door_lock::door_lock_door_lock(
                    e,
                    crate::word_as(lock),
                    crate::word_as(door)
                )
            );
            let request = e.get(this, NavMeshSearchClosePoint::pCurrentRequest);
            let lock_data = typed_call!(
                crate::pathing::FAMILY,
                0x006c_9900,
                crate::pathing::search::at_5c(e, crate::word_as(request))
            )
            .into_ret()
            .u32();
            let can_unlock = typed_call!(
                crate::door_lock::FAMILY,
                0x0050_2450,
                crate::door_lock::door_lock_can_actor_unlock_door_lock(
                    e,
                    crate::word_as(lock),
                    crate::word_as(lock_data),
                    crate::word_as(door),
                    crate::word_as(flag)
                )
            )
            .into_ret()
            .bool();
            if !can_unlock {
                typed_call!(
                    crate::door_lock::FAMILY,
                    0x0050_1e50,
                    crate::door_lock::door_lock_destructor(e, crate::word_as(lock))
                );
                return;
            }
            let base_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, door));
            if typed_call!(
                crate::forms::FAMILY,
                0x0051_8000,
                crate::forms::operations::tes_object_door_is_minimal_use(
                    e,
                    crate::word_as(base_form)
                )
            )
            .into_ret()
            .bool()
            {
                cost = quiet(e.global::<f32>(MINIMAL_USE_DOOR_COST));
            }
            typed_call!(
                crate::door_lock::FAMILY,
                0x0050_1e50,
                crate::door_lock::door_lock_destructor(e, crate::word_as(lock))
            );
        }
    }
    let request = e.get(this, NavMeshSearchClosePoint::pCurrentRequest);
    let actor_radius = typed_call!(
        crate::pathing::FAMILY,
        0x0069_ef80,
        crate::pathing::search::request_radius(e, crate::word_as(request))
    )
    .into_ret()
    .f64();
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(RADIUS_SETTING))
    )
    .into_ret()
    .u32();
    if f64::from(e.mem.f32(setting)) < actor_radius {
        let record = typed_call!(
            crate::pathing::FAMILY,
            0x0055_82f0,
            crate::pathing::navmesh::triangle(
                e,
                crate::word_as(neighbour_mesh),
                crate::word_as(neighbour_triangle)
            )
        )
        .addr();
        if typed_call!(
            crate::pathing::FAMILY,
            0x0069_1140,
            crate::pathing::navmesh::has_flags(
                e,
                crate::word_as(record),
                crate::word_as(TRIANGLE_BLOCKED_FLAG)
            )
        )
        .into_ret()
        .bool()
        {
            return;
        }
    }
    let mut heuristic = 0.0f32;
    if f64::from(cost) != e.global::<f64>(ONE) {
        heuristic = quiet(cost);
    }
    let key = typed_call!(
        crate::pathing::FAMILY,
        0x006a_94f0,
        crate::pathing::search::node_key(
            e,
            crate::word_as(this),
            crate::word_as(neighbour_mesh),
            crate::word_as(neighbour_triangle)
        )
    )
    .into_ret()
    .u32();
    let status = typed_call!(
        crate::pathing::FAMILY,
        0x006a_7e00,
        crate::pathing::navmesh_search::get_or_create_node(
            e,
            crate::word_as(this),
            crate::word_as(key),
            crate::word_as(heuristic),
            crate::word_as(scratch.node)
        )
    )
    .into_ret()
    .i32();
    if status == 0 {
        let new_node = e.mem.u32(scratch.node);
        typed_call!(
            crate::pathing::FAMILY,
            0x006a_8d20,
            crate::pathing::search_close_point::nav_mesh_search_close_point_set_node_data(
                e,
                crate::word_as(this),
                crate::word_as(Ptr::<()>::new(new_node)),
                crate::word_as(Ptr::<()>::new(neighbour_mesh)),
                crate::word_as((neighbour_triangle & 0xffff) as u16)
            )
        );
    } else if status != 1 {
        return;
    }
    let new_node = Ptr::<AStarNodeNavMeshSearch>::new(e.mem.u32(scratch.node));
    let (node_mesh, node_triangle) = node_place(e, node);
    e.set(
        new_node,
        AStarNodeNavMeshSearch::ParentLink_pNavMesh,
        node_mesh,
    );
    e.set(
        new_node,
        AStarNodeNavMeshSearch::ParentLink_sTriangle,
        (node_triangle & 0xffff) as u16,
    );
    e.set(
        new_node,
        AStarNodeNavMeshSearch::ParentLink_iEdgeIndex,
        edge,
    );
    typed_call!(
        crate::ai::FAMILY,
        0x007c_b2e0,
        crate::ai::components::hitdata_update_array_reserve_slot(
            e,
            crate::word_as(list),
            crate::word_as(scratch.node)
        )
    );
}

// Typed from 006a8dc0
/// `NavMeshSearchClosePoint::GetNodeConnections`: the three neighbours in a random order, without
/// doors the actor can't open and gaps too narrow for it. The request and the node's place are
/// read again for each use.
pub fn nav_mesh_search_close_point_get_node_connections(
    e: &mut Engine,
    this: Ptr<NavMeshSearchClosePoint>,
    node: Ptr<AStarNodeNavMeshSearch>,
    list: Ptr,
) -> bool {
    let position = e.mem.alloc(0xc);
    typed_call!(
        crate::pathing::FAMILY,
        0x006a_6eb0,
        crate::pathing::search::location_center(
            e,
            crate::word_as(node.addr().wrapping_add(8)),
            crate::word_as(position)
        )
    );
    let random = typed_call!(
        crate::forms::FAMILY,
        0x0048_7f50,
        crate::forms::leveled_list::random_number(e)
    )
    .into_ret()
    .u32()
        % 6;
    let start = random / 2;
    let step = (random & 1) + 1;
    let block = e.mem.alloc(0x30);
    let scratch = EdgeScratch::new(block);
    let lock = block + 0x10;
    let flag = block + 0x2c;
    let mut edge = start;
    for _ in 0..3 {
        expand_edge(e, this, node, list, edge, &scratch, lock, flag);
        edge = (edge + step) % 3;
    }
    e.mem.free(block);
    e.mem.free(position);
    true
}

// Typed from 006a90a0
/// `NavMeshSearchClosePoint::IsGoalNode`: far enough from the request's origin, valid for the
/// actor's radius and free of avoided places (a NaN cost fails).
pub fn nav_mesh_search_close_point_is_goal_node(
    e: &mut Engine,
    this: Ptr<NavMeshSearchClosePoint>,
    node: Ptr<AStarNodeNavMeshSearch>,
) -> bool {
    let scratch = e.mem.alloc(0x30);
    let center = scratch;
    let origin_position = scratch + 0xc;
    let difference = scratch + 0x18;
    typed_call!(
        crate::pathing::FAMILY,
        0x006a_6eb0,
        crate::pathing::search::location_center(
            e,
            crate::word_as(node.addr().wrapping_add(8)),
            crate::word_as(center)
        )
    );
    let request = e.get(this, NavMeshSearchClosePoint::pCurrentRequest);
    let origin = typed_call!(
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
            crate::word_as(origin),
            crate::word_as(origin_position)
        )
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(origin_position),
            crate::word_as(difference),
            crate::word_as(center)
        )
    );
    let distance = typed_call!(
        crate::pathing::FAMILY,
        0x0058_9850,
        crate::pathing::point::length_2d(e, crate::word_as(difference))
    )
    .into_ret()
    .f32();
    let minimum = e.get(this, NavMeshSearchClosePoint::fMinDistance);
    let result = if minimum > distance {
        false
    } else {
        let mesh = e.get(node, AStarNodeNavMeshSearch::pNavMesh);
        let owner = typed_call!(
            crate::pathing::FAMILY,
            0x0068_efb0,
            crate::pathing::navmesh::info(e, crate::word_as(mesh))
        )
        .into_ret()
        .u32();
        e.with_stack(0x28, |e, location| {
            typed_call!(
                crate::pathing::FAMILY,
                0x006d_cf20,
                crate::pathing::location::new_in(
                    e,
                    crate::word_as(location),
                    crate::word_as(center),
                    crate::word_as(owner)
                )
            );
            let request = e.get(this, NavMeshSearchClosePoint::pCurrentRequest);
            let radius = typed_call!(
                crate::pathing::FAMILY,
                0x0069_ef80,
                crate::pathing::search::request_radius(e, crate::word_as(request))
            )
            .into_ret()
            .f32();
            let valid = typed_call!(
                crate::pathing::FAMILY,
                0x006d_9480,
                crate::pathing::pathfind::no_open_edge_near(
                    e,
                    crate::word_as(location),
                    crate::word_as(radius)
                )
            )
            .into_ret()
            .bool();
            let result = if valid {
                let mut cost = 0.0f32;
                let request = e.get(this, NavMeshSearchClosePoint::pCurrentRequest);
                if typed_call!(
                    crate::pathing::FAMILY,
                    0x0069_e390,
                    crate::pathing::search::first_word_at_94(e, crate::word_as(request))
                )
                .into_ret()
                .u32()
                    != 0
                {
                    let request = e.get(this, NavMeshSearchClosePoint::pCurrentRequest);
                    let avoid_nodes = typed_call!(
                        crate::pathing::FAMILY,
                        0x0069_e390,
                        crate::pathing::search::first_word_at_94(e, crate::word_as(request))
                    )
                    .into_ret()
                    .u32();
                    cost = typed_call!(
                        crate::pathing::FAMILY,
                        0x006d_c990,
                        crate::pathing::avoid_node::array_cost_for_point(
                            e,
                            crate::word_as(avoid_nodes),
                            crate::word_as(center)
                        )
                    )
                    .into_ret()
                    .f32();
                }
                f64::from(cost) <= e.global::<f64>(ZERO)
            } else {
                false
            };
            typed_call!(
                crate::forms::FAMILY,
                0x004f_f7e0,
                crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
            );
            result
        })
    };
    e.mem.free(scratch);
    result
}

impl EdgeScratch {
    fn new(base: u32) -> Self {
        EdgeScratch {
            node: base,
            mesh: base + 4,
            other: base + 8,
            triangle: base + 12,
        }
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x006a_8d20,
            nav_mesh_search_close_point_set_node_data(
                Ptr<NavMeshSearchClosePoint>,
                Ptr<AStarNodeNavMeshSearch>,
                Ptr,
                u16,
            )
        ),
        entry!(
            0x006a_8dc0,
            nav_mesh_search_close_point_get_node_connections(
                Ptr<NavMeshSearchClosePoint>,
                Ptr<AStarNodeNavMeshSearch>,
                Ptr,
            ) -> bool
        ),
        entry!(
            0x006a_90a0,
            nav_mesh_search_close_point_is_goal_node(
                Ptr<NavMeshSearchClosePoint>,
                Ptr<AStarNodeNavMeshSearch>,
            ) -> bool
        ),
    ]
}
