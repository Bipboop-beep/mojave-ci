use engine_core::prelude::*;
use engine_core::types::BSSimpleArray;
use engine_core::types::NiPoint3;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `PathingSolution` (Xbox PDB); the PC build has only the node data,
    /// laid out right after the `NiRefObject` base (the Xbox build's debug
    /// data is missing), so the offsets differ from the PDB's.
    pub struct PathingSolution: 0x44 {
        /// `VirtualPathingNodes` (Xbox PDB): a `BSSimpleArray` of 0x30-byte
        /// `VirtualPathingNode`s.
        0x08 VirtualPathingNodes: Inline<engine_core::types::BSSimpleArray>,
        /// `iFirstLoadedVirtualNodeIndex` (Xbox PDB).
        0x18 iFirstLoadedVirtualNodeIndex: i32,
        /// `iLastLoadedVirtualNodeIndex` (Xbox PDB).
        0x1C iLastLoadedVirtualNodeIndex: i32,
        /// `CurrentPathingNodes` (Xbox PDB): a `BSSimpleArray` of
        /// `PathingNode`s.
        0x20 CurrentPathingNodes: Inline<engine_core::types::BSSimpleArray>,
        /// `bIncompletePath` (Xbox PDB).
        0x40 bIncompletePath: bool,
    }
}

layout! {
    /// `PathBuilder` (Xbox PDB), 0x34 bytes; the PC code uses the same
    /// offsets.
    pub struct PathBuilder: 0x34 {
        /// `pRequest` (Xbox PDB): `PathingRequest*`.
        0x00 pRequest: u32,
        /// `pSolution` (Xbox PDB): `PathingSolution*`.
        0x04 pSolution: u32,
        /// `pScrapHeap` (Xbox PDB): `ScrapHeap*`, given to every scrap array.
        0x08 pScrapHeap: u32,
        /// `bPathUpdate` (Xbox PDB).
        0x10 bPathUpdate: bool,
        /// `DetailedPathInfos` (Xbox PDB): `BSSimpleArray<NavMeshInfo const *>`.
        0x14 DetailedPathInfos: Inline<BSSimpleArray>,
        /// `DetailedPathMeshes` (Xbox PDB): `BSSimpleArray<NavMeshPtr>`.
        0x24 DetailedPathMeshes: Inline<BSSimpleArray>,
    }
}

layout! {
    /// `RayCastPathRequest` (Xbox PDB), 0x68 bytes.
    pub struct RayCastPathRequest: 0x68 {
        /// `eType` (Xbox PDB): `RAYCAST_REQUEST_TYPE`.
        0x00 eType: u32,
        /// `pInitialPathRequest` (Xbox PDB): `PathingRequest*`.
        0x04 pInitialPathRequest: u32,
        /// `StartLocation` (Xbox PDB): a `PathingLocation`.
        0x08 StartLocation: Inline<super::layout::PathingLocation>,
        /// `GoalLocation` (Xbox PDB): a `PathingLocation`.
        0x30 GoalLocation: Inline<super::layout::PathingLocation>,
        /// `Edges` (Xbox PDB): `BSSimpleArray<NavMeshEdgeLocation>`.
        0x58 Edges: Inline<BSSimpleArray>,
    }
}

/// Size of a `PathingLocation` (Xbox PDB).
const PATHING_LOCATION_SIZE: u32 = 0x28;
/// The point the game passes with every node it appends (`0069f920`);
/// `00568fa0` also returns it when a door has no linked position.
const POINT_011F426C: u32 = 0x011f_426c;
/// The `TES` pointer (`ECX` of `0045cbc0`).
const TES_POINTER: u32 = 0x011d_ea10;
/// Settings (`Setting` objects; `00408d60` returns their bool value's
/// address, `00403e20` their float value's).
const SETTING_RAY_CAST_011D7404: u32 = 0x011d_7404;
const SETTING_DIRECT_LINE_011D73D8: u32 = 0x011d_73d8;
const SETTING_RADIUS_011D6EF0: u32 = 0x011d_6ef0;
/// `double`: the squared distance between the first (or last) two current
/// nodes must exceed it before a tangent is built (`fn_006ca0e0`).
const TANGENT_DISTANCE_01017A10: u32 = 0x0101_7a10;
/// `double`: lowest and highest height difference accepted for a ray-cast
/// edge point (`fn_006cac90`, `fn_006cb6a0`).
const HEIGHT_LOW_0106B9F0: u32 = 0x0106_b9f0;
const HEIGHT_HIGH_0104ED58: u32 = 0x0104_ed58;
/// `float`: the weight of the triangle centre when a point is pulled into a
/// triangle.
const CENTER_WEIGHT_0101E2BC: u32 = 0x0101_e2bc;
/// `float`: the weight of the two edge vertices in `fn_006cde50` and
/// `fn_006ce2d0`.
const EDGE_WEIGHT_0104E2B8: u32 = 0x0104_e2b8;
/// `float`: the starting "best distance" of the triangle searches.
const START_DISTANCE_01016970: u32 = 0x0101_6970;
/// `double`: factor on the two end gaps in `fn_006cb950`.
const GAP_FACTOR_01011590: u32 = 0x0101_1590;
/// `double`: span below which a straight path is tried.
const SHORT_SPAN_01028338: u32 = 0x0102_8338;
/// `double`: actor radius above which large-creature rules apply.
const LARGE_RADIUS_0106C948: u32 = 0x0106_c948;
/// `double`: added to the ground height before comparing a point with it.
const GROUND_OFFSET_0104F2F0: u32 = 0x0104_f2f0;
/// `float`: the reach used for a door node instead of the target radius.
const DOOR_REACH_0101E33C: u32 = 0x0101_e33c;
/// Comparison callbacks passed to the array searches.
const BOOL_EQUALS_006CF760: u32 = 0x006c_f760;
const POINTER_EQUALS_009A3830: u32 = 0x009a_3830;
const HOLDER_EQUALS_0042FF10: u32 = 0x0042_ff10;

// ---------------------------------------------------------------------------
// Callees (outside this file)
// ---------------------------------------------------------------------------

/// Request accessors, thiscall on a `PathingRequest` (bodies read in
/// Ghidra): `Origin` (+0x0C), `Destination` (+0x34), `fActorRadius`
/// (+0x68, `ST0`), `fTargetRadius` (+0x74, `ST0`), the float at +0x8C
/// (`ST0`), the bytes at +0x98, +0x99, +0x9B, +0xA2, +0xA4, the word at
/// +0xA8 and the `NiPointer` at +0x94 (`spAvoidNodeArray`).
const REQUEST_ORIGIN: u32 = 0x0048_d150;
const REQUEST_DESTINATION: u32 = 0x006a_9540;
const REQUEST_ACTOR_RADIUS: u32 = 0x0069_ef80;
const REQUEST_TARGET_RADIUS: u32 = 0x009b_0bd0;
const REQUEST_FLOAT_8C: u32 = 0x0050_7e10;
const REQUEST_BYTE_99: u32 = 0x0050_5c00;
const REQUEST_BYTE_9B: u32 = 0x006a_9560;
const REQUEST_BYTE_A2: u32 = 0x006a_7980;
const REQUEST_WORD_A8: u32 = 0x008c_dd90;
const REQUEST_AVOID_NODE_ARRAY: u32 = 0x0069_e390;

/// Solution accessors, thiscall: virtual node `i` (`006e8f40` on +0x08),
/// the number of virtual nodes, current node `i` (on +0x20), the number of
/// current nodes, the words at +0x18 and +0x1C (first and last loaded
/// virtual node), the last current node (null when there is none) and the
/// byte at +0x40 (`bIncompletePath`).
const SOLUTION_VIRTUAL_NODE: u32 = 0x006e_78b0;
const SOLUTION_VIRTUAL_NODE_COUNT: u32 = 0x005a_4320;
const SOLUTION_CURRENT_NODE: u32 = 0x006e_7970;
const SOLUTION_CURRENT_NODE_COUNT: u32 = 0x008b_6800;
const SOLUTION_FIRST_LOADED: u32 = 0x0096_11e0;
/// Returns the word at +0x1C: the map's `PathingLocation::GetWorldspace`;
/// on a solution it is the last loaded virtual node index.
const WORD_AT_1C: u32 = 0x0044_1110;
const SOLUTION_LAST_CURRENT_NODE: u32 = 0x006b_05a0;
const SOLUTION_INCOMPLETE: u32 = 0x006b_05d0;
/// Thiscall on the solution: stores -1 in +0x18 and +0x1C after clearing
/// the current nodes.
const SOLUTION_RESET: u32 = 0x006c_93a0;
/// Thiscall (location, point): appends a current node.
const SOLUTION_ADD_CURRENT_NODE: u32 = 0x0069_f920;
/// Thiscall: removes the last current node.
const SOLUTION_REMOVE_LAST_CURRENT_NODE: u32 = 0x006c_9350;

/// Node accessors: the node's `Location` (+4), `pDoorRef` of a virtual node
/// (+0x2C), and the node position setter (copies a point to +0x2C).
const NODE_LOCATION: u32 = 0x0071_7e50;
const VIRTUAL_NODE_DOOR: u32 = 0x0055_b980;
const NODE_SET_POSITION: u32 = 0x006b_0570;

/// `PathingLocation` functions (`pathinglocation.cpp`).
const LOCATION_CONSTRUCT: u32 = 0x006d_cbb0;
const LOCATION_COPY_CONSTRUCT: u32 = 0x006d_cc40;
const LOCATION_ASSIGN: u32 = 0x006d_cce0;
const LOCATION_DESTRUCT: u32 = 0x004f_f7e0;
const LOCATION_CONSTRUCT_FROM_MESH_POINT: u32 = 0x006d_d010;
const LOCATION_CONSTRUCT_FROM_POINT_AND_INFO: u32 = 0x006d_cf20;
const LOCATION_COPY_POSITION: u32 = 0x005c_3420;
const LOCATION_GET_BEST_NAVMESH_INFO: u32 = 0x006d_d540;
const LOCATION_GET_NAVMESH: u32 = 0x006d_d610;
const LOCATION_HAS_NAVMESH_INFO: u32 = 0x006d_d6a0;
const LOCATION_RESOLVE_NAVMESH_INFO: u32 = 0x006d_d6f0;
const LOCATION_RESOLVE: u32 = 0x006d_e250;

/// `NiPoint3` helpers, thiscall: (out, other) for add and subtract, (out,
/// scalar) for the scaled copy, (other) for `+=`; the squared lengths and
/// lengths leave a `float` in `ST0`.
const POINT3_ADD: u32 = 0x0043_9e90;
const POINT3_SUBTRACT: u32 = 0x0043_9ef0;
const POINT3_TIMES_SCALAR: u32 = 0x0045_bb20;
const POINT3_LENGTH_SQUARED: u32 = 0x004a_7290;
const POINT3_LENGTH: u32 = 0x0045_7990;
const POINT2_LENGTH_SQUARED: u32 = 0x0059_5c80;
const POINT2_LENGTH: u32 = 0x0058_9850;
/// cdecl (float): the absolute value (`00408860` on its argument).
const FLOAT_ABSOLUTE_VALUE: u32 = 0x0040_8840;

/// Array helpers. `ARRAY_SIZE` returns the word at +8; `ARRAY_IS_EMPTY`
/// whether it is zero. The element accessors return the address of
/// element `i` for 4-, 12-, 16-, 0x14- and 0x28-byte elements; the "last"
/// ones of the last element.
const ARRAY_SIZE: u32 = 0x0044_ddc0;
const ARRAY_IS_EMPTY: u32 = 0x0076_b610;
const WORD_ELEMENT: u32 = 0x0087_7a30;
const SPACE_ELEMENT: u32 = 0x006a_1440;
const TRIANGLE_HANDLE_ELEMENT: u32 = 0x006b_3160;
const LAST_TRIANGLE_HANDLE: u32 = 0x006b_31a0;
const LOCATION_ELEMENT: u32 = 0x0069_1750;
/// Thiscall (value pointer, start, compare): index of the first match from
/// `start`, or -1.
const ARRAY_FIND: u32 = 0x0071_9b20;
const BOOL_ARRAY_FIND: u32 = 0x006c_f700;
/// Thiscall (word pointer): appends a word.
const ARRAY_PUSH_WORD: u32 = 0x007c_b2e0;
/// Thiscall (flag): clears an array (`DetailedPathInfos`, the segment list).
const ARRAY_CLEAR_008454F0: u32 = 0x0084_54f0;
const BOOL_SCRAP_ARRAY_CONSTRUCT: u32 = 0x006c_f570;
const BOOL_SCRAP_ARRAY_ADD: u32 = 0x006c_f520;
const BOOL_SCRAP_ARRAY_DESTRUCT: u32 = 0x006c_f610;
const SEGMENT_SCRAP_ARRAY_CONSTRUCT: u32 = 0x006c_f780;
const SEGMENT_SCRAP_ARRAY_DESTRUCT: u32 = 0x006c_f840;
const SEGMENT_ARRAY_ADD: u32 = 0x006c_f4c0;
const EDGE_ARRAY_CONSTRUCT: u32 = 0x006c_f200;
const EDGE_ARRAY_DESTRUCT: u32 = 0x006c_f230;
const EDGE_ARRAY_COPY_TO: u32 = 0x006c_f8a0;
const LOCATION_ARRAY_DESTRUCT: u32 = 0x006a_bfc0;
const LOCATION_ARRAY_COPY_TO: u32 = 0x006c_f940;
const TRIANGLE_ARRAY_A_CONSTRUCT: u32 = 0x006c_f9a0;
const TRIANGLE_ARRAY_A_DESTRUCT: u32 = 0x006a_bdc0;
const TRIANGLE_ARRAY_C_CONSTRUCT: u32 = 0x006c_f9d0;
const TRIANGLE_ARRAY_C_DESTRUCT: u32 = 0x006a_bc30;
const PORTAL_ARRAY_CONSTRUCT: u32 = 0x006c_fb20;
const PORTAL_ARRAY_DESTRUCT: u32 = 0x006c_fbc0;
const NAVMESH_LIST_CONSTRUCT: u32 = 0x0042_f800;
const NAVMESH_LIST_DESTRUCT: u32 = 0x0042_f830;
/// cdecl (list): fills the list with navmeshes (`pathfind.cpp`).
const NEARBY_NAVMESHES_FILL: u32 = 0x006d_91d0;

