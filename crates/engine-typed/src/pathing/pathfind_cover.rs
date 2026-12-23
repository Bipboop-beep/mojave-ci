//! The cover objects of `pathfind` (the `combatcoverlocation` area of `fallout shared/pathfinding`):
//! the covered-move request's cover point and cover pointer setters, the constructors and
//! destructors of `CombatCoverLocation`, `PathingCoverLocation`, `CoverReservationInfo` and
//! `CombatCoverSearchInfo` (with the scalar deleting destructor), and the random point near a
//! request's origin (`fn_006d33c0` with its `fn_006d34d0` random-path point).
//!
//! The one float chain of `fn_006d33c0` (a scale from the sine/cosine callees times the random
//! radius, stored as a float argument) follows the family's float rule: on the main thread the
//! `FMUL` is the x87 model's, else the plain `f64` product, rounded to a float either way.

use super::copy_point;

use super::layout::{
    CombatCoverLocation, CoverReservationInfo, PathingCoverLocation, PathingRequest,
    PathingRequestCoveredMove, SimpleArray,
};
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

// Data.

/// The zero vector the game copies into fresh `NiPoint3`s.
const ZERO_VECTOR: u32 = 0x011f_426c;
// Callees (cdecl unless noted; `ECX` is the first word otherwise).

/// `ECX` = point: the `NiPoint3` constructor (does nothing).
const POINT3_DEFAULT_CONSTRUCTOR: u32 = 0x0068_15c0;
/// `cdecl (angle)`, `float` in `ST0`: one of the two trigonometric functions of an angle in
/// radians; `004e44b0` and `004e44d0` apply the same one.
/// `cdecl (angle)`, `float` in `ST0`: the other one; `004e4470`, `004e4490` and `005b9e80`
/// apply it.
/// `ECX` = request: the address of its `Origin` location (+0x0C).
const REQUEST_ORIGIN: u32 = 0x0048_d150;
/// `ECX` = the same search, stack (request, start, path nodes, goal nodes): builds the node
/// path.
const RANDOM_POINT_SEARCH_BUILD_NODE_PATH: u32 = 0x006a_8b60;
/// `ECX` = array: destructor of the second kind.
const NODE_ARRAY_B_DESTRUCT: u32 = 0x006a_bde0;

/// Copies `count` words from `source` to `destination`.
fn copy_words(e: &mut Engine, destination: u32, source: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
}

/// Copies the five-word search node at `source` (a path node: navmesh pointer, triangle in the
/// low half of the second word, and three more words) to `destination`.
fn copy_search_node(e: &mut Engine, destination: u32, source: u32) {
    copy_words(e, destination, source, 5);
}

/// The last element of a node array (`array[count - 1]`).
fn last_node(e: &mut Engine, array: u32) -> u32 {
    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array));
    typed_call!(
        FAMILY,
        0x006b_3160,
        super::search::entry_14(e, Ptr::<SimpleArray>::new(array), count.wrapping_sub(1))
    )
}