/// `NiPointer`-style holders of a navmesh (`NavMeshPtr`).
const NAV_HOLDER_CONSTRUCT: u32 = 0x0042_fb00;
const NAV_HOLDER_RELEASE: u32 = 0x0042_fa40;
const NI_POINTER_GET: u32 = 0x0055_9450;
const NAVMESH_HOLDER_ARRAY_ADD: u32 = 0x0042_f850;
const NAVMESH_HOLDER_ARRAY_CLEAR: u32 = 0x0042_f9c0;

/// Navmesh functions (`navmesh.cpp`, `navmesh_util.cpp`, `tesobjectcell.cpp`).
const NAVMESH_INFO_LOAD_HOLDER: u32 = 0x0069_ad00;
const NAVMESH_GET_INFO: u32 = 0x0068_efb0;
const NAVMESH_GET_CENTER: u32 = 0x0055_8220;
const NAVMESH_GET_TRIANGLE: u32 = 0x0055_82f0;
const NAVMESH_EDGE_POINTS: u32 = 0x0068_f0c0;
const NAVMESH_FIND_EDGE: u32 = 0x0069_7010;
const NAVMESH_FIND_PORTAL_TRIANGLES: u32 = 0x0069_7590;
const NAVMESH_CELL: u32 = 0x0059_bb30;
const TRIANGLE_HAS_FLAG_0X10: u32 = 0x0069_3b90;
const TRIANGLE_HANDLE_CENTER: u32 = 0x006a_6eb0;
/// cdecl helpers of `pathfind.cpp` and others.
const FIND_EDGES: u32 = 0x006d_4120;
const CHECK_LINE_OF_SIGHT: u32 = 0x006d_7350;
const BUILD_FIRST_TANGENT: u32 = 0x006d_99a0;
const BUILD_LAST_TANGENT: u32 = 0x006d_a420;
const CLAMP_INTEGER: u32 = 0x0064_7ba0;
/// `TES` ground height, thiscall (point, cell): `ST0`.
const TES_GROUND_HEIGHT: u32 = 0x0045_cbc0;

/// Settings: the address of a bool or float setting's value.
const SETTING_BOOL_ADDRESS: u32 = 0x0040_8d60;
const SETTING_FLOAT_ADDRESS: u32 = 0x0040_3e20;
const RAY_CAST_SEARCH_CONSTRUCT: u32 = 0x006e_61a0;
const RAY_CAST_SEARCH_BUILD_PATH: u32 = 0x006e_6320;
const RAY_CAST_SEARCH_DESTRUCT: u32 = 0x006e_62b0;
/// The tasklet manager (`BSTaskletManager::QInstance`) and its virtual
/// slot 0xC (thread id), the import the game asks the thread id from
/// (`0040fc90`), the path manager (`PathManager::QInstance`) and its
/// queued ray casts.
const TASKLET_MANAGER_INSTANCE: u32 = 0x00b0_0a00;
const TASKLET_MANAGER_SLOT_0C: u32 = 0x0c;
const CURRENT_THREAD_QUERY: u32 = 0x0040_fc90;
const PATH_MANAGER_INSTANCE: u32 = 0x0047_d0b0;
const PATH_MANAGER_GET_RAY_CAST_PATH_TO_NAV_MESH: u32 = 0x006e_bbf0;

// ---------------------------------------------------------------------------
// Frames and small helpers
// ---------------------------------------------------------------------------

/// The stack frame of a translated function: a zeroed block standing in for
/// the game's stack, addressed by the `EBP`-relative offsets the code uses.
#[derive(Clone, Copy)]
struct Frame(u32);

/// Runs `body` with a zeroed frame of `locals` bytes (the `SUB ESP` or
/// `__alloca_probe` size) plus slack.
fn with_frame<R>(e: &mut Engine, locals: u32, body: impl FnOnce(&mut Engine, Frame) -> R) -> R {
    e.with_stack(locals + 0x80, |e, block| {
        body(e, Frame(block.addr() + locals + 0x40))
    })
}

fn request(e: &Engine, this: Ptr<PathBuilder>) -> u32 {
    e.get(this, PathBuilder::pRequest)
}

fn solution(e: &Engine, this: Ptr<PathBuilder>) -> u32 {
    e.get(this, PathBuilder::pSolution)
}

fn scrap_heap(e: &Engine, this: Ptr<PathBuilder>) -> u32 {
    e.get(this, PathBuilder::pScrapHeap)
}

fn call_u32(e: &mut Engine, addr: u32, words: &[u32]) -> u32 {
    e.call(addr, words).u32()
}

fn call_bool(e: &mut Engine, addr: u32, words: &[u32]) -> bool {
    e.call(addr, words).bool()
}

fn virtual_node(e: &mut Engine, solution: u32, index: u32) -> u32 {
    call_u32(e, SOLUTION_VIRTUAL_NODE, &[solution, index])
}

fn node_location(e: &mut Engine, node: u32) -> u32 {
    call_u32(e, NODE_LOCATION, &[node])
}

/// `005c3420`: copies the location's point into `out` and returns `out`.
fn location_point(e: &mut Engine, location: u32, out: u32) -> u32 {
    call_u32(e, LOCATION_COPY_POSITION, &[location, out])
}

fn array_size(e: &mut Engine, array: u32) -> u32 {
    call_u32(e, ARRAY_SIZE, &[array])
}

/// The word stored in element `index` of a 4-byte array.
fn word_element(e: &mut Engine, array: u32, index: u32) -> u32 {
    let slot = call_u32(e, WORD_ELEMENT, &[array, index]);
    e.mem.u32(slot)
}

fn copy_point(e: &mut Engine, destination: u32, source: u32) {
    for i in 0..3 {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
}

/// A `float` constant as `FLD`/`FSTP` pushes it.
fn float_constant_bits(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.global::<u32>(addr))
}

/// `00408d60` on a bool setting, then the byte at the returned address.
fn setting_bool(e: &mut Engine, setting: u32) -> bool {
    let value = call_u32(e, SETTING_BOOL_ADDRESS, &[setting]);
    e.mem.u8(value) != 0
}

/// Whether the tasklet manager reports the current thread (the vcall the
/// ray-cast builders make before queuing their work on the path manager).
fn on_tasklet_thread(e: &mut Engine) -> bool {
    let manager = call_u32(e, TASKLET_MANAGER_INSTANCE, &[]);
    let thread = call_u32(e, CURRENT_THREAD_QUERY, &[]);
    e.vcall(manager, TASKLET_MANAGER_SLOT_0C, &[thread]).bool()
}

/// The `fTargetRadius` or door reach comparison shared by `fn_006cc5e0`:
/// `reach * reach > |offset.xy|^2` and `|offset.z| <` the high height limit.
fn within_reach(e: &mut Engine, reach: f32, offset: u32) -> bool {
    let planar = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0059_5c80,
        crate::pathing::point::length_xy_squared(e, crate::word_as(offset))
    ))
    .f64();
    let inside = f64::from(reach) * f64::from(reach) > planar;
    if !inside {
        return false;
    }
    let height = x87_quiet_bits(e.mem.u32(offset + 8));
    let absolute = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0040_8840,
        crate::pathing::point::abs(e, crate::word_as(height))
    ))
    .f64();
    absolute < e.global::<f64>(HEIGHT_HIGH_0104ED58)
}

/// The reach `fn_006cc5e0` uses for the node `node`: the door reach for a
/// door node (`fn_006ca0c0`), the request's target radius otherwise.
fn node_reach(e: &mut Engine, request: u32, node: u32) -> f32 {
    if typed_call!(
        crate::pathing::FAMILY,
        0x006c_a0c0,
        crate::pathing::builder_nodes::virtual_node_is_door(e, crate::word_as(node))
    )
    .into_ret()
    .bool()
    {
        f32::from_bits(float_constant_bits(e, DOOR_REACH_0101E33C))
    } else {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009b_0bd0,
            crate::ai::fields::explosion_read_f32_at_74(e, crate::word_as(request))
        )
    }
}

/// Writes a `PathBuilder::VirtualNodeSegment` (Xbox PDB: first and last
/// virtual node, `bHasNavMeshes`) at `segment` and appends it.
fn add_segment(
    e: &mut Engine,
    segments: u32,
    segment: u32,
    first: i32,
    last: i32,
    navmeshes: bool,
) {
    e.mem.set_i32(segment, first);
    e.mem.set_i32(segment + 4, last);
    e.mem.set_u8(segment + 8, u8::from(navmeshes));
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006c_f4c0,
        crate::pathing::path_arrays::append_12(
            e,
            crate::word_as(segments),
            crate::word_as(segment)
        )
    );
}

/// Copies the locations of the current nodes `near` and `far` into the
/// stack locations `near_copy` and `far_copy` (`fn_006ca0e0`).
fn copy_node_locations(e: &mut Engine, near: u32, far: u32, near_copy: u32, far_copy: u32) {
    let location = node_location(e, near);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_cc40,
        crate::pathing::location::copy(e, crate::word_as(near_copy), crate::word_as(location))
    );
    let location = node_location(e, far);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_cc40,
        crate::pathing::location::copy(e, crate::word_as(far_copy), crate::word_as(location))
    );
}

// Typed from 006ca0e0
/// Builds the detailed path of the loaded run of virtual nodes from
/// `index`: resets the solution (`006c93a0`), finds the run
/// (`fn_006c9fc0`; none: returns true), stores it as the first and last
/// loaded virtual node, builds the nodes (`fn_006ca850`). With the
/// request's first tangent flag (`fn_006ca4c0`) on a run that starts at 0
/// the first current node gets the start tangent (`006d99a0`); when the
/// build succeeded, the request's byte +0x99 is set and the run ends at the
/// last virtual node, the last current node gets the end tangent
/// (`006da420`). `segment_word` is passed on to `fn_006ca850`, which does
/// not read it. Returns whether the nodes were built (false also when
/// nothing was and there are no current nodes).
pub fn fn_006ca0e0(e: &mut Engine, this: Ptr<PathBuilder>, segment_word: u32, index: i32) -> bool {
    with_frame(e, 0x160, |e, f| {
        let sol = solution(e, this);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_93a0,
            crate::pathing::pathbuilder::clear_loaded_range(e, crate::word_as(sol))
        );
        e.mem.set_i32(f.at(-0x10), -1);
        e.mem.set_i32(f.at(-0x14), -1);
        if !typed_call!(
            crate::pathing::FAMILY,
            0x006c_9fc0,
            crate::pathing::builder_run::find_virtual_node_run(
                e,
                crate::word_as(this),
                crate::word_as(index),
                crate::word_as(f.at(-0x10)),
                crate::word_as(f.at(-0x14))
            )
        )
        .into_ret()
        .bool()
        {
            return true;
        }
        let solution_ptr = Ptr::<PathingSolution>::new(sol);
        let first = e.mem.i32(f.at(-0x10));
        e.set(
            solution_ptr,
            PathingSolution::iFirstLoadedVirtualNodeIndex,
            first,
        );
        let last = e.mem.i32(f.at(-0x14));
        e.set(
            solution_ptr,
            PathingSolution::iLastLoadedVirtualNodeIndex,
            last,
        );
        let built = typed_call!(
            crate::pathing::FAMILY,
            0x006c_a850,
            crate::pathing::pathbuilder_rest::fn_006ca850(
                e,
                crate::word_as(this),
                crate::word_as(segment_word)
            )
        )
        .into_ret()
        .bool();
        if !built && call_u32(e, SOLUTION_CURRENT_NODE_COUNT, &[sol]) == 0 {
            return false;
        }
        let req = request(e, this);
        if typed_call!(
            crate::pathing::FAMILY,
            0x006c_a4c0,
            crate::pathing::builder_accessors::first_tangent_uses_heading(e, crate::word_as(req))
        )
        .into_ret()
        .bool()
            && call_u32(e, SOLUTION_FIRST_LOADED, &[sol]) == 0
            && call_u32(e, SOLUTION_CURRENT_NODE_COUNT, &[sol]) >= 2
        {
            let near = call_u32(e, SOLUTION_CURRENT_NODE, &[sol, 0]);
            let far = call_u32(e, SOLUTION_CURRENT_NODE, &[sol, 1]);
            if near != 0 && far != 0 {
                let (near_copy, far_copy) = (f.at(-0x70), f.at(-0x48));
                copy_node_locations(e, near, far, near_copy, far_copy);
                let near_point = location_point(e, near_copy, f.at(-0x120));
                let far_point = location_point(e, far_copy, f.at(-0x114));
                let offset = call_u32(e, POINT3_SUBTRACT, &[far_point, f.at(-0x12c), near_point]);
                let distance = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x004a_7290,
                    crate::pathing::point::length_squared(e, crate::word_as(offset))
                ))
                .f64();
                if distance > e.global::<f64>(TANGENT_DISTANCE_01017A10) {
                    let radius = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x0069_ef80,
                        crate::pathing::search::request_radius(e, crate::word_as(req))
                    ))
                    .f32();
                    let heading = typed_call!(
                        crate::pathing::FAMILY,
                        0x006c_a4e0,
                        crate::pathing::builder_accessors::initial_heading(e, crate::word_as(req))
                    )
                    .into_ret()
                    .f32();
                    engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x006d_99a0,
                        crate::pathing::pathfind::build_first_tangent(
                            e,
                            crate::word_as(f.at(-0x7c)),
                            crate::word_as(heading.to_bits()),
                            crate::word_as(near_copy),
                            crate::word_as(far_copy),
                            crate::word_as(radius.to_bits())
                        )
                    );
                    engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x006b_0570,
                        crate::pathing::smoother_pov::set_node_point(
                            e,
                            crate::word_as(near),
                            crate::word_as(f.at(-0x7c))
                        )
                    );
                }
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004f_f7e0,
                    crate::forms::fields::write_save_game_vtable(e, crate::word_as(far_copy))
                );
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004f_f7e0,
                    crate::forms::fields::write_save_game_vtable(e, crate::word_as(near_copy))
                );
            }
        }
        if built && call_bool(e, REQUEST_BYTE_99, &[req]) {
            let last_loaded = call_u32(e, WORD_AT_1C, &[sol]);
            let count = call_u32(e, SOLUTION_VIRTUAL_NODE_COUNT, &[sol]);
            if last_loaded == count.wrapping_sub(1) {
                let count = call_u32(e, SOLUTION_CURRENT_NODE_COUNT, &[sol]);
                let near = call_u32(e, SOLUTION_CURRENT_NODE, &[sol, count.wrapping_sub(1)]);
                let count = call_u32(e, SOLUTION_CURRENT_NODE_COUNT, &[sol]);
                let far = call_u32(e, SOLUTION_CURRENT_NODE, &[sol, count.wrapping_sub(2)]);
                if near != 0 && far != 0 {
                    let (near_copy, far_copy) = (f.at(-0xac), f.at(-0xd4));
                    copy_node_locations(e, near, far, near_copy, far_copy);
                    let far_point = location_point(e, far_copy, f.at(-0x144));
                    let near_point = location_point(e, near_copy, f.at(-0x138));
                    let offset =
                        call_u32(e, POINT3_SUBTRACT, &[near_point, f.at(-0x150), far_point]);
                    let distance = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x004a_7290,
                        crate::pathing::point::length_squared(e, crate::word_as(offset))
                    ))
                    .f64();
                    if distance > e.global::<f64>(TANGENT_DISTANCE_01017A10) {
                        let end_copy = f.at(-0x108);
                        let location = node_location(e, near);
                        engine_core::typed_call!(
                            crate::pathing::FAMILY,
                            0x006d_cc40,
                            crate::pathing::location::copy(
                                e,
                                crate::word_as(end_copy),
                                crate::word_as(location)
                            )
                        );
                        let radius = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                            crate::pathing::FAMILY,
                            0x0069_ef80,
                            crate::pathing::search::request_radius(e, crate::word_as(req))
                        ))
                        .f32();
                        let value = engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0050_7e10,
                            crate::forms::fields::read_f32_at_8c(e, crate::word_as(req))
                        );
                        engine_core::typed_call!(
                            crate::pathing::FAMILY,
                            0x006d_a420,
                            crate::pathing::pathfind::first_tangent_back(
                                e,
                                crate::word_as(f.at(-0xe0)),
                                crate::word_as(value.to_bits()),
                                crate::word_as(end_copy),
                                crate::word_as(radius.to_bits())
                            )
                        );
                        engine_core::typed_call!(
                            crate::pathing::FAMILY,
                            0x006b_0570,
                            crate::pathing::smoother_pov::set_node_point(
                                e,
                                crate::word_as(near),
                                crate::word_as(f.at(-0xe0))
                            )
                        );
                        engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x004f_f7e0,
                            crate::forms::fields::write_save_game_vtable(
                                e,
                                crate::word_as(end_copy)
                            )
                        );
                    }
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004f_f7e0,
                        crate::forms::fields::write_save_game_vtable(e, crate::word_as(far_copy))
                    );
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004f_f7e0,
                        crate::forms::fields::write_save_game_vtable(e, crate::word_as(near_copy))
                    );
                }
            }
        }
        built
    })
}

// Typed from 006ca500
/// Splits the loaded virtual nodes (first to last loaded index) into
/// `PathBuilder::VirtualNodeSegment`s appended to `segments` (cleared
/// first): runs of nodes without bit 0 (`fn_006ca830`) are segments without
/// navmeshes; a run with it is cut wherever two neighbouring nodes have
/// different navmesh infos that do not list each other (the arrays at
/// +0x24 and +0x34 of the info, `00719b20`). False when a node of such a
/// run has no navmesh info.
pub fn fn_006ca500(e: &mut Engine, this: Ptr<PathBuilder>, segments: u32) -> bool {
    with_frame(e, 0x98, |e, f| {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0084_54f0,
            crate::dispatch::refs::array_clear(e, crate::word_as(segments), crate::word_as(0))
        );
        let sol = solution(e, this);
        let solution_ptr = Ptr::<PathingSolution>::new(sol);
        let first = e.get(solution_ptr, PathingSolution::iFirstLoadedVirtualNodeIndex);
        let last = e.get(solution_ptr, PathingSolution::iLastLoadedVirtualNodeIndex);
        let flags = f.at(-0x28);
        let heap = scrap_heap(e, this);
        let count = last.wrapping_sub(first).wrapping_add(1) as u32;
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_f570,
            crate::pathing::pathbuilder::bool_scrap_array_new(
                e,
                crate::word_as(flags),
                crate::word_as(count),
                crate::word_as(0),
                crate::word_as(heap)
            )
        );
        let mut index = first;
        while index <= last {
            let node = virtual_node(e, sol, index as u32);
            let value = typed_call!(
                crate::pathing::FAMILY,
                0x006c_a830,
                crate::pathing::builder_accessors::node_has_flag_1(e, crate::word_as(node))
            )
            .into_ret()
            .bool();
            e.mem.set_u8(f.at(-0x85), u8::from(value));
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006c_f520,
                crate::pathing::pathbuilder::bool_array_add(
                    e,
                    crate::word_as(flags),
                    crate::word_as(f.at(-0x85))
                )
            );
            index = index.wrapping_add(1);
        }
        let mut start = first;
        while start <= last {
            e.mem.set_u8(f.at(-0x86), 1);
            let found = e
                .call(
                    BOOL_ARRAY_FIND,
                    &[
                        flags,
                        f.at(-0x86),
                        start.wrapping_sub(first) as u32,
                        BOOL_EQUALS_006CF760,
                    ],
                )
                .i32();
            if found == -1 {
                add_segment(e, segments, f.at(-0x84), start, last, false);
                start = last.wrapping_add(1);
                continue;
            }
            e.mem.set_u8(f.at(-0x87), 0);
            let mut end = e
                .call(
                    BOOL_ARRAY_FIND,
                    &[flags, f.at(-0x87), found as u32, BOOL_EQUALS_006CF760],
                )
                .i32()
                .wrapping_sub(1);
            if end == -2 {
                end = (array_size(e, flags) as i32).wrapping_sub(1);
            }
            let found = found.wrapping_add(first);
            let end = end.wrapping_add(first);
            if found > start {
                add_segment(
                    e,
                    segments,
                    f.at(-0x5c),
                    start,
                    found.wrapping_sub(1),
                    false,
                );
            }
            let mut current = found;
            let mut node_index = found;
            while node_index.wrapping_add(1) <= end {
                let node = virtual_node(e, sol, node_index as u32);
                let next = virtual_node(e, sol, node_index.wrapping_add(1) as u32);
                let location = node_location(e, node);
                e.call(LOCATION_RESOLVE, &[location]);
                let location = node_location(e, next);
                e.call(LOCATION_RESOLVE, &[location]);
                let location = node_location(e, node);
                let info = call_u32(e, LOCATION_GET_BEST_NAVMESH_INFO, &[location]);
                let location = node_location(e, next);
                let next_info = call_u32(e, LOCATION_GET_BEST_NAVMESH_INFO, &[location]);
                e.mem.set_u32(f.at(-0x6c), next_info);
                if info == 0 || next_info == 0 {
                    engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x006c_f610,
                        crate::pathing::path_arrays::scrap_bool_array_drop(
                            e,
                            crate::word_as(flags)
                        )
                    );
                    return false;
                }
                if info != next_info
                    && engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0071_9b20,
                        crate::dispatch::refs::array_find(
                            e,
                            crate::word_as(info + 0x24),
                            crate::word_as(f.at(-0x6c)),
                            crate::word_as(0),
                            crate::word_as(POINTER_EQUALS_009A3830)
                        )
                    ) == -1
                    && engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0071_9b20,
                        crate::dispatch::refs::array_find(
                            e,
                            crate::word_as(info + 0x34),
                            crate::word_as(f.at(-0x6c)),
                            crate::word_as(0),
                            crate::word_as(POINTER_EQUALS_009A3830)
                        )
                    ) == -1
                {
                    add_segment(e, segments, f.at(-0x78), current, node_index, true);
                    current = node_index.wrapping_add(1);
                }
                node_index = node_index.wrapping_add(1);
            }
            add_segment(e, segments, f.at(-0x48), current, end, true);
            start = end.wrapping_add(1);
        }
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_f610,
            crate::pathing::path_arrays::scrap_bool_array_drop(e, crate::word_as(flags))
        );
        true
    })
}

// Typed from 006ca850
/// Builds the current nodes of the loaded virtual nodes segment by segment
/// (`fn_006ca500`): a segment with navmeshes through `fn_006cb950`, one
/// without (or one whose build failed) through `fn_006cec40`. Unless the
/// request's byte +0xA1 is set (`fn_006caa20`), two navmesh segments in a
/// row mark the solution incomplete and fail, and so does a failed navmesh
/// segment. The code also compares the segment count with 0x100063 and
/// then only clears a local nothing reads; the comparison's array size call
/// is kept. The word argument is not read.
pub fn fn_006ca850(e: &mut Engine, this: Ptr<PathBuilder>, _unused_1: u32) -> bool {
    with_frame(e, 0x48, |e, f| {
        let segments = f.at(-0x24);
        let heap = scrap_heap(e, this);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_f780,
            crate::pathing::pathbuilder::segment_scrap_array_new(
                e,
                crate::word_as(segments),
                crate::word_as(0),
                crate::word_as(0),
                crate::word_as(heap)
            )
        );
        if !typed_call!(
            crate::pathing::FAMILY,
            0x006c_a500,
            crate::pathing::pathbuilder_rest::fn_006ca500(
                e,
                crate::word_as(this),
                crate::word_as(segments)
            )
        )
        .into_ret()
        .bool()
        {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006c_f840,
                crate::pathing::pathbuilder::segment_scrap_array_dtor(e, crate::word_as(segments))
            );
            return false;
        }
        let req = request(e, this);
        let lenient = typed_call!(
            crate::pathing::FAMILY,
            0x006c_aa20,
            crate::pathing::builder_accessors::request_byte_a1(e, crate::word_as(req))
        )
        .into_ret()
        .bool();
        array_size(e, segments);
        let sol = solution(e, this);
        let mut index = 0u32;
        while index < array_size(e, segments) {
            let mut built = false;
            let segment = call_u32(e, SPACE_ELEMENT, &[segments, index]);
            if e.mem.u8(segment + 8) != 0 {
                if index > 0 {
                    let previous = call_u32(e, SPACE_ELEMENT, &[segments, index - 1]);
                    if e.mem.u8(previous + 8) != 0 && !lenient {
                        typed_call!(
                            crate::pathing::FAMILY,
                            0x006c_9fa0,
                            crate::pathing::builder_accessors::set_incomplete(
                                e,
                                crate::word_as(sol),
                                crate::word_as(1u8)
                            )
                        );
                        engine_core::typed_call!(
                            crate::pathing::FAMILY,
                            0x006c_f840,
                            crate::pathing::pathbuilder::segment_scrap_array_dtor(
                                e,
                                crate::word_as(segments)
                            )
                        );
                        return false;
                    }
                }
                let (first, last) = (e.mem.u32(segment), e.mem.u32(segment + 4));
                built = typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_b950,
                    crate::pathing::pathbuilder_rest::fn_006cb950(
                        e,
                        crate::word_as(this),
                        crate::word_as(first),
                        crate::word_as(last)
                    )
                )
                .into_ret()
                .bool();
                if !built && !lenient {
                    engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x006c_f840,
                        crate::pathing::pathbuilder::segment_scrap_array_dtor(
                            e,
                            crate::word_as(segments)
                        )
                    );
                    return false;
                }
            }
            if !built {
                let (first, last) = (e.mem.u32(segment), e.mem.u32(segment + 4));
                if !typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_ec40,
                    crate::pathing::builder_path::build_plain_segment(
                        e,
                        crate::word_as(this),
                        crate::word_as(first),
                        crate::word_as(last)
                    )
                )
                .into_ret()
                .bool()
                {
                    engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x006c_f840,
                        crate::pathing::pathbuilder::segment_scrap_array_dtor(
                            e,
                            crate::word_as(segments)
                        )
                    );
                    return false;
                }
            }
            index += 1;
        }
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_f840,
            crate::pathing::pathbuilder::segment_scrap_array_dtor(e, crate::word_as(segments))
        );
        true
    })
}

/// The common end of `fn_006caa40`: the node's location itself when its
/// navmesh info resolves and is valid, otherwise what the edge search
/// (`006d4120`) gives (1: the location, 2: the path to a valid triangle).
fn add_resolved_location(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    location: u32,
    out: u32,
    edges: u32,
    flag: bool,
) -> i32 {
    if !call_bool(e, LOCATION_RESOLVE_NAVMESH_INFO, &[location, 0]) {
        return 2;
    }
    if call_bool(e, LOCATION_HAS_NAVMESH_INFO, &[location]) {
        typed_call!(
            crate::pathing::FAMILY,
            0x006c_f1b0,
            crate::pathing::pathbuilder::location_array_add(
                e,
                crate::word_as(out),
                crate::word_as(location)
            )
        );
        return 1;
    }
    match e.call(FIND_EDGES, &[location, 10, edges]).i32() {
        1 => {
            typed_call!(
                crate::pathing::FAMILY,
                0x006c_f1b0,
                crate::pathing::pathbuilder::location_array_add(
                    e,
                    crate::word_as(out),
                    crate::word_as(location)
                )
            );
            1
        }
        2 => typed_call!(
            crate::pathing::FAMILY,
            0x006c_b050,
            crate::pathing::pathbuilder_rest::path_builder_build_path_to_valid_nav_mesh_triangle(
                e,
                crate::word_as(this),
                crate::word_as(location),
                crate::word_as(out),
                crate::word_as(flag),
                crate::word_as(edges)
            )
        )
        .into_ret()
        .i32(),
        _ => 2,
    }
}