// Typed from 006d34d0
/// Finds a path from the request's origin with the random-point search (`006a8b60`) and stores
/// in `out` a random point (`006bbad0`) on the triangle at the end of the path. Fails when the
/// origin cannot be resolved, has no navmesh and triangle, or the search finds no path.
pub fn fn_006d34d0(e: &mut Engine, request: Ptr<PathingRequest>, out: Ptr) -> bool {
    e.with_stack(0x2134 + 0x80, |e, block| {
        let ebp = block.addr() + 0x2134 + 0x40;
        let at = |off: i32| ebp.wrapping_add(off as u32);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        if !engine_core::typed_call!(
            FAMILY,
            0x006d_dc00,
            super::location::resolve_closest(e, crate::word_as(origin))
        ) {
            return false;
        }
        let holder = at(-0x10);
        let triangle = at(-0x74);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, holder)
        );
        e.mem.set_u16(triangle, 0xffff);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        if !typed_call!(
            FAMILY,
            0x006d_d640,
            super::location::mesh_and_triangle(
                e,
                Ptr::new(origin),
                Ptr::new(holder),
                Ptr::new(triangle)
            )
        ) {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, holder)
            );
            return false;
        }
        let start = at(-0x4c);
        let navmesh = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8b50,
            crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(holder))
        );
        e.mem.set_u32(start, navmesh);
        let start_triangle = e.mem.u16(triangle);
        e.mem.set_u16(start + 4, start_triangle);
        let search = at(-0x212c);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_8a80,
            crate::pathing::path_messages::new_close_point_search(e, crate::word_as(search))
        );
        let path_nodes = at(-0x8c);
        typed_call!(
            FAMILY,
            0x006a_d1b0,
            super::navsearch::node_scrap_array_new(e, Ptr::new(path_nodes), 0x20, 0, 0)
        );
        let goal_nodes = at(-0x38);
        typed_call!(
            FAMILY,
            0x006a_d250,
            super::navsearch::link_scrap_array_new(e, Ptr::new(goal_nodes), 0x20, 0, 0)
        );
        let built = e
            .call(
                RANDOM_POINT_SEARCH_BUILD_NODE_PATH,
                &args![search, request, start, path_nodes, goal_nodes],
            )
            .bool();
        if !built {
            e.call(NODE_ARRAY_B_DESTRUCT, &args![goal_nodes]);
            typed_call!(
                FAMILY,
                0x006a_bc50,
                super::max_cost::scrap_array_dtor(e, Ptr::new(path_nodes))
            );
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_8b40,
                crate::pathing::path_messages::destroy_close_point_search(
                    e,
                    crate::word_as(search)
                )
            );
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, holder)
            );
            return false;
        }
        let last = at(-0x24);
        let element = last_node(e, path_nodes);
        copy_search_node(e, last, element);
        // Three corner points, constructed by the vector constructor iterator, then read
        // from the triangle's vertices.
        let corners = at(-0x70);
        e.call(
            0x0040_1050,
            &args![corners, 0xcu32, 3u32, POINT3_DEFAULT_CONSTRUCTOR],
        );
        let last_navmesh = e.mem.u32(last);
        let last_triangle = e.mem.u16(last + 4);
        let record = typed_call!(
            FAMILY,
            0x0055_82f0,
            super::navmesh::triangle(e, Ptr::new(last_navmesh), last_triangle)
        )
        .addr();
        for corner in 0..3u32 {
            let vertex_index = typed_call!(
                FAMILY,
                0x0055_82d0,
                super::navmesh::vertex(e, Ptr::new(record), corner)
            );
            let vertex = typed_call!(
                FAMILY,
                0x0068_f0a0,
                super::navmesh::vertex_point(e, Ptr::new(last_navmesh), vertex_index)
            )
            .addr();
            copy_words(e, corners + 12 * corner, vertex, 3);
        }
        let point_result = at(-0x213c);
        let point = typed_call!(
            FAMILY,
            0x006b_bad0,
            super::circle::random_in_triangle(
                e,
                Ptr::new(point_result),
                Ptr::new(corners),
                Ptr::new(corners + 12),
                Ptr::new(corners + 24)
            )
        )
        .addr();
        copy_words(e, out.addr(), point, 3);
        e.call(NODE_ARRAY_B_DESTRUCT, &args![goal_nodes]);
        typed_call!(
            FAMILY,
            0x006a_bc50,
            super::max_cost::scrap_array_dtor(e, Ptr::new(path_nodes))
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_8b40,
            crate::pathing::path_messages::destroy_close_point_search(e, crate::word_as(search))
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fa40,
            crate::extra_data::arrays::navmesh_ptr_drop(e, holder)
        );
        true
    })
}

/// `006d3200`: the `PathingCoverLocation` constructor.
const COVER_LOCATION_CONSTRUCT: u32 = 0x006d_3200;

/// `006d32c0`: the `PathingCoverLocation` destructor.
const COVER_LOCATION_DESTRUCT: u32 = 0x006d_32c0;

// Typed from 006d30b0
/// Copies the point at `point` to the covered-move request's `CoverLocation` (+0xC8).
pub fn set_cover_location_point(e: &mut Engine, this: Ptr, point: Ptr) {
    copy_point(
        e,
        Ptr::new(point.addr()),
        this.cast::<PathingRequestCoveredMove>()
            .at(PathingRequestCoveredMove::cover_location),
    );
}