// Typed from 006caa40
/// Finds the start location of the segment that begins at virtual node
/// `index` and appends it to `out`: when the path is not an update and the
/// node is not the first, a location on the edge between the previous node
/// and this one (`fn_006cde50`; for the first loaded node only when the
/// previous one has bit 1, otherwise when this one lacks it); otherwise the
/// node's own location (`add_resolved_location`), with `edges` for the
/// edge search. Returns 1 on success, 2 on failure, or what
/// `PathBuilder::BuildPathToValidNavMeshTriangle` returns.
pub fn fn_006caa40(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    index: i32,
    out: u32,
    edges: u32,
) -> i32 {
    with_frame(e, 0x80, |e, f| {
        let sol = solution(e, this);
        let node = virtual_node(e, sol, index as u32);
        if index != 0 && !e.get(this, PathBuilder::bPathUpdate) {
            let previous = virtual_node(e, sol, index.wrapping_sub(1) as u32);
            let first_loaded = call_u32(e, SOLUTION_FIRST_LOADED, &[sol]) as i32;
            let local = if index > first_loaded {
                if typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_ac70,
                    crate::pathing::builder_segments::node_has_flag_2(e, crate::word_as(previous))
                )
                .into_ret()
                .bool()
                {
                    Some(f.at(-0x3c))
                } else {
                    None
                }
            } else if !typed_call!(
                crate::pathing::FAMILY,
                0x006c_ac70,
                crate::pathing::builder_segments::node_has_flag_2(e, crate::word_as(node))
            )
            .into_ret()
            .bool()
            {
                Some(f.at(-0x64))
            } else {
                None
            };
            if let Some(location) = local {
                engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_cbb0,
                    crate::pathing::location::new(e, crate::word_as(location))
                );
                if typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_de50,
                    crate::pathing::pathbuilder_rest::fn_006cde50(
                        e,
                        crate::word_as(this),
                        crate::word_as(previous),
                        crate::word_as(node),
                        crate::word_as(location)
                    )
                )
                .into_ret()
                .bool()
                {
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006c_f1b0,
                        crate::pathing::pathbuilder::location_array_add(
                            e,
                            crate::word_as(out),
                            crate::word_as(location)
                        )
                    );
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004f_f7e0,
                        crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
                    );
                    return 1;
                }
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004f_f7e0,
                    crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
                );
            }
        }
        if !typed_call!(
            crate::pathing::FAMILY,
            0x006c_ac70,
            crate::pathing::builder_segments::node_has_flag_2(e, crate::word_as(node))
        )
        .into_ret()
        .bool()
        {
            return 2;
        }
        let location = node_location(e, node);
        add_resolved_location(e, this, location, out, edges, true)
    })
}

// Typed from 006cac90
/// Finds the end location of the segment that ends at virtual node `index`
/// and appends it to `out`: unless the node is the last virtual node, a
/// location on the edge to the next node (`fn_006ce2d0`, also stored in
/// the node; before the last loaded node only when the next one has bit 1,
/// otherwise when this one is not a door node). Otherwise the node's own
/// location; when the edge search (`006d4120`) returns 2, the first edge
/// point within the target radius (planar) and the height limits becomes
/// the location, and without one the path to a valid triangle is built.
/// Returns 1 on success, 2 on failure.
pub fn fn_006cac90(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    index: i32,
    out: u32,
    edges: u32,
) -> i32 {
    with_frame(e, 0xd0, |e, f| {
        let sol = solution(e, this);
        let node = virtual_node(e, sol, index as u32);
        let count = call_u32(e, SOLUTION_VIRTUAL_NODE_COUNT, &[sol]);
        if index != count.wrapping_sub(1) as i32 {
            let next = virtual_node(e, sol, index.wrapping_add(1) as u32);
            let last_loaded = call_u32(e, WORD_AT_1C, &[sol]) as i32;
            let local = if index < last_loaded {
                if typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_ac70,
                    crate::pathing::builder_segments::node_has_flag_2(e, crate::word_as(next))
                )
                .into_ret()
                .bool()
                {
                    Some(f.at(-0x3c))
                } else {
                    None
                }
            } else if !typed_call!(
                crate::pathing::FAMILY,
                0x006c_a0c0,
                crate::pathing::builder_nodes::virtual_node_is_door(e, crate::word_as(node))
            )
            .into_ret()
            .bool()
            {
                Some(f.at(-0x64))
            } else {
                None
            };
            if let Some(location) = local {
                engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_cbb0,
                    crate::pathing::location::new(e, crate::word_as(location))
                );
                if typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_e2d0,
                    crate::pathing::pathbuilder_rest::fn_006ce2d0(
                        e,
                        crate::word_as(this),
                        crate::word_as(node),
                        crate::word_as(next),
                        crate::word_as(location)
                    )
                )
                .into_ret()
                .bool()
                {
                    let node_loc = node_location(e, node);
                    engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x006d_cce0,
                        crate::pathing::location::assign(
                            e,
                            crate::word_as(node_loc),
                            crate::word_as(location)
                        )
                    );
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006c_f1b0,
                        crate::pathing::pathbuilder::location_array_add(
                            e,
                            crate::word_as(out),
                            crate::word_as(location)
                        )
                    );
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004f_f7e0,
                        crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
                    );
                    return 1;
                }
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004f_f7e0,
                    crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
                );
            }
        }
        if !typed_call!(
            crate::pathing::FAMILY,
            0x006c_ac70,
            crate::pathing::builder_segments::node_has_flag_2(e, crate::word_as(node))
        )
        .into_ret()
        .bool()
        {
            return 2;
        }
        let location = node_location(e, node);
        if !call_bool(e, LOCATION_RESOLVE_NAVMESH_INFO, &[location, 0]) {
            return 2;
        }
        if call_bool(e, LOCATION_HAS_NAVMESH_INFO, &[location]) {
            typed_call!(
                crate::pathing::FAMILY,
                0x006c_f1b0,
                crate::pathing::pathbuilder::location_array_add(
                    e,
                    crate::word_as(out),
                    crate::word_as(location)
                )
            );
            return 1;
        }
        match e.call(FIND_EDGES, &[location, 10, edges]).i32() {
            1 => {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_f1b0,
                    crate::pathing::pathbuilder::location_array_add(
                        e,
                        crate::word_as(out),
                        crate::word_as(location)
                    )
                );
                1
            }
            2 => {
                let req = request(e, this);
                let mut edge_index = 0u32;
                while edge_index < array_size(e, edges) {
                    let edge = typed_call!(
                        crate::pathing::FAMILY,
                        0x006c_ee10,
                        crate::pathing::builder_arrays::edge_element(
                            e,
                            crate::word_as(edges),
                            crate::word_as(edge_index)
                        )
                    )
                    .into_ret()
                    .u32();
                    let point = location_point(e, location, f.at(-0xb4));
                    call_u32(e, POINT3_SUBTRACT, &[point, f.at(-0x78), edge + 0xc]);
                    let planar = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x0059_5c80,
                        crate::pathing::point::length_xy_squared(e, crate::word_as(f.at(-0x78)))
                    ))
                    .f64();
                    let first = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x009b_0bd0,
                        crate::ai::fields::explosion_read_f32_at_74(e, crate::word_as(req))
                    ))
                    .f64();
                    let second = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x009b_0bd0,
                        crate::ai::fields::explosion_read_f32_at_74(e, crate::word_as(req))
                    ))
                    .f64();
                    let height = f64::from(e.mem.f32(f.at(-0x70)));
                    if second * first > planar
                        && height > e.global::<f64>(HEIGHT_LOW_0106B9F0)
                        && height < e.global::<f64>(HEIGHT_HIGH_0104ED58)
                    {
                        let edge = typed_call!(
                            crate::pathing::FAMILY,
                            0x006c_ee10,
                            crate::pathing::builder_arrays::edge_element(
                                e,
                                crate::word_as(edges),
                                crate::word_as(edge_index)
                            )
                        )
                        .into_ret()
                        .u32();
                        let triangle = u32::from(e.mem.u16(edge + 4));
                        let edge = typed_call!(
                            crate::pathing::FAMILY,
                            0x006c_ee10,
                            crate::pathing::builder_arrays::edge_element(
                                e,
                                crate::word_as(edges),
                                crate::word_as(edge_index)
                            )
                        )
                        .into_ret()
                        .u32();
                        let info = e.mem.u32(edge);
                        let edge = typed_call!(
                            crate::pathing::FAMILY,
                            0x006c_ee10,
                            crate::pathing::builder_arrays::edge_element(
                                e,
                                crate::word_as(edges),
                                crate::word_as(edge_index)
                            )
                        )
                        .into_ret()
                        .u32();
                        let local = f.at(-0xa0);
                        e.call(
                            LOCATION_CONSTRUCT_FROM_MESH_POINT,
                            &[local, edge + 0xc, info, triangle],
                        );
                        typed_call!(
                            crate::pathing::FAMILY,
                            0x006c_f1b0,
                            crate::pathing::pathbuilder::location_array_add(
                                e,
                                crate::word_as(out),
                                crate::word_as(local)
                            )
                        );
                        engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x004f_f7e0,
                            crate::forms::fields::write_save_game_vtable(e, crate::word_as(local))
                        );
                        return 1;
                    }
                    edge_index += 1;
                }
                typed_call!(crate::pathing::FAMILY, 0x006c_b050, crate::pathing::pathbuilder_rest::path_builder_build_path_to_valid_nav_mesh_triangle(e, crate::word_as(this), crate::word_as(location), crate::word_as(out), crate::word_as(false), crate::word_as(edges))).into_ret().i32()
            }
            _ => 2,
        }
    })
}

// Typed from 006cb050
/// `PathBuilder::BuildPathToValidNavMeshTriangle` (Xbox PDB): with the
/// ray-cast setting (`011d7404`) on, runs the edge search (`006d4120`):
/// 0 fails (2), 1 appends `location` (1), 2 ray-casts from the edges to
/// the location, queued on the path manager when on the tasklet thread,
/// otherwise with a local `RayCastPathRequest` (type `!flag`) run until the
/// search stops returning 0; 1 copies the path's nodes into `out`. With the
/// setting off, the closest point on a navmesh triangle (`fn_006cdb40`) is
/// appended after `location`. Returns 1 or 2 (or the path manager's
/// result).
pub fn path_builder_build_path_to_valid_nav_mesh_triangle(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    location: u32,
    out: u32,
    flag: bool,
    edges: u32,
) -> i32 {
    with_frame(e, 0x180, |e, f| {
        if setting_bool(e, SETTING_RAY_CAST_011D7404) {
            match e.call(FIND_EDGES, &[location, 10, edges]).i32() {
                0 => 2,
                1 => {
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006c_f1b0,
                        crate::pathing::pathbuilder::location_array_add(
                            e,
                            crate::word_as(out),
                            crate::word_as(location)
                        )
                    );
                    1
                }
                2 => {
                    if on_tasklet_thread(e) {
                        let manager = call_u32(e, PATH_MANAGER_INSTANCE, &[]);
                        let req = request(e, this);
                        return e
                            .call(
                                PATH_MANAGER_GET_RAY_CAST_PATH_TO_NAV_MESH,
                                &[manager, req, edges, location, out, u32::from(flag)],
                            )
                            .i32();
                    }
                    let ray_request = f.at(-0x7c);
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006c_b3a0,
                        crate::pathing::builder_segments::ray_cast_request_new(
                            e,
                            crate::word_as(ray_request)
                        )
                    );
                    engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x006d_cce0,
                        crate::pathing::location::assign(
                            e,
                            crate::word_as(ray_request + 0x30),
                            crate::word_as(location)
                        )
                    );
                    let ray_request_ptr = Ptr::<RayCastPathRequest>::new(ray_request);
                    e.set(ray_request_ptr, RayCastPathRequest::eType, u32::from(!flag));
                    let req = request(e, this);
                    e.set(
                        ray_request_ptr,
                        RayCastPathRequest::pInitialPathRequest,
                        req,
                    );
                    engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x006c_f8a0,
                        crate::pathing::path_arrays::copy_path_points(
                            e,
                            crate::word_as(edges),
                            crate::word_as(ray_request + 0x58)
                        )
                    );
                    let path = f.at(-0x12c);
                    let _: u32 = typed_call!(
                        crate::pathing::FAMILY,
                        0x006c_b480,
                        crate::pathing::builder_accessors::ray_cast_path_new(
                            e,
                            crate::word_as(path)
                        )
                    )
                    .into_ret()
                    .u32();
                    let search = f.at(-0x114);
                    engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x006e_61a0,
                        crate::pathing::raycast::construct(e, crate::word_as(search))
                    );
                    let mut result = e
                        .call(RAY_CAST_SEARCH_BUILD_PATH, &[search, ray_request, path])
                        .i32();
                    while result == 0 {
                        result = e
                            .call(RAY_CAST_SEARCH_BUILD_PATH, &[search, ray_request, path])
                            .i32();
                    }
                    let built = if result == 1 {
                        engine_core::typed_call!(
                            crate::pathing::FAMILY,
                            0x006c_f940,
                            crate::pathing::path_arrays::copy_locations(
                                e,
                                crate::word_as(path + 8),
                                crate::word_as(out)
                            )
                        );
                        1
                    } else {
                        2
                    };
                    engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x006e_62b0,
                        crate::pathing::raycast::destruct(e, crate::word_as(search))
                    );
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006c_b4a0,
                        crate::pathing::builder_accessors::ray_cast_path_drop(
                            e,
                            crate::word_as(path)
                        )
                    );
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006c_b410,
                        crate::pathing::builder_accessors::ray_cast_request_drop(
                            e,
                            crate::word_as(ray_request)
                        )
                    );
                    built
                }
                _ => 2,
            }
        } else {
            let closest = f.at(-0x154);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006d_cbb0,
                crate::pathing::location::new(e, crate::word_as(closest))
            );
            let found = e.with_stack(PATHING_LOCATION_SIZE, |e, argument| {
                engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_cc40,
                    crate::pathing::location::copy(
                        e,
                        crate::word_as(argument.addr()),
                        crate::word_as(location)
                    )
                );
                e.call(0x006c_db40, &args![this, argument.addr(), closest, flag])
                    .bool()
            });
            let result = if found {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_f1b0,
                    crate::pathing::pathbuilder::location_array_add(
                        e,
                        crate::word_as(out),
                        crate::word_as(location)
                    )
                );
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_f1b0,
                    crate::pathing::pathbuilder::location_array_add(
                        e,
                        crate::word_as(out),
                        crate::word_as(closest)
                    )
                );
                1
            } else {
                2
            };
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_f7e0,
                crate::forms::fields::write_save_game_vtable(e, crate::word_as(closest))
            );
            result
        }
    })
}

/// The door step after a segment's nodes (`fn_006cb950`): a door virtual
/// node `last` passes its door to the last current node
/// (`PathingNode::SetTeleportDoor`); otherwise when the next virtual node
/// is in the same worldspace (non-null), its location is appended and the
/// last current node gets the door flag (`fn_006cc5a0`).
fn link_segment_end(e: &mut Engine, solution: u32, last: u32) {
    let node = virtual_node(e, solution, last);
    if typed_call!(
        crate::pathing::FAMILY,
        0x006c_a0c0,
        crate::pathing::builder_nodes::virtual_node_is_door(e, crate::word_as(node))
    )
    .into_ret()
    .bool()
    {
        let door = call_u32(e, VIRTUAL_NODE_DOOR, &[node]);
        let current = call_u32(e, SOLUTION_LAST_CURRENT_NODE, &[solution]);
        typed_call!(
            crate::pathing::FAMILY,
            0x006c_c560,
            crate::pathing::builder_path::set_teleport_door(
                e,
                crate::word_as(current),
                crate::word_as(door)
            )
        );
        return;
    }
    let location = node_location(e, node);
    if call_u32(e, WORD_AT_1C, &[location]) == 0 {
        return;
    }
    if call_u32(e, SOLUTION_VIRTUAL_NODE_COUNT, &[solution]) <= last.wrapping_add(1) {
        return;
    }
    let next = virtual_node(e, solution, last.wrapping_add(1));
    let next_location = node_location(e, next);
    let next_space = call_u32(e, WORD_AT_1C, &[next_location]);
    let location = node_location(e, node);
    if next_space != call_u32(e, WORD_AT_1C, &[location]) {
        return;
    }
    let next = virtual_node(e, solution, last.wrapping_add(1));
    let next_location = node_location(e, next);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0069_f920,
        crate::pathing::pov_search_misc::append_node(
            e,
            crate::word_as(solution),
            crate::word_as(next_location),
            crate::word_as(POINT_011F426C)
        )
    );
    let current = call_u32(e, SOLUTION_LAST_CURRENT_NODE, &[solution]);
    typed_call!(
        crate::pathing::FAMILY,
        0x006c_c5a0,
        crate::pathing::builder_path::set_door_flag(
            e,
            crate::word_as(current),
            crate::word_as(true)
        )
    );
}

/// Appends every location of `locations`, in order, as a current node.
fn add_location_nodes(e: &mut Engine, solution: u32, locations: u32) {
    let mut index = 0u32;
    while index < array_size(e, locations) {
        let location = call_u32(e, LOCATION_ELEMENT, &[locations, index]);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0069_f920,
            crate::pathing::pov_search_misc::append_node(
                e,
                crate::word_as(solution),
                crate::word_as(location),
                crate::word_as(POINT_011F426C)
            )
        );
        index += 1;
    }
}

/// The four arrays of `fn_006cb950`, destroyed in the game's order.
#[derive(Clone, Copy)]
struct SegmentArrays {
    start_edges: u32,
    start_locations: u32,
    end_edges: u32,
    end_locations: u32,
}

/// The planar distance from edge 0 of `edges` to virtual node `index`
/// (`00589850`), or 0 when `edges` is empty.
fn edge_gap(
    e: &mut Engine,
    solution: u32,
    edges: u32,
    index: u32,
    f: Frame,
    slots: [i32; 3],
) -> f32 {
    if call_bool(e, ARRAY_IS_EMPTY, &[edges]) {
        return 0.0;
    }
    let edge = typed_call!(
        crate::pathing::FAMILY,
        0x006c_ee10,
        crate::pathing::builder_arrays::edge_element(e, crate::word_as(edges), crate::word_as(0))
    )
    .into_ret()
    .u32();
    copy_point(e, f.at(slots[0]), edge + 0xc);
    let node = virtual_node(e, solution, index);
    let location = node_location(e, node);
    let point = location_point(e, location, f.at(slots[1]));
    let offset = call_u32(e, POINT3_SUBTRACT, &[f.at(slots[0]), f.at(slots[2]), point]);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0058_9850,
        crate::pathing::point::length_2d(e, crate::word_as(offset))
    )
}

// Typed from 006cb950
/// Builds the current nodes of a navmesh segment from virtual node `first`
/// to `last`: the start locations (`fn_006caa40`) and end locations
/// (`fn_006cac90`); with a short span (shorter than the end gaps times a
/// factor, or a failed end that is closer than the short-span limit) a
/// straight ray-cast path is tried first. Otherwise the start locations,
/// the navmesh path (`fn_006cc5e0`) and the end locations (reversed) are
/// appended, with a pulled end point (`fn_006cb6a0`) when the end failed;
/// a navmesh path that fails with 2 retries the straight path when the
/// span is short and the radius setting (`011d6ef0`) is above the actor
/// radius and the line of sight is blocked. Returns whether the solution
/// is complete.
pub fn fn_006cb950(e: &mut Engine, this: Ptr<PathBuilder>, first: u32, last: u32) -> bool {
    with_frame(e, 0x160, |e, f| {
        let arrays = SegmentArrays {
            start_edges: f.at(-0x44),
            start_locations: f.at(-0x54),
            end_edges: f.at(-0x64),
            end_locations: f.at(-0x2c),
        };
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_f200,
            crate::pathing::pathbuilder::edge_array_new(e, crate::word_as(arrays.start_edges))
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006c_f180,
            crate::pathing::pathbuilder::location_array_new(
                e,
                crate::word_as(arrays.start_locations)
            )
        );
        let start_result = typed_call!(
            crate::pathing::FAMILY,
            0x006c_aa40,
            crate::pathing::pathbuilder_rest::fn_006caa40(
                e,
                crate::word_as(this),
                crate::word_as(first as i32),
                crate::word_as(arrays.start_locations),
                crate::word_as(arrays.start_edges)
            )
        )
        .into_ret()
        .i32();
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_f200,
            crate::pathing::pathbuilder::edge_array_new(e, crate::word_as(arrays.end_edges))
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006c_f180,
            crate::pathing::pathbuilder::location_array_new(
                e,
                crate::word_as(arrays.end_locations)
            )
        );
        let end_result = typed_call!(
            crate::pathing::FAMILY,
            0x006c_ac90,
            crate::pathing::pathbuilder_rest::fn_006cac90(
                e,
                crate::word_as(this),
                crate::word_as(last as i32),
                crate::word_as(arrays.end_locations),
                crate::word_as(arrays.end_edges)
            )
        )
        .into_ret()
        .i32();
        if start_result == 0 || end_result == 0 {
            arrays.destroy(e);
            return false;
        }
        let sol = solution(e, this);
        let req = request(e, this);
        let start_gap = edge_gap(e, sol, arrays.start_edges, first, f, [-0x74, -0xf8, -0x104]);
        let end_gap = edge_gap(e, sol, arrays.end_edges, last, f, [-0x80, -0x110, -0x11c]);
        let node = virtual_node(e, sol, last);
        let location = node_location(e, node);
        let end_point = location_point(e, location, f.at(-0x134));
        let node = virtual_node(e, sol, first);
        let location = node_location(e, node);
        let start_point = location_point(e, location, f.at(-0x128));
        let offset = call_u32(e, POINT3_SUBTRACT, &[start_point, f.at(-0x140), end_point]);
        let span = f64::from(engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0058_9850,
            crate::pathing::point::length_2d(e, crate::word_as(offset))
        ));
        let mut straight = false;
        let limit = ((x87_step(f64::from(start_gap)) + f64::from(end_gap))
            * e.global::<f64>(GAP_FACTOR_01011590))
        .value();
        if span < limit {
            straight = true;
        }
        if (start_result == 2 || end_result == 2) && span < e.global::<f64>(SHORT_SPAN_01028338) {
            straight = true;
        }
        if straight {
            let path = f.at(-0x94);
            typed_call!(
                crate::pathing::FAMILY,
                0x006c_f180,
                crate::pathing::pathbuilder::location_array_new(e, crate::word_as(path))
            );
            let node = virtual_node(e, sol, last);
            let goal = node_location(e, node);
            let node = virtual_node(e, sol, first);
            let start = node_location(e, node);
            match typed_call!(
                crate::pathing::FAMILY,
                0x006c_b4c0,
                crate::pathing::builder_segments::build_straight_path_using_ray_casts(
                    e,
                    crate::word_as(this),
                    crate::word_as(start),
                    crate::word_as(goal),
                    crate::word_as(path)
                )
            )
            .into_ret()
            .i32()
            {
                0 => {
                    engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x006a_bfc0,
                        crate::pathing::search::location_array_drop(e, crate::word_as(path))
                    );
                    arrays.destroy(e);
                    return false;
                }
                1 => {
                    add_location_nodes(e, sol, path);
                    link_segment_end(e, sol, last);
                    engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x006a_bfc0,
                        crate::pathing::search::location_array_drop(e, crate::word_as(path))
                    );
                    arrays.destroy(e);
                    return true;
                }
                _ => {
                    engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x006a_bfc0,
                        crate::pathing::search::location_array_drop(e, crate::word_as(path))
                    );
                }
            }
        }
        if start_result == 2 {
            arrays.destroy(e);
            return false;
        }
        if end_result == 2 {
            if call_bool(e, ARRAY_IS_EMPTY, &[arrays.end_edges]) {
                arrays.destroy(e);
                return false;
            }
            if !typed_call!(
                crate::pathing::FAMILY,
                0x006c_b6a0,
                crate::pathing::builder_segments::pull_end_onto_edge(
                    e,
                    crate::word_as(this),
                    crate::word_as(last),
                    crate::word_as(arrays.end_edges),
                    crate::word_as(arrays.end_locations)
                )
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_9fa0,
                    crate::pathing::builder_accessors::set_incomplete(
                        e,
                        crate::word_as(sol),
                        crate::word_as(1u8)
                    )
                );
            }
            let edge = typed_call!(
                crate::pathing::FAMILY,
                0x006c_edf0,
                crate::pathing::builder_arrays::first_edge(e, crate::word_as(arrays.end_edges))
            )
            .into_ret()
            .u32();
            let triangle = u32::from(e.mem.u16(edge + 4));
            let edge = typed_call!(
                crate::pathing::FAMILY,
                0x006c_edf0,
                crate::pathing::builder_arrays::first_edge(e, crate::word_as(arrays.end_edges))
            )
            .into_ret()
            .u32();
            let info = e.mem.u32(edge);
            let edge = typed_call!(
                crate::pathing::FAMILY,
                0x006c_edf0,
                crate::pathing::builder_arrays::first_edge(e, crate::word_as(arrays.end_edges))
            )
            .into_ret()
            .u32();
            let local = f.at(-0xc4);
            e.call(
                LOCATION_CONSTRUCT_FROM_MESH_POINT,
                &[local, edge + 0xc, info, triangle],
            );
            typed_call!(
                crate::pathing::FAMILY,
                0x006c_f1b0,
                crate::pathing::pathbuilder::location_array_add(
                    e,
                    crate::word_as(arrays.end_locations),
                    crate::word_as(local)
                )
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_f7e0,
                crate::forms::fields::write_save_game_vtable(e, crate::word_as(local))
            );
        }
        let mut index = 0u32;
        while index < array_size(e, arrays.start_locations).wrapping_sub(1) {
            let location = call_u32(e, LOCATION_ELEMENT, &[arrays.start_locations, index]);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0069_f920,
                crate::pathing::pov_search_misc::append_node(
                    e,
                    crate::word_as(sol),
                    crate::word_as(location),
                    crate::word_as(POINT_011F426C)
                )
            );
            index += 1;
        }
        let end_location = typed_call!(
            crate::pathing::FAMILY,
            0x006c_edd0,
            crate::pathing::builder_arrays::last_location(e, crate::word_as(arrays.end_locations))
        )
        .into_ret()
        .u32();
        let start_location = typed_call!(
            crate::pathing::FAMILY,
            0x006c_edd0,
            crate::pathing::builder_arrays::last_location(
                e,
                crate::word_as(arrays.start_locations)
            )
        )
        .into_ret()
        .u32();
        match typed_call!(
            crate::pathing::FAMILY,
            0x006c_c5e0,
            crate::pathing::pathbuilder_rest::fn_006cc5e0(
                e,
                crate::word_as(this),
                crate::word_as(start_location),
                crate::word_as(end_location),
                crate::word_as(first),
                crate::word_as(last)
            )
        )
        .into_ret()
        .i32()
        {
            0 => {
                if !call_bool(e, ARRAY_IS_EMPTY, &[arrays.end_locations]) {
                    let mut index = (array_size(e, arrays.end_locations) as i32).wrapping_sub(1);
                    while index >= 0 {
                        let location =
                            call_u32(e, LOCATION_ELEMENT, &[arrays.end_locations, index as u32]);
                        engine_core::typed_call!(
                            crate::pathing::FAMILY,
                            0x0069_f920,
                            crate::pathing::pov_search_misc::append_node(
                                e,
                                crate::word_as(sol),
                                crate::word_as(location),
                                crate::word_as(POINT_011F426C)
                            )
                        );
                        index -= 1;
                    }
                }
                link_segment_end(e, sol, last);
                let complete = !call_bool(e, SOLUTION_INCOMPLETE, &[sol]);
                arrays.destroy(e);
                complete
            }
            1 => {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_9fa0,
                    crate::pathing::builder_accessors::set_incomplete(
                        e,
                        crate::word_as(sol),
                        crate::word_as(1u8)
                    )
                );
                arrays.destroy(e);
                false
            }
            2 => {
                if span < e.global::<f64>(SHORT_SPAN_01028338) {
                    let radius = engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x0069_ef80,
                        crate::pathing::search::request_radius(e, crate::word_as(req))
                    );
                    let setting = call_u32(e, SETTING_FLOAT_ADDRESS, &[SETTING_RADIUS_011D6EF0]);
                    if f64::from(e.mem.f32(setting)) > radius {
                        let node = virtual_node(e, sol, last);
                        let goal = node_location(e, node);
                        let node = virtual_node(e, sol, first);
                        let start = node_location(e, node);
                        if call_bool(e, CHECK_LINE_OF_SIGHT, &[start, goal, 0, 0]) {
                            arrays.destroy(e);
                            return false;
                        }
                        let path = f.at(-0xdc);
                        typed_call!(
                            crate::pathing::FAMILY,
                            0x006c_f180,
                            crate::pathing::pathbuilder::location_array_new(
                                e,
                                crate::word_as(path)
                            )
                        );
                        let node = virtual_node(e, sol, last);
                        let goal = node_location(e, node);
                        let node = virtual_node(e, sol, first);
                        let start = node_location(e, node);
                        if typed_call!(
                            crate::pathing::FAMILY,
                            0x006c_b4c0,
                            crate::pathing::builder_segments::build_straight_path_using_ray_casts(
                                e,
                                crate::word_as(this),
                                crate::word_as(start),
                                crate::word_as(goal),
                                crate::word_as(path)
                            )
                        )
                        .into_ret()
                        .i32()
                            != 1
                        {
                            engine_core::typed_call!(
                                crate::pathing::FAMILY,
                                0x006a_bfc0,
                                crate::pathing::search::location_array_drop(
                                    e,
                                    crate::word_as(path)
                                )
                            );
                            arrays.destroy(e);
                            return false;
                        }
                        typed_call!(
                            crate::pathing::FAMILY,
                            0x006c_9fa0,
                            crate::pathing::builder_accessors::set_incomplete(
                                e,
                                crate::word_as(sol),
                                crate::word_as(0u8)
                            )
                        );
                        add_location_nodes(e, sol, path);
                        let complete = !call_bool(e, SOLUTION_INCOMPLETE, &[sol]);
                        engine_core::typed_call!(
                            crate::pathing::FAMILY,
                            0x006a_bfc0,
                            crate::pathing::search::location_array_drop(e, crate::word_as(path))
                        );
                        arrays.destroy(e);
                        return complete;
                    }
                }
                arrays.destroy(e);
                false
            }
            _ => {
                arrays.destroy(e);
                false
            }
        }
    })
}