// Typed from 006d30e0
/// Stores the covered-move request's `pCombatCoverSearchInfo` (+0x108).
pub fn set_cover_search_info(e: &mut Engine, this: Ptr<PathingRequestCoveredMove>, info: u32) {
    e.set(
        this,
        PathingRequestCoveredMove::combat_cover_search_info,
        Ptr::new(info),
    );
}

// Typed from 006d3100
/// Stores the covered-move request's `pCombatCoverLocation` (+0x104).
pub fn set_cover_location(e: &mut Engine, this: Ptr<PathingRequestCoveredMove>, location: u32) {
    e.set(
        this,
        PathingRequestCoveredMove::combat_cover_location,
        Ptr::new(location),
    );
}

// Typed from 006d3120
/// Clears the covered-move request's `pCombatCoverLocation` and `pCombatCoverSearchInfo`.
pub fn clear_cover(e: &mut Engine, this: Ptr<PathingRequestCoveredMove>) {
    e.set(
        this,
        PathingRequestCoveredMove::combat_cover_location,
        Ptr::new(0),
    );
    e.set(
        this,
        PathingRequestCoveredMove::combat_cover_search_info,
        Ptr::new(0),
    );
}

// Typed from 006d3150
/// `CombatCoverLocation` constructor: clears its flags and location, copies the zero vector into
/// `CoverSearchTargetLocation`, constructs the embedded `PathingCoverLocation` (+0x14), clears
/// the key and sets the time stamp to -1, and constructs the `CoverReservationInfo` (+0x70).
/// Returns `this`.
pub fn combat_cover_location_new(
    e: &mut Engine,
    this: Ptr<CombatCoverLocation>,
) -> Ptr<CombatCoverLocation> {
    e.set(this, CombatCoverLocation::dirty, 0);
    e.set(this, CombatCoverLocation::reserved, 0);
    e.set(this, CombatCoverLocation::cover_height, 0);
    e.set(this, CombatCoverLocation::location_key, 0);
    copy_point(
        e,
        Ptr::new(ZERO_VECTOR),
        this.at(CombatCoverLocation::search_target),
    );
    e.call(COVER_LOCATION_CONSTRUCT, &args![this.byte_add(0x14)]);
    e.set(this, CombatCoverLocation::cover_location_key, 0);
    e.set(this, CombatCoverLocation::last_moved_time_stamp, -1);
    typed_call!(
        FAMILY,
        0x006d_3280,
        cover_reservation_info_new(e, this.at(CombatCoverLocation::reservation_info))
    );
    this
}

// Typed from 006d3280
/// `CoverReservationInfo` constructor: clears its six bytes. Returns `this`.
pub fn cover_reservation_info_new(
    e: &mut Engine,
    this: Ptr<CoverReservationInfo>,
) -> Ptr<CoverReservationInfo> {
    for offset in 0..6 {
        e.mem.set_u8(this.addr() + offset, 0);
    }
    this
}

// Typed from 006d33a0
/// `CombatCoverLocation` destructor: destroys the embedded `PathingCoverLocation` (+0x14).
pub fn combat_cover_location_destruct(e: &mut Engine, this: Ptr<CombatCoverLocation>) {
    e.call(COVER_LOCATION_DESTRUCT, &args![this.byte_add(0x14)]);
}

// Typed from 006d6ee0
/// Stores the three points of a `PathingCoverLocation` (the left vertex at +0x28, the right
/// vertex at +0x34 and the edge direction at +0x40) from the three points given.
pub fn set_cover_points(
    e: &mut Engine,
    this: Ptr<PathingCoverLocation>,
    left: Ptr,
    right: Ptr,
    direction: Ptr,
) {
    copy_point(
        e,
        Ptr::new(left.addr()),
        this.at(PathingCoverLocation::point_28),
    );
    copy_point(
        e,
        Ptr::new(right.addr()),
        this.at(PathingCoverLocation::point_34),
    );
    copy_point(
        e,
        Ptr::new(direction.addr()),
        this.at(PathingCoverLocation::point_40),
    );
}