/// The per-attempt locals of `fn_006cc5e0`, destroyed in the game's order.
#[derive(Clone, Copy)]
struct AttemptLocals {
    path_triangles: u32,
    extra_triangles: u32,
    start_copy: u32,
    goal_copy: u32,
}

/// Removes current nodes until there are `count` again (`006c9350`).
fn trim_current_nodes(e: &mut Engine, solution: u32, count: u32) {
    while call_u32(e, SOLUTION_CURRENT_NODE_COUNT, &[solution]) != count {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_9350,
            crate::pathing::pathbuilder::remove_last_current_node(e, crate::word_as(solution))
        );
    }
}

/// Collects the navmeshes of the virtual nodes into `DetailedPathMeshes`
/// and their infos into `DetailedPathInfos` (the start of `fn_006cc5e0`).
fn collect_path_meshes(e: &mut Engine, this: Ptr<PathBuilder>, solution: u32, f: Frame) {
    let infos = this.addr() + 0x14;
    let meshes = this.addr() + 0x24;
    let mut index = 0u32;
    while index < call_u32(e, SOLUTION_VIRTUAL_NODE_COUNT, &[solution]) {
        let holder = f.at(-0x2c);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, crate::word_as(holder))
        );
        let node = virtual_node(e, solution, index);
        let location = node_location(e, node);
        if call_bool(e, LOCATION_GET_NAVMESH, &[location, holder]) {
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_f850,
                crate::extra_data::arrays::navmesh_array_add(
                    e,
                    crate::word_as(meshes),
                    crate::word_as(holder)
                )
            );
            let navmesh = call_u32(e, NI_POINTER_GET, &[holder]);
            let info = call_u32(e, NAVMESH_GET_INFO, &[navmesh]);
            e.mem.set_u32(f.at(-0x140), info);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x007c_b2e0,
                crate::ai::components::hitdata_update_array_reserve_slot(
                    e,
                    crate::word_as(infos),
                    crate::word_as(f.at(-0x140))
                )
            );
        }
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fa40,
            crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(holder))
        );
        index += 1;
    }
}

/// The second attempt of `fn_006cc5e0` first adds the nearby navmeshes
/// (`006d91d0`) that are not in `DetailedPathMeshes` yet.
fn add_nearby_meshes(e: &mut Engine, this: Ptr<PathBuilder>, f: Frame) {
    let infos = this.addr() + 0x14;
    let meshes = this.addr() + 0x24;
    let list = f.at(-0xb4);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f800,
        crate::extra_data::arrays::navmesh_array_new(e, crate::word_as(list))
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_91d0,
        crate::pathing::pathfind_solvers_c::fill_navmesh_list(e, crate::word_as(list))
    );
    let mut index = 0u32;
    while index < array_size(e, list) {
        let item = call_u32(e, WORD_ELEMENT, &[list, index]);
        if engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0071_9b20,
            crate::dispatch::refs::array_find(
                e,
                crate::word_as(meshes),
                crate::word_as(item),
                crate::word_as(0),
                crate::word_as(HOLDER_EQUALS_0042FF10)
            )
        ) == -1
        {
            let item = call_u32(e, WORD_ELEMENT, &[list, index]);
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_f850,
                crate::extra_data::arrays::navmesh_array_add(
                    e,
                    crate::word_as(meshes),
                    crate::word_as(item)
                )
            );
            let item = call_u32(e, WORD_ELEMENT, &[list, index]);
            let navmesh = call_u32(e, NI_POINTER_GET, &[item]);
            let info = call_u32(e, NAVMESH_GET_INFO, &[navmesh]);
            e.mem.set_u32(f.at(-0x144), info);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x007c_b2e0,
                crate::ai::components::hitdata_update_array_reserve_slot(
                    e,
                    crate::word_as(infos),
                    crate::word_as(f.at(-0x144))
                )
            );
        }
        index += 1;
    }
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f830,
        crate::extra_data::arrays::navmesh_array_drop(e, crate::word_as(list))
    );
}

/// Where `reaches_goal_node` takes its point from: a location, or a node
/// whose location it fetches after the goal's.
#[derive(Clone, Copy)]
enum PointSource {
    Location(u32),
    Node(u32),
}

/// Whether the point of `source` is within reach of the virtual node
/// `goal_node` (`fn_006cc5e0`'s goal test).
fn reaches_goal_node(
    e: &mut Engine,
    request: u32,
    goal_node: u32,
    source: PointSource,
    goal_out: u32,
    point_out: u32,
    offset: u32,
) -> bool {
    let location = node_location(e, goal_node);
    let goal_point = location_point(e, location, goal_out);
    let point_location = match source {
        PointSource::Location(location) => location,
        PointSource::Node(node) => node_location(e, node),
    };
    let point = location_point(e, point_location, point_out);
    call_u32(e, POINT3_SUBTRACT, &[point, offset, goal_point]);
    let reach = node_reach(e, request, goal_node);
    within_reach(e, reach, offset)
}

// Typed from 006cc5e0
/// Builds the navmesh part of a segment between the locations `start` and
/// `goal` (virtual nodes `first` to `last`). With the direct-line setting
/// (`011d73d8`) on, no avoid nodes and the request bytes +0x99 and +0xA2
/// clear, a free straight line (`fn_006cd1f0`) ends it (0). Otherwise the
/// navmeshes of the path are collected and up to the request's word +0xA8
/// (clamped to 1..10) attempts are made: the navmesh search
/// (`fn_006cd670`; on failure the end of the triangles found becomes the
/// goal, when it reaches the goal node or later attempts allow it), then
/// the smoothing (`fn_006cd8a0`). Returns 1 when the solution was marked
/// incomplete, 0 when not, 2 on failure.
pub fn fn_006cc5e0(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    start: u32,
    goal: u32,
    first: u32,
    last: u32,
) -> i32 {
    with_frame(e, 0x1b0, |e, f| {
        let req = request(e, this);
        let sol = solution(e, this);
        if setting_bool(e, SETTING_DIRECT_LINE_011D73D8)
            && call_u32(e, REQUEST_AVOID_NODE_ARRAY, &[req]) == 0
            && !call_bool(e, REQUEST_BYTE_99, &[req])
            && !call_bool(e, REQUEST_BYTE_A2, &[req])
            && typed_call!(
                crate::pathing::FAMILY,
                0x006c_d1f0,
                crate::pathing::builder_detail::direct_line(
                    e,
                    crate::word_as(this),
                    crate::word_as(start),
                    crate::word_as(goal)
                )
            )
            .into_ret()
            .bool()
        {
            return 0;
        }
        let search_triangles = f.at(-0x20);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_f9a0,
            crate::pathing::pathbuilder::search_link_array_new(
                e,
                crate::word_as(search_triangles),
                crate::word_as(0x20),
                crate::word_as(0)
            )
        );
        let mut incomplete = false;
        let tries = f.at(-0x24);
        let value = call_u32(e, REQUEST_WORD_A8, &[req]);
        e.mem.set_u32(tries, value);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_7ba0,
            crate::forms::actor_forms::initialize_3(
                e,
                crate::word_as(tries),
                crate::word_as(1),
                crate::word_as(10)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0084_54f0,
            crate::dispatch::refs::array_clear(
                e,
                crate::word_as(this.addr() + 0x14),
                crate::word_as(0)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_f9c0,
            crate::extra_data::arrays::navmesh_array_clear(
                e,
                crate::word_as(this.addr() + 0x24),
                crate::word_as(0)
            )
        );
        collect_path_meshes(e, this, sol, f);
        let locals = AttemptLocals {
            path_triangles: f.at(-0xa0),
            extra_triangles: f.at(-0x68),
            start_copy: f.at(-0x58),
            goal_copy: f.at(-0x90),
        };
        let mut attempt = 0i32;
        while attempt < e.mem.i32(tries) {
            if attempt == 1 {
                add_nearby_meshes(e, this, f);
            }
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006c_f9d0,
                crate::pathing::pathbuilder::search_node_array_new(
                    e,
                    crate::word_as(locals.path_triangles),
                    crate::word_as(0x20),
                    crate::word_as(0)
                )
            );
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006c_f9a0,
                crate::pathing::pathbuilder::search_link_array_new(
                    e,
                    crate::word_as(locals.extra_triangles),
                    crate::word_as(0x20),
                    crate::word_as(0)
                )
            );
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006d_cc40,
                crate::pathing::location::copy(
                    e,
                    crate::word_as(locals.start_copy),
                    crate::word_as(start)
                )
            );
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006d_cc40,
                crate::pathing::location::copy(
                    e,
                    crate::word_as(locals.goal_copy),
                    crate::word_as(goal)
                )
            );
            if !typed_call!(
                crate::pathing::FAMILY,
                0x006c_d670,
                crate::pathing::builder_detail::run_navmesh_search(
                    e,
                    crate::word_as(this),
                    crate::word_as(start),
                    crate::word_as(goal),
                    crate::word_as(search_triangles),
                    crate::word_as(locals.path_triangles),
                    crate::word_as(locals.extra_triangles),
                    crate::word_as(first),
                    crate::word_as(last)
                )
            )
            .into_ret()
            .bool()
            {
                if call_bool(e, ARRAY_IS_EMPTY, &[locals.path_triangles]) && attempt >= 1 {
                    locals.destroy(e);
                    engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x006a_bdc0,
                        crate::pathing::array_destructors::search_link_array_drop(
                            e,
                            crate::word_as(search_triangles)
                        )
                    );
                    return 2;
                }
                if call_bool(e, ARRAY_IS_EMPTY, &[locals.path_triangles]) {
                    locals.destroy(e);
                    attempt += 1;
                    continue;
                }
                let handle = call_u32(e, LAST_TRIANGLE_HANDLE, &[locals.path_triangles]);
                let triangle = u32::from(e.mem.u16(handle + 4));
                let navmesh = e.mem.u32(handle);
                let info = call_u32(e, NAVMESH_GET_INFO, &[navmesh]);
                let center = call_u32(e, TRIANGLE_HANDLE_CENTER, &[handle, f.at(-0x154)]);
                let reached_end = f.at(-0xe4);
                e.call(
                    LOCATION_CONSTRUCT_FROM_MESH_POINT,
                    &[reached_end, center, info, triangle],
                );
                if call_u32(e, WORD_AT_1C, &[sol]) == last {
                    let goal_node = virtual_node(e, sol, last);
                    if reaches_goal_node(
                        e,
                        req,
                        goal_node,
                        PointSource::Location(reached_end),
                        f.at(-0x16c),
                        f.at(-0x160),
                        f.at(-0xf8),
                    ) {
                        if !call_bool(e, REQUEST_BYTE_9B, &[req]) {
                            engine_core::typed_call!(
                                crate::forms::FAMILY,
                                0x004f_f7e0,
                                crate::forms::fields::write_save_game_vtable(
                                    e,
                                    crate::word_as(reached_end)
                                )
                            );
                            locals.destroy(e);
                            engine_core::typed_call!(
                                crate::pathing::FAMILY,
                                0x006a_bdc0,
                                crate::pathing::array_destructors::search_link_array_drop(
                                    e,
                                    crate::word_as(search_triangles)
                                )
                            );
                            return 2;
                        }
                        if !typed_call!(
                            crate::pathing::FAMILY,
                            0x006c_a0c0,
                            crate::pathing::builder_nodes::virtual_node_is_door(
                                e,
                                crate::word_as(goal_node)
                            )
                        )
                        .into_ret()
                        .bool()
                        {
                            incomplete = true;
                            typed_call!(
                                crate::pathing::FAMILY,
                                0x006c_9fa0,
                                crate::pathing::builder_accessors::set_incomplete(
                                    e,
                                    crate::word_as(sol),
                                    crate::word_as(1u8)
                                )
                            );
                        }
                    } else if attempt == 0 {
                        engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x004f_f7e0,
                            crate::forms::fields::write_save_game_vtable(
                                e,
                                crate::word_as(reached_end)
                            )
                        );
                        locals.destroy(e);
                        attempt += 1;
                        continue;
                    } else {
                        incomplete = true;
                        typed_call!(
                            crate::pathing::FAMILY,
                            0x006c_9fa0,
                            crate::pathing::builder_accessors::set_incomplete(
                                e,
                                crate::word_as(sol),
                                crate::word_as(1u8)
                            )
                        );
                    }
                } else {
                    incomplete = true;
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006c_9fa0,
                        crate::pathing::builder_accessors::set_incomplete(
                            e,
                            crate::word_as(sol),
                            crate::word_as(1u8)
                        )
                    );
                }
                if !call_bool(e, REQUEST_BYTE_9B, &[req]) {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004f_f7e0,
                        crate::forms::fields::write_save_game_vtable(
                            e,
                            crate::word_as(reached_end)
                        )
                    );
                    locals.destroy(e);
                    engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x006a_bdc0,
                        crate::pathing::array_destructors::search_link_array_drop(
                            e,
                            crate::word_as(search_triangles)
                        )
                    );
                    return 2;
                }
                engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_cce0,
                    crate::pathing::location::assign(
                        e,
                        crate::word_as(locals.goal_copy),
                        crate::word_as(reached_end)
                    )
                );
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004f_f7e0,
                    crate::forms::fields::write_save_game_vtable(e, crate::word_as(reached_end))
                );
            }
            let node_count = call_u32(e, SOLUTION_CURRENT_NODE_COUNT, &[sol]);
            if typed_call!(
                crate::pathing::FAMILY,
                0x006c_d8a0,
                crate::pathing::builder_detail::smooth(
                    e,
                    crate::word_as(this),
                    crate::word_as(locals.start_copy),
                    crate::word_as(locals.goal_copy),
                    crate::word_as(search_triangles),
                    crate::word_as(locals.path_triangles),
                    crate::word_as(locals.extra_triangles)
                )
            )
            .into_ret()
            .bool()
            {
                locals.destroy(e);
                break;
            }
            let tries_now = e.mem.i32(tries);
            if attempt == tries_now.wrapping_sub(1)
                && typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_d1d0,
                    crate::pathing::builder_run::request_byte_0xa3(e, crate::word_as(req))
                )
                .into_ret()
                .bool()
            {
                incomplete = true;
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_9fa0,
                    crate::pathing::builder_accessors::set_incomplete(
                        e,
                        crate::word_as(sol),
                        crate::word_as(1u8)
                    )
                );
                let mut index = 0u32;
                while index < array_size(e, locals.path_triangles) {
                    let handle =
                        call_u32(e, TRIANGLE_HANDLE_ELEMENT, &[locals.path_triangles, index]);
                    let navmesh = e.mem.u32(handle);
                    let info = call_u32(e, NAVMESH_GET_INFO, &[navmesh]);
                    let handle =
                        call_u32(e, TRIANGLE_HANDLE_ELEMENT, &[locals.path_triangles, index]);
                    let center = call_u32(e, TRIANGLE_HANDLE_CENTER, &[handle, f.at(-0x180)]);
                    let local = f.at(-0x124);
                    engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x006d_cf20,
                        crate::pathing::location::new_in(
                            e,
                            crate::word_as(local),
                            crate::word_as(center),
                            crate::word_as(info)
                        )
                    );
                    engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x0069_f920,
                        crate::pathing::pov_search_misc::append_node(
                            e,
                            crate::word_as(sol),
                            crate::word_as(local),
                            crate::word_as(POINT_011F426C)
                        )
                    );
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004f_f7e0,
                        crate::forms::fields::write_save_game_vtable(e, crate::word_as(local))
                    );
                    index += 1;
                }
                locals.destroy(e);
                break;
            }
            let current = call_u32(e, SOLUTION_LAST_CURRENT_NODE, &[sol]);
            if current != 0 && call_u32(e, WORD_AT_1C, &[sol]) == last {
                let goal_node = virtual_node(e, sol, last);
                if reaches_goal_node(
                    e,
                    req,
                    goal_node,
                    PointSource::Node(current),
                    f.at(-0x198),
                    f.at(-0x18c),
                    f.at(-0x13c),
                ) {
                    locals.destroy(e);
                    break;
                }
            }
            if !call_bool(e, ARRAY_IS_EMPTY, &[search_triangles])
                && attempt != e.mem.i32(tries).wrapping_sub(1)
            {
                if attempt < e.mem.i32(tries).wrapping_sub(1) {
                    trim_current_nodes(e, sol, node_count);
                }
                locals.destroy(e);
                attempt += 1;
                continue;
            }
            if current != 0 {
                // The game also sets its incomplete flag here; both exits
                // below return a constant, so nothing reads it.
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_9fa0,
                    crate::pathing::builder_accessors::set_incomplete(
                        e,
                        crate::word_as(sol),
                        crate::word_as(1u8)
                    )
                );
                if call_bool(e, REQUEST_BYTE_9B, &[req]) {
                    locals.destroy(e);
                    engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x006a_bdc0,
                        crate::pathing::array_destructors::search_link_array_drop(
                            e,
                            crate::word_as(search_triangles)
                        )
                    );
                    return 1;
                }
                trim_current_nodes(e, sol, node_count);
            }
            locals.destroy(e);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_bdc0,
                crate::pathing::array_destructors::search_link_array_drop(
                    e,
                    crate::word_as(search_triangles)
                )
            );
            return 2;
        }
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_bdc0,
            crate::pathing::array_destructors::search_link_array_drop(
                e,
                crate::word_as(search_triangles)
            )
        );
        i32::from(incomplete)
    })
}

/// The edge point of `fn_006cde50` and `fn_006ce2d0`: both edge vertices
/// times the edge weight plus the triangle centre times the centre weight,
/// written to `result`. Returns `result`.
#[allow(clippy::too_many_arguments)]
fn edge_point(
    e: &mut Engine,
    navmesh_holder: u32,
    triangle: u32,
    edge: u32,
    f: Frame,
    vertices: [i32; 2],
    center: i32,
    temporaries: [i32; 3],
    result: u32,
) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, f.at(vertices[0]))
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, f.at(vertices[1]))
    );
    let navmesh = call_u32(e, NI_POINTER_GET, &[navmesh_holder]);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0068_f0c0,
        crate::pathing::navmesh::edge_points(
            e,
            crate::word_as(navmesh),
            crate::word_as(triangle),
            crate::word_as(edge),
            crate::word_as(f.at(vertices[0])),
            crate::word_as(f.at(vertices[1]))
        )
    );
    let navmesh = call_u32(e, NI_POINTER_GET, &[navmesh_holder]);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0055_8220,
        crate::pathing::navmesh::center(
            e,
            crate::word_as(navmesh),
            crate::word_as(f.at(center)),
            crate::word_as(triangle)
        )
    );
    let center_weight = float_constant_bits(e, CENTER_WEIGHT_0101E2BC);
    let scaled_center = call_u32(
        e,
        POINT3_TIMES_SCALAR,
        &[f.at(center), f.at(temporaries[0]), center_weight],
    );
    let edge_weight = float_constant_bits(e, EDGE_WEIGHT_0104E2B8);
    let sum = call_u32(
        e,
        POINT3_ADD,
        &[f.at(vertices[0]), f.at(temporaries[1]), f.at(vertices[1])],
    );
    let scaled_sum = call_u32(
        e,
        POINT3_TIMES_SCALAR,
        &[sum, f.at(temporaries[2]), edge_weight],
    );
    call_u32(e, POINT3_ADD, &[scaled_sum, result, scaled_center])
}

/// Finds the edge of the navmesh in `holder` within twice the distance from
/// the point of the node `reference` to the info's point (`info + 0x10`),
/// as `fn_006cde50` and `fn_006ce2d0` start (the node's location is fetched
/// for each use, as the code does).
#[allow(clippy::too_many_arguments)]
fn find_near_edge(
    e: &mut Engine,
    holder: u32,
    info: u32,
    reference: u32,
    f: Frame,
    slots: [i32; 4],
    flag: u32,
) -> bool {
    let location = node_location(e, reference);
    let point = location_point(e, location, f.at(slots[0]));
    let offset = call_u32(e, POINT3_SUBTRACT, &[point, f.at(slots[1]), info + 0x10]);
    let distance = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0045_7990,
        crate::pathing::point::length(e, crate::word_as(offset))
    );
    e.mem.set_f32(f.at(-0x1c), distance);
    e.mem.set_u16(f.at(-0x14), 0xffff);
    e.mem.set_i32(f.at(-0x18), -1);
    let doubled = e.mem.f32(f.at(-0x1c)) + e.mem.f32(f.at(-0x1c));
    e.mem.set_f32(f.at(slots[3]), doubled);
    let doubled_bits = x87_quiet_bits(e.mem.u32(f.at(slots[3])));
    let location = node_location(e, reference);
    let point = location_point(e, location, f.at(slots[2]));
    let navmesh = call_u32(e, NI_POINTER_GET, &[holder]);
    call_bool(
        e,
        NAVMESH_FIND_EDGE,
        &[navmesh, point, doubled_bits, f.at(-0x14), f.at(-0x18), flag],
    )
}

/// The portal-triangle search of `fn_006cde50` and `fn_006ce2d0`: among the
/// portal triangles of the navmesh in `holder` towards `info` (skipping
/// flag-0x10 triangles for large actors), the one whose centre is closer
/// to `reference` (`REQUEST_ORIGIN` or `REQUEST_DESTINATION`) than the
/// starting distance. As in the game, the starting distance is never
/// lowered (the code stores it into the candidate instead), so the last
/// such triangle wins. Returns the chosen element word, or 0xFFFF.
#[allow(clippy::too_many_arguments)]
fn closest_portal_triangle(
    e: &mut Engine,
    request: u32,
    holder: u32,
    portals: u32,
    reference: u32,
    f: Frame,
    slots: [i32; 4],
) -> u32 {
    let mut best = 0xffffu32;
    let start = float_constant_bits(e, START_DISTANCE_01016970);
    e.mem.set_u32(f.at(slots[3]), start);
    let mut index = 0u32;
    while index < array_size(e, portals) {
        let slot = call_u32(e, WORD_ELEMENT, &[portals, index]);
        let triangle = u32::from(e.mem.u16(slot));
        let navmesh = call_u32(e, NI_POINTER_GET, &[holder]);
        let shape = call_u32(e, NAVMESH_GET_TRIANGLE, &[navmesh, triangle]);
        if engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0069_ef80,
            crate::pathing::search::request_radius(e, crate::word_as(request))
        ) > e.global::<f64>(LARGE_RADIUS_0106C948)
            && call_bool(e, TRIANGLE_HAS_FLAG_0X10, &[shape])
        {
            index += 1;
            continue;
        }
        let slot = call_u32(e, WORD_ELEMENT, &[portals, index]);
        let triangle = u32::from(e.mem.u16(slot));
        let navmesh = call_u32(e, NI_POINTER_GET, &[holder]);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0055_8220,
            crate::pathing::navmesh::center(
                e,
                crate::word_as(navmesh),
                crate::word_as(f.at(slots[0])),
                crate::word_as(triangle)
            )
        );
        let location = call_u32(e, reference, &[request]);
        let point = location_point(e, location, f.at(slots[1]));
        let offset = call_u32(e, POINT3_SUBTRACT, &[f.at(slots[0]), f.at(slots[2]), point]);
        let distance = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(offset))
        );
        if e.mem.f32(f.at(slots[3])) > distance {
            best = word_element(e, portals, index);
        }
        index += 1;
    }
    best
}

// Typed from 006cde50
/// Finds the location where the path enters the navmesh of virtual node
/// `node` coming from `previous` and stores it in `out`: for a node with
/// bit 1, the edge point (`edge_point`) of the edge near `previous`
/// (`00697010` with flag 1); otherwise the centre of the portal triangle
/// towards `previous`'s navmesh info that `closest_portal_triangle` picks
/// (measured from the request's origin). False when the node's navmesh
/// does not load or nothing is found.
pub fn fn_006cde50(
    e: &mut Engine,
    this: Ptr<PathBuilder>,
    previous: u32,
    node: u32,
    out: u32,
) -> bool {
    with_frame(e, 0x160, |e, f| {
        let location = node_location(e, node);
        e.call(LOCATION_RESOLVE, &[location]);
        let holder = f.at(-0x10);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, crate::word_as(holder))
        );
        let location = node_location(e, node);
        let info = call_u32(e, LOCATION_GET_BEST_NAVMESH_INFO, &[location]);
        if !call_bool(e, NAVMESH_INFO_LOAD_HOLDER, &[info, holder]) {
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(holder))
            );
            return false;
        }
        if typed_call!(
            crate::pathing::FAMILY,
            0x006c_ac70,
            crate::pathing::builder_segments::node_has_flag_2(e, crate::word_as(node))
        )
        .into_ret()
        .bool()
        {
            let location = node_location(e, node);
            let info = call_u32(e, LOCATION_GET_BEST_NAVMESH_INFO, &[location]);
            let found = find_near_edge(
                e,
                holder,
                info,
                previous,
                f,
                [-0x84, -0x90, -0x9c, -0x150],
                1,
            );
            if !found {
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_fa40,
                    crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(holder))
                );
                return false;
            }
            let triangle = u32::from(e.mem.u16(f.at(-0x14)));
            let edge = e.mem.u32(f.at(-0x18));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x40)));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x34)));
            let navmesh = call_u32(e, NI_POINTER_GET, &[holder]);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0068_f0c0,
                crate::pathing::navmesh::edge_points(
                    e,
                    crate::word_as(navmesh),
                    crate::word_as(triangle),
                    crate::word_as(edge),
                    crate::word_as(f.at(-0x40)),
                    crate::word_as(f.at(-0x34))
                )
            );
            let navmesh = call_u32(e, NI_POINTER_GET, &[holder]);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0055_8220,
                crate::pathing::navmesh::center(
                    e,
                    crate::word_as(navmesh),
                    crate::word_as(f.at(-0x28)),
                    crate::word_as(triangle)
                )
            );
            let navmesh = call_u32(e, NI_POINTER_GET, &[holder]);
            let info = call_u32(e, NAVMESH_GET_INFO, &[navmesh]);
            let center_weight = float_constant_bits(e, CENTER_WEIGHT_0101E2BC);
            let scaled_center = call_u32(
                e,
                POINT3_TIMES_SCALAR,
                &[f.at(-0x28), f.at(-0xe8), center_weight],
            );
            let edge_weight = float_constant_bits(e, EDGE_WEIGHT_0104E2B8);
            let sum = call_u32(e, POINT3_ADD, &[f.at(-0x40), f.at(-0xd0), f.at(-0x34)]);
            let scaled_sum = call_u32(e, POINT3_TIMES_SCALAR, &[sum, f.at(-0xdc), edge_weight]);
            let point = call_u32(e, POINT3_ADD, &[scaled_sum, f.at(-0xf4), scaled_center]);
            let local = f.at(-0xc4);
            let made = call_u32(
                e,
                LOCATION_CONSTRUCT_FROM_MESH_POINT,
                &[local, point, info, triangle],
            );
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006d_cce0,
                crate::pathing::location::assign(e, crate::word_as(out), crate::word_as(made))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_f7e0,
                crate::forms::fields::write_save_game_vtable(e, crate::word_as(local))
            );
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(holder))
            );
            return true;
        }
        let portals = f.at(-0x58);
        let heap = scrap_heap(e, this);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_fb20,
            crate::pathing::pathbuilder::int_scrap_array_new(
                e,
                crate::word_as(portals),
                crate::word_as(0),
                crate::word_as(0),
                crate::word_as(heap)
            )
        );
        let previous_location = node_location(e, previous);
        let previous_info = call_u32(e, LOCATION_GET_BEST_NAVMESH_INFO, &[previous_location]);
        let navmesh = call_u32(e, NI_POINTER_GET, &[holder]);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0069_7590,
            crate::pathing::navmesh_util_query::nav_mesh_find_portal_triangles(
                e,
                crate::word_as(navmesh),
                crate::word_as(previous_info),
                crate::word_as(portals)
            )
        );
        let req = request(e, this);
        let best = closest_portal_triangle(
            e,
            req,
            holder,
            portals,
            REQUEST_ORIGIN,
            f,
            [-0x74, -0x104, -0x110, -0x44],
        );
        if best == 0xffff {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006c_fbc0,
                crate::pathing::pathbuilder::int_scrap_array_dtor(e, crate::word_as(portals))
            );
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(holder))
            );
            return false;
        }
        let triangle = best & 0xffff;
        let location = node_location(e, node);
        let info = call_u32(e, LOCATION_GET_BEST_NAVMESH_INFO, &[location]);
        let navmesh = call_u32(e, NI_POINTER_GET, &[holder]);
        let center = call_u32(e, NAVMESH_GET_CENTER, &[navmesh, f.at(-0x144), triangle]);
        let local = f.at(-0x138);
        let made = call_u32(
            e,
            LOCATION_CONSTRUCT_FROM_MESH_POINT,
            &[local, center, info, triangle],
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_cce0,
            crate::pathing::location::assign(e, crate::word_as(out), crate::word_as(made))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(local))
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_fbc0,
            crate::pathing::pathbuilder::int_scrap_array_dtor(e, crate::word_as(portals))
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fa40,
            crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(holder))
        );
        true
    })
}

/// Lifts the height of `point` to the ground height (`0045cbc0` on the
/// navmesh's cell, `0059bb30`) when it is below ground plus the offset.
fn lift_to_ground(e: &mut Engine, holder: u32, point: u32, height_slot: u32) {
    let navmesh = call_u32(e, NI_POINTER_GET, &[holder]);
    let cell = call_u32(e, NAVMESH_CELL, &[navmesh]);
    let tes = e.global::<u32>(TES_POINTER);
    let ground = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_cbc0,
        crate::game_update::tes_settings::water_height(
            e,
            crate::word_as(tes),
            crate::word_as(point),
            crate::word_as(cell)
        )
    );
    e.mem.set_f32(height_slot, ground);
    let limit = f64::from(e.mem.f32(height_slot)) + e.global::<f64>(GROUND_OFFSET_0104F2F0);
    if f64::from(e.mem.f32(point + 8)) < limit {
        let bits = x87_quiet_bits(e.mem.u32(height_slot));
        e.mem.set_u32(point + 8, bits);
    }
}

// Typed from 006ce2d0
/// Finds the location where the path leaves the navmesh of virtual node
/// `node` towards `next` and stores it in `out`: for a node with bit 1,
/// the edge point of the edge near `next` (`00697010` with flag 0);
/// otherwise the centre of the portal triangle towards `next`'s navmesh
/// info picked by `closest_portal_triangle` (measured from the request's
/// destination). Either point is lifted to the ground height when below
/// it. False when the node's navmesh does not load or nothing is found.
pub fn fn_006ce2d0(e: &mut Engine, this: Ptr<PathBuilder>, node: u32, next: u32, out: u32) -> bool {
    with_frame(e, 0x168, |e, f| {
        let location = node_location(e, node);
        e.call(LOCATION_RESOLVE, &[location]);
        let holder = f.at(-0x10);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, crate::word_as(holder))
        );
        let location = node_location(e, node);
        let info = call_u32(e, LOCATION_GET_BEST_NAVMESH_INFO, &[location]);
        if !call_bool(e, NAVMESH_INFO_LOAD_HOLDER, &[info, holder]) {
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(holder))
            );
            return false;
        }
        if typed_call!(
            crate::pathing::FAMILY,
            0x006c_ac70,
            crate::pathing::builder_segments::node_has_flag_2(e, crate::word_as(node))
        )
        .into_ret()
        .bool()
        {
            let location = node_location(e, node);
            let info = call_u32(e, LOCATION_GET_BEST_NAVMESH_INFO, &[location]);
            let found = find_near_edge(e, holder, info, next, f, [-0xa4, -0xb0, -0xbc, -0x158], 0);
            if !found {
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_fa40,
                    crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(holder))
                );
                return false;
            }
            let triangle = u32::from(e.mem.u16(f.at(-0x14)));
            let edge = e.mem.u32(f.at(-0x18));
            let point = edge_point(
                e,
                holder,
                triangle,
                edge,
                f,
                [-0x4c, -0x34],
                -0x28,
                [-0xe0, -0xc8, -0xd4],
                f.at(-0x40),
            );
            lift_to_ground(e, holder, point, f.at(-0x50));
            let triangle = u32::from(e.mem.u16(f.at(-0x14)));
            let navmesh = call_u32(e, NI_POINTER_GET, &[holder]);
            let info = call_u32(e, NAVMESH_GET_INFO, &[navmesh]);
            let local = f.at(-0x108);
            let made = call_u32(
                e,
                LOCATION_CONSTRUCT_FROM_MESH_POINT,
                &[local, f.at(-0x40), info, triangle],
            );
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006d_cce0,
                crate::pathing::location::assign(e, crate::word_as(out), crate::word_as(made))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_f7e0,
                crate::forms::fields::write_save_game_vtable(e, crate::word_as(local))
            );
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(holder))
            );
            return true;
        }
        let portals = f.at(-0x68);
        let heap = scrap_heap(e, this);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_fb20,
            crate::pathing::pathbuilder::int_scrap_array_new(
                e,
                crate::word_as(portals),
                crate::word_as(0),
                crate::word_as(0),
                crate::word_as(heap)
            )
        );
        let next_location = node_location(e, next);
        let next_info = call_u32(e, LOCATION_GET_BEST_NAVMESH_INFO, &[next_location]);
        let navmesh = call_u32(e, NI_POINTER_GET, &[holder]);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0069_7590,
            crate::pathing::navmesh_util_query::nav_mesh_find_portal_triangles(
                e,
                crate::word_as(navmesh),
                crate::word_as(next_info),
                crate::word_as(portals)
            )
        );
        let req = request(e, this);
        let best = closest_portal_triangle(
            e,
            req,
            holder,
            portals,
            REQUEST_DESTINATION,
            f,
            [-0x84, -0x118, -0x124, -0x54],
        );
        if best == 0xffff {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006c_fbc0,
                crate::pathing::pathbuilder::int_scrap_array_dtor(e, crate::word_as(portals))
            );
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(holder))
            );
            return false;
        }
        let triangle = best & 0xffff;
        let navmesh = call_u32(e, NI_POINTER_GET, &[holder]);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0055_8220,
            crate::pathing::navmesh::center(
                e,
                crate::word_as(navmesh),
                crate::word_as(f.at(-0x90)),
                crate::word_as(triangle)
            )
        );
        lift_to_ground(e, holder, f.at(-0x90), f.at(-0x94));
        let location = node_location(e, node);
        let info = call_u32(e, LOCATION_GET_BEST_NAVMESH_INFO, &[location]);
        let local = f.at(-0x14c);
        let made = call_u32(
            e,
            LOCATION_CONSTRUCT_FROM_MESH_POINT,
            &[local, f.at(-0x90), info, triangle],
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_cce0,
            crate::pathing::location::assign(e, crate::word_as(out), crate::word_as(made))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(local))
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_fbc0,
            crate::pathing::pathbuilder::int_scrap_array_dtor(e, crate::word_as(portals))
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fa40,
            crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(holder))
        );
        true
    })
}

impl Frame {
    /// The address of the local at `EBP + offset`.
    fn at(self, offset: i32) -> u32 {
        self.0.wrapping_add(offset as u32)
    }
}

impl AttemptLocals {
    fn destroy(self, e: &mut Engine) {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(self.goal_copy))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(self.start_copy))
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_bdc0,
            crate::pathing::array_destructors::search_link_array_drop(
                e,
                crate::word_as(self.extra_triangles)
            )
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_bc30,
            crate::pathing::max_cost::simple_array_dtor(e, crate::word_as(self.path_triangles))
        );
    }
}

impl SegmentArrays {
    fn destroy(self, e: &mut Engine) {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_bfc0,
            crate::pathing::search::location_array_drop(e, crate::word_as(self.end_locations))
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_f230,
            crate::pathing::pathbuilder::edge_array_dtor(e, crate::word_as(self.end_edges))
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_bfc0,
            crate::pathing::search::location_array_drop(e, crate::word_as(self.start_locations))
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_f230,
            crate::pathing::pathbuilder::edge_array_dtor(e, crate::word_as(self.start_edges))
        );
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006c_a0e0, fn_006ca0e0(Ptr<PathBuilder>, u32, i32) -> bool),
        entry!(0x006c_a500, fn_006ca500(Ptr<PathBuilder>, u32) -> bool),
        entry!(0x006c_a850, fn_006ca850(Ptr<PathBuilder>, u32) -> bool),
        entry!(
            0x006c_aa40,
            fn_006caa40(Ptr<PathBuilder>, i32, u32, u32) -> i32
        ),
        entry!(
            0x006c_ac90,
            fn_006cac90(Ptr<PathBuilder>, i32, u32, u32) -> i32
        ),
        entry!(
            0x006c_b050,
            path_builder_build_path_to_valid_nav_mesh_triangle(
                Ptr<PathBuilder>,
                u32,
                u32,
                bool,
                u32,
            ) -> i32
        ),
        entry!(0x006c_b950, fn_006cb950(Ptr<PathBuilder>, u32, u32) -> bool),
        entry!(
            0x006c_c5e0,
            fn_006cc5e0(Ptr<PathBuilder>, u32, u32, u32, u32) -> i32
        ),
        entry!(
            0x006c_de50,
            fn_006cde50(Ptr<PathBuilder>, u32, u32, u32) -> bool
        ),
        entry!(
            0x006c_e2d0,
            fn_006ce2d0(Ptr<PathBuilder>, u32, u32, u32) -> bool
        ),
    ]
}
