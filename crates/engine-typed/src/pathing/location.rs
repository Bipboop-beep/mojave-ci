//! Pathing locations: a point with the navmesh triangle and the cell or world space it is in.

use super::layout::{
    NavMesh, NavMeshInfo, PathingLocation, SimpleArray, VirtualPathingNode, PATHING_LOCATION_VTABLE,
};
use super::navmesh::NO_TRIANGLE;
use super::{copy_point, double_global, float_global, FAMILY, FLOAT_MAX};
use crate::culling::layout::NiPoint3;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `00450ff0`: a cell test the resolving functions ask for.
const CELL_IS_KIND: u32 = 0x0045_0ff0;
/// `NavMeshInfo` helpers: `0068f320` (flag `0x10`), `006286d0` (the bounds pointer).
const INFO_IS_DISABLED: u32 = 0x0068_f320;
/// `NavMeshBounds::OffsetToPoint(out, position)`.
const BOUNDS_CONTAIN: u32 = 0x0069_bea0;
const BOUNDS_OFFSET_TO: u32 = 0x0069_c070;
const POINTER_EQUAL: u32 = 0x009a_3830;
/// Scrap-heap array vtable and the thread's scrap heap getter.
const SCRAP_ARRAY_VTABLE: u32 = 0x0106_c968;
const THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;
/// The run-time type descriptors of the load's dynamic casts.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_CELL: u32 = 0x0118_3fb4;
const TYPE_WORLD_SPACE: u32 = 0x0118_3fd0;
/// `TES` singleton pointer (`011dea10`) and the player character pointer (`011dea3c`).
const TES_SINGLETON: u32 = 0x011d_ea10;
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
/// Strings and formats of `PrintDebugText`.
const TEXT_NONE: u32 = 0x0101_a6c0;
const FORMAT_CELL: u32 = 0x0106_ce4c;
const FORMAT_WORLD_CELL_NAMED: u32 = 0x0106_ce28;
const FORMAT_WORLD_CELL: u32 = 0x0106_ce08;
const FORMAT_TRIANGLE: u32 = 0x0106_cdec;
const FORMAT_NAV_MESH: u32 = 0x0106_cdd8;
/// The virtual slot of `TESForm` that returns the name `PrintDebugText` shows (byte offset), and
/// the virtual slot of `TESObjectREFR` that returns the position's address.
const SLOT_NAME: u32 = 0x130;
const SLOT_POSITION: u32 = 0x1f4;
/// The doubles the resolving functions read: `0.0` (`01012060`), `16384.0` (`0106cd60`), `25.0`
/// (`0104f2f0`), `180.0` (`0104ed58`), `-64.0` (`0106b9f0`); the floats `0.1f` (`0101e2bc`) and
/// `0.9f` (`0101777e8`).
const ZERO: u32 = 0x0101_2060;
const FAR_DISTANCE: u32 = 0x0106_cd60;
const GROUND_MARGIN: u32 = 0x0104_f2f0;
const MAX_HEIGHT_ABOVE: u32 = 0x0104_ed58;
const MIN_HEIGHT_BELOW: u32 = 0x0106_b9f0;
const CENTER_WEIGHT: u32 = 0x0101_e2bc;
const EDGE_WEIGHT: u32 = 0x0101_77e8;
/// The cell key of a location in no exterior cell.
const NO_CELL_KEY: u32 = 0xdead_dead;
/// "Not found" from the array search, and the index of a candidate that was not found.
const NOT_FOUND: u32 = u32::MAX;

/// The low byte of a word (a byte the exe stores from a register).
#[allow(clippy::cast_possible_truncation)]
#[inline(always)]
fn low_byte(word: u32) -> u8 {
    word as u8
}

/// The vtable and `ReturnThis` on the point, as each constructor starts.
fn construct_base(e: &mut Engine, this: Ptr<PathingLocation>) {
    e.set(this, PathingLocation::vtable, PATHING_LOCATION_VTABLE);
    let point = this.at(PathingLocation::point);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
}

/// Every field after the vtable copied as words.
fn copy_fields(e: &mut Engine, this: Ptr<PathingLocation>, other: Ptr<PathingLocation>) {
    copy_point(
        e,
        other.at(PathingLocation::point),
        this.at(PathingLocation::point),
    );
    for f in [
        PathingLocation::info,
        PathingLocation::unknown_14,
        PathingLocation::cell,
        PathingLocation::world_space,
        PathingLocation::cell_key,
    ] {
        let w = e.get(other, f);
        e.set(this, f, w);
    }
    let t = e.get(other, PathingLocation::triangle);
    e.set(this, PathingLocation::triangle, t);
    let flags = e.get(other, PathingLocation::flags);
    e.set(this, PathingLocation::flags, flags);
}

// Typed from 00441110
/// `PathingLocation::GetWorldspace` (`thiscall(location)`).
pub fn world_space(e: &mut Engine, this: Ptr<PathingLocation>) -> u32 {
    e.get(this, PathingLocation::world_space)
}

// Typed from 006a9520
/// Whether the location's flag 2 is set (`thiscall(location)`).
pub fn is_valid(e: &mut Engine, this: Ptr<PathingLocation>) -> bool {
    e.get(this, PathingLocation::flags) & 2 != 0
}

// Typed from 006dd640
/// `PathingLocation::GetNavMeshAndTriangle` (`thiscall(location, out holder, out triangle)`): false
/// without an info or a triangle, or when the info's mesh doesn't resolve.
pub fn mesh_and_triangle(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    out_mesh: Ptr,
    out_triangle: Ptr,
) -> bool {
    let info = e.get(this, PathingLocation::info);
    if info == 0 {
        return false;
    }
    if e.get(this, PathingLocation::triangle) == NO_TRIANGLE {
        return false;
    }
    let info = Ptr::<NavMeshInfo>::new(e.get(this, PathingLocation::info));
    if !typed_call!(
        FAMILY,
        0x0069_ad00,
        super::navmesh::resolve(e, info, out_mesh)
    ) {
        return false;
    }
    let t = e.get(this, PathingLocation::triangle);
    e.mem.set_u16(out_triangle.addr(), t);
    true
}

// Typed from 006dd610
/// `PathingLocation::GetNavMesh` (`thiscall(location, out holder)`).
pub fn mesh(e: &mut Engine, this: Ptr<PathingLocation>, out: Ptr) -> bool {
    let info = e.get(this, PathingLocation::info);
    if info == 0 {
        return false;
    }
    typed_call!(
        FAMILY,
        0x0069_ad00,
        super::navmesh::resolve(e, Ptr::new(info), out)
    )
}

// Typed from 006dd6a0
/// `PathingLocation::HasValidTriangle` (`thiscall(location)`): an info whose mesh is loaded, and a
/// triangle.
pub fn has_triangle(e: &mut Engine, this: Ptr<PathingLocation>) -> bool {
    let info = e.get(this, PathingLocation::info);
    if info == 0 {
        return false;
    }
    if !typed_call!(
        FAMILY,
        0x0069_dfb0,
        super::navmesh::is_loaded(e, Ptr::new(info))
    ) {
        return false;
    }
    e.get(this, PathingLocation::triangle) != NO_TRIANGLE
}

// Typed from 006dd4f0
/// `PathingLocation::GetCell` (`thiscall(location)`): the cell, else the world space's cell at the
/// key (`00587630`), else null.
pub fn cell(e: &mut Engine, this: Ptr<PathingLocation>) -> u32 {
    let c = e.get(this, PathingLocation::cell);
    if c != 0 {
        return c;
    }
    let w = e.get(this, PathingLocation::world_space);
    if w != 0 {
        let key = e.get(this, PathingLocation::cell_key);
        let c = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_7630,
            crate::cell_refs::world_terrain::get_cell_from_key(
                e,
                crate::word_as(w),
                crate::word_as(key)
            )
        ))
        .u32();
        if c != 0 {
            return c;
        }
    }
    0
}

// Typed from 006dcbb0
/// `PathingLocation::PathingLocation` (`thiscall(location)`): the point at `FLT_MAX` in each axis, no
/// info, cell, world space or triangle.
pub fn new(e: &mut Engine, this: Ptr<PathingLocation>) -> Ptr<PathingLocation> {
    construct_base(e, this);
    let point = this.at(PathingLocation::point);
    for f in [NiPoint3::x, NiPoint3::y, NiPoint3::z] {
        let v = float_global(e, FLOAT_MAX);
        e.set(point, f, v);
    }
    e.set(this, PathingLocation::cell, 0);
    e.set(this, PathingLocation::world_space, 0);
    e.set(this, PathingLocation::triangle, NO_TRIANGLE);
    e.set(this, PathingLocation::cell_key, NO_CELL_KEY);
    e.set(this, PathingLocation::info, 0);
    e.set(this, PathingLocation::unknown_14, 0);
    e.set(this, PathingLocation::flags, 0);
    this
}

// Typed from 006dcee0
/// `PathingLocation::PathingLocation(point, cell, world space)` (`thiscall`): set by `006dd280`.
pub fn new_at(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    point: u32,
    cell: u32,
    world_space: u32,
) -> Ptr<PathingLocation> {
    construct_base(e, this);
    typed_call!(
        FAMILY,
        0x006d_d280,
        setup_data(e, this, point, cell, world_space)
    );
    this
}

// Typed from 006dcf20
/// `PathingLocation::PathingLocation(point, info)` (`thiscall`): the point copied, the info, its
/// world space ([`parent_world_space`]) and cell key, or its interior cell (`006b77b0`);
/// chosen-by-position flag set, no triangle.
pub fn new_in(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    point: Ptr<NiPoint3>,
    info: Ptr<NavMeshInfo>,
) -> Ptr<PathingLocation> {
    construct_base(e, this);
    copy_point(e, point, this.at(PathingLocation::point));
    e.set(this, PathingLocation::flags, 0);
    e.set(this, PathingLocation::info, info.addr());
    e.set(this, PathingLocation::unknown_14, 0);
    let w = typed_call!(
        FAMILY,
        0x0069_0800,
        super::navmesh::parent_world_space(e, info)
    );
    e.set(this, PathingLocation::world_space, w);
    if e.get(this, PathingLocation::world_space) != 0 {
        e.set(this, PathingLocation::cell, 0);
        let key = e.get(info, NavMeshInfo::cell_key);
        e.set(this, PathingLocation::cell_key, key);
    } else {
        let c = typed_call!(
            FAMILY,
            0x006b_77b0,
            super::navmesh_info_map::cast_cell(e, info.cast())
        );
        e.set(this, PathingLocation::cell, c);
        e.set(this, PathingLocation::cell_key, NO_CELL_KEY);
    }
    typed_call!(FAMILY, 0x006d_cfe0, set_chosen_by_position(e, this, 1));
    e.set(this, PathingLocation::triangle, NO_TRIANGLE);
    this
}

// Typed from 006dcc40
/// `PathingLocation`'s copy constructor (`thiscall(location, other)`).
pub fn copy(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    other: Ptr<PathingLocation>,
) -> Ptr<PathingLocation> {
    construct_base(e, this);
    copy_fields(e, this, other);
    this
}

// Typed from 006dcce0
/// `PathingLocation::operator=` (`thiscall(location, other)`).
pub fn assign(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    other: Ptr<PathingLocation>,
) -> Ptr<PathingLocation> {
    copy_fields(e, this, other);
    this
}

// Typed from 006d5320
/// `WORLD_LOCATION::WORLD_LOCATION` (`thiscall(this)`): `ReturnThis` on the point at +4.
pub fn world_location_new(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(4))
    );
    this
}

// Typed from 006f4cd0
pub fn virtual_node_new(e: &mut Engine, node: Ptr<VirtualPathingNode>) -> Ptr<VirtualPathingNode> {
    typed_call!(
        FAMILY,
        0x006d_cbb0,
        new(e, node.at(VirtualPathingNode::location))
    );
    e.set(node, VirtualPathingNode::flags, 0);
    e.set(node, VirtualPathingNode::door, 0);
    node
}

// Typed from 006f4d00
pub fn virtual_node_from_location(
    e: &mut Engine,
    node: Ptr<VirtualPathingNode>,
    source: Ptr<PathingLocation>,
) -> Ptr<VirtualPathingNode> {
    let loc = node.at(VirtualPathingNode::location);
    typed_call!(FAMILY, 0x006d_cbb0, new(e, loc));
    typed_call!(FAMILY, 0x006d_cce0, assign(e, loc, source));
    e.set(node, VirtualPathingNode::door, 0);
    e.set(node, VirtualPathingNode::flags, 2);
    if e.call(0x006d_d6f0, &args![loc, 0]).bool() {
        let flags = e.get(node, VirtualPathingNode::flags);
        e.set(node, VirtualPathingNode::flags, flags | 1);
    }
    node
}

// ---------------------------------------------------------------------------
// Batch 23: the constructors from a reference, cell, world space or world
// location, the setters, the resolvers, the debug text, validity, save/load
// and the scrap-array constructor
// ---------------------------------------------------------------------------

/// The address of the location's position (`Location`, a `NiPoint3` at +4).
fn position(this: Ptr<PathingLocation>) -> Ptr<NiPoint3> {
    this.at(PathingLocation::point)
}

/// `BSSimpleArray::GetSize` (the word at `+8`).
fn array_count(e: &mut Engine, array: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

/// The pointer stored at `index` of the candidate list (its `operator[]` is `006a7ad0`).
fn array_pointer(e: &mut Engine, array: u32, index: u32) -> u32 {
    let element = typed_call!(
        FAMILY,
        0x006a_7ad0,
        super::search::element(e, Ptr::new(array), index)
    );
    e.mem.u32(element)
}

/// The same for the arrays inside a navmesh info and the ones the functions build on their stack
/// (`00877a30`).
fn stack_array_pointer(e: &mut Engine, array: u32, index: u32) -> u32 {
    let element = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, array, index)
    );
    e.mem.u32(element)
}

/// A `NiPointer<NavMesh>` the game keeps on its stack for the duration of `body`.
fn with_mesh_pointer<R>(e: &mut Engine, body: impl FnOnce(&mut Engine, Ptr) -> R) -> R {
    e.with_stack(4, |e, slot| {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, slot.addr())
        );
        let result = body(e, slot);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fa40,
            crate::extra_data::arrays::navmesh_ptr_drop(e, slot.addr())
        );
        result
    })
}

/// The mesh in the `NiPointer` at `slot` (`00559450`).
fn pointed_mesh(e: &mut Engine, slot: Ptr) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

/// The triangle of `point` in the mesh held by `slot` (`00696a50`).
fn find_triangle(e: &mut Engine, slot: Ptr, point: Ptr<NiPoint3>, arg: u32) -> u16 {
    let mesh = pointed_mesh(e, slot);
    typed_call!(
        FAMILY,
        0x0069_6a50,
        super::navmesh::triangle_for(e, Ptr::<NavMesh>::new(mesh), point, arg)
    )
}

fn find_pointer(e: &mut Engine, array: u32, slot: Ptr) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0071_9b20,
        crate::dispatch::refs::array_find(e, Ptr::new(array), slot.addr(), 0, POINTER_EQUAL)
    ) as u32
}

/// `ArrayAdd(array, &value)` with the value on the stack.
fn add_pointer(e: &mut Engine, array: u32, value: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        typed_call!(
            crate::ai::FAMILY,
            0x007c_b2e0,
            crate::ai::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(array),
                crate::word_as(slot.addr())
            )
        );
    })
}

fn add_pointer_from_slot(e: &mut Engine, array: u32, slot: Ptr) {
    typed_call!(
        crate::ai::FAMILY,
        0x007c_b2e0,
        crate::ai::components::hitdata_update_array_reserve_slot(
            e,
            crate::word_as(array),
            crate::word_as(slot)
        )
    );
}

/// Sets the navmesh info, no candidate list, the info's worldspace (or, if it has none, its cell)
/// and the key; then flag 1 (`006dcfe0(1)`).
fn adopt_info(e: &mut Engine, this: Ptr<PathingLocation>, info: u32) {
    e.set(this, PathingLocation::info, info);
    e.set(this, PathingLocation::unknown_14, 0);
    adopt_info_cell(e, this, info);
}

fn adopt_info_cell(e: &mut Engine, this: Ptr<PathingLocation>, info: u32) {
    let world_space = typed_call!(
        FAMILY,
        0x0069_0800,
        super::navmesh::parent_world_space(e, Ptr::<NavMeshInfo>::new(info))
    );
    e.set(this, PathingLocation::world_space, world_space);
    if world_space == 0 {
        let cell = typed_call!(
            FAMILY,
            0x006b_77b0,
            super::navmesh_info_map::cast_cell(e, Ptr::new(info))
        );
        e.set(this, PathingLocation::cell, cell);
        e.set(this, PathingLocation::cell_key, NO_CELL_KEY);
    } else {
        e.set(this, PathingLocation::cell, 0);
        let key = e.get(Ptr::<NavMeshInfo>::new(info), NavMeshInfo::cell_key);
        e.set(this, PathingLocation::cell_key, key);
    }
    typed_call!(FAMILY, 0x006d_cfe0, set_chosen_by_position(e, this, 1));
}

// Typed from 006dcd70
/// A reference's location in its cell and worldspace. A player without either takes the interior
/// cell or the worldspace of `TES`.
pub fn new_from_reference(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    reference: Ptr,
) -> Ptr<PathingLocation> {
    construct_base(e, this);
    let mut cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, reference.addr())
    );
    let mut world_space = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(reference)
        )
    );
    if cell == 0 && world_space == 0 && reference.addr() == e.global::<u32>(PLAYER_CHARACTER) {
        let tes: u32 = e.global(TES_SINGLETON);
        cell = typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, Ptr::new(tes))
        );
        if cell == 0 {
            let tes = e.global::<u32>(TES_SINGLETON);
            world_space = typed_call!(
                crate::multibound::FAMILY,
                0x004f_d3e0,
                crate::multibound::getters::world_space(e, Ptr::new(tes))
            );
        }
    }
    let point = e.vcall(reference.addr(), SLOT_POSITION, &args![]).u32();
    typed_call!(
        FAMILY,
        0x006d_d280,
        setup_data(e, this, point, cell, world_space)
    );
    this
}

// Typed from 006dce10
/// A given position in a reference's cell and worldspace.
pub fn new_at_reference(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    point: u32,
    reference: Ptr,
) -> Ptr<PathingLocation> {
    construct_base(e, this);
    let world_space = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(reference)
        )
    );
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, reference.addr())
    );
    typed_call!(
        FAMILY,
        0x006d_d280,
        setup_data(e, this, point, cell, world_space)
    );
    this
}

// Typed from 006dce60
/// A given position in a cell.
pub fn new_at_cell(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    point: u32,
    cell: u32,
) -> Ptr<PathingLocation> {
    construct_base(e, this);
    typed_call!(FAMILY, 0x006d_d280, setup_data(e, this, point, cell, 0));
    this
}

// Typed from 006dcea0
/// A given position in a worldspace.
pub fn new_at_world_space(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    point: u32,
    world_space: u32,
) -> Ptr<PathingLocation> {
    construct_base(e, this);
    typed_call!(
        FAMILY,
        0x006d_d280,
        setup_data(e, this, point, 0, world_space)
    );
    this
}

// Typed from 006dcfe0
/// Flag bit 0, the navmesh info was chosen by position, from the low byte of `value`.
pub fn set_chosen_by_position(e: &mut Engine, this: Ptr<PathingLocation>, value: u32) {
    let flags = e.get(this, PathingLocation::flags);
    e.set(this, PathingLocation::flags, flags & 0xfe);
    let cleared = e.get(this, PathingLocation::flags);
    e.set(this, PathingLocation::flags, cleared | low_byte(value));
}

// Typed from 006dd010
/// Like `006dcf20` with the triangle given.
pub fn new_in_triangle(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    point: u32,
    info: u32,
    triangle: u16,
) -> Ptr<PathingLocation> {
    construct_base(e, this);
    copy_point(e, Ptr::<NiPoint3>::new(point), position(this));
    e.set(this, PathingLocation::flags, 0);
    adopt_info(e, this, info);
    e.set(this, PathingLocation::triangle, triangle);
    this
}

// Typed from 006dd0d0
/// Constructs a location at `point` that takes `other`'s navmesh info, worldspace, cell and key if
/// `other`'s navmesh has a triangle for the position; otherwise it is set up from `other`'s cell
/// and worldspace like a plain position.
pub fn new_from_location(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    point: u32,
    other: Ptr<PathingLocation>,
) -> Ptr<PathingLocation> {
    construct_base(e, this);
    copy_point(e, Ptr::<NiPoint3>::new(point), position(this));
    e.set(this, PathingLocation::flags, 0);
    e.set(this, PathingLocation::triangle, NO_TRIANGLE);
    with_mesh_pointer(e, |e, slot| {
        if typed_call!(FAMILY, 0x006d_d610, mesh(e, other, slot)) {
            let triangle = find_triangle(e, slot, Ptr::<NiPoint3>::new(point), 0);
            e.set(this, PathingLocation::triangle, triangle);
            if e.get(this, PathingLocation::triangle) != NO_TRIANGLE {
                let info = e.get(other, PathingLocation::info);
                e.set(this, PathingLocation::info, info);
                e.set(this, PathingLocation::unknown_14, 0);
                for field in [
                    PathingLocation::cell,
                    PathingLocation::world_space,
                    PathingLocation::cell_key,
                ] {
                    let value = e.get(other, field);
                    e.set(this, field, value);
                }
                return;
            }
        }
        let world_space = typed_call!(FAMILY, 0x0044_1110, world_space(e, other));
        let cell = typed_call!(FAMILY, 0x006d_d4f0, cell(e, other));
        typed_call!(
            FAMILY,
            0x006d_d280,
            setup_data(e, this, point, cell, world_space)
        );
    });
    this
}

// Typed from 006dd220
/// The location of a `BGSWorldLocation`, whose first words are its position.
pub fn new_from_world_location(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    world_location: u32,
) -> Ptr<PathingLocation> {
    construct_base(e, this);
    e.with_stack(8, |e, out| {
        e.mem.set_u32(out.addr(), 0);
        e.mem.set_u32(out.addr() + 4, 0);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_7990,
            crate::forms::inventory_updates::bgs_world_location_get_cell_or_world(
                e,
                crate::word_as(world_location),
                crate::word_as(out.addr()),
                crate::word_as(out.addr() + 4)
            )
        );
        let cell = e.mem.u32(out.addr());
        let world_space = e.mem.u32(out.addr() + 4);
        let point = typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, world_location)
        );
        typed_call!(
            FAMILY,
            0x006d_d280,
            setup_data(e, this, point, cell, world_space)
        );
    });
    this
}

// Typed from 006dd280
/// `PathingLocation::SetupData` (Xbox PDB): stores the position and works out where it lies. With
/// a worldspace: the worldspace, its cell key for the position and the potential navmesh infos for
/// that key. Without: the potential navmesh infos of the cell, and the cell itself stored unless
/// `00425fd0` rejects it, in which case the cell's worldspace and the key of its grid coordinates
/// are stored instead. Exactly one potential navmesh info becomes the info (flag 1 set),
/// otherwise the list is kept and the flag cleared. The triangle is cleared.
pub fn setup_data(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    point: u32,
    cell: u32,
    world_space: u32,
) {
    copy_point(e, Ptr::<NiPoint3>::new(point), position(this));
    e.set(this, PathingLocation::flags, 0);
    if world_space != 0 {
        e.set(this, PathingLocation::world_space, world_space);
        let key = typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_7440,
            crate::cell_refs::reference_updates::tes_world_space_get_key_for_world_coord(
                e,
                position(this).cast()
            )
        );
        e.set(this, PathingLocation::cell_key, key);
        e.set(this, PathingLocation::cell, 0);
        let stored_key = e.get(this, PathingLocation::cell_key);
        let stored_world_space = e.get(this, PathingLocation::world_space);
        let list = typed_call!(
            FAMILY,
            0x006d_6f60,
            super::navmesh::potential_info_in_world(e, stored_world_space, stored_key)
        );
        e.set(this, PathingLocation::unknown_14, list);
    } else {
        let list = typed_call!(FAMILY, 0x006d_6f40, super::navmesh::potential_info(e, cell));
        e.set(this, PathingLocation::unknown_14, list);
        if cell != 0
            && !typed_call!(
                crate::game_update::FAMILY,
                0x0042_5fd0,
                crate::game_update::frame::cell_is_interior(e, cell)
            )
        {
            let cell_world_space = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_ddd0,
                crate::cell_refs::cell_members::world_space(e, cell)
            );
            e.set(this, PathingLocation::world_space, cell_world_space);
            let grid_y = typed_call!(
                crate::game_update::FAMILY,
                0x0054_4c60,
                crate::game_update::frame::cell_grid_y(e, cell)
            );
            let grid_x = typed_call!(
                crate::game_update::FAMILY,
                0x0054_4c30,
                crate::game_update::frame::cell_grid_x(e, cell)
            );
            let key = typed_call!(crate::cell_refs::FAMILY, 0x0058_7410, crate::cell_refs::methods::tesworldspace_get_shift(e, crate::word_as(grid_x), crate::word_as(grid_y)); words grid_x, grid_y);
            e.set(this, PathingLocation::cell_key, key);
            e.set(this, PathingLocation::cell, 0);
        } else {
            e.set(this, PathingLocation::cell, cell);
            e.set(this, PathingLocation::world_space, 0);
            e.set(this, PathingLocation::cell_key, NO_CELL_KEY);
        }
    }
    let list = e.get(this, PathingLocation::unknown_14);
    if list != 0 && array_count(e, list) == 1 {
        typed_call!(FAMILY, 0x006d_cfe0, set_chosen_by_position(e, this, 1));
        let list = e.get(this, PathingLocation::unknown_14);
        let only = array_pointer(e, list, 0);
        e.set(this, PathingLocation::info, only);
        e.set(this, PathingLocation::unknown_14, 0);
    } else {
        typed_call!(FAMILY, 0x006d_cfe0, set_chosen_by_position(e, this, 0));
        e.set(this, PathingLocation::info, 0);
    }
    e.set(this, PathingLocation::triangle, NO_TRIANGLE);
}

// Typed from 006dd3e0
/// Puts the location on `info`: its space and key, no candidates and no triangle.
pub fn set_info(e: &mut Engine, this: Ptr<PathingLocation>, info: u32) {
    e.set(this, PathingLocation::unknown_14, 0);
    e.set(this, PathingLocation::info, info);
    adopt_info_cell(e, this, info);
    e.set(this, PathingLocation::triangle, NO_TRIANGLE);
}

// Typed from 006dd460
/// `PathingLocation::SetLocation`: moves the point and forgets the triangle. Crossing into another
/// exterior cell sets everything up again.
pub fn set_location(e: &mut Engine, this: Ptr<PathingLocation>, point: u32) {
    copy_point(e, Ptr::<NiPoint3>::new(point), position(this));
    e.set(this, PathingLocation::triangle, NO_TRIANGLE);
    let world_space = e.get(this, PathingLocation::world_space);
    if world_space != 0 {
        let key = typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_7440,
            crate::cell_refs::reference_updates::tes_world_space_get_key_for_world_coord(
                e,
                position(this).cast()
            )
        );
        if key != e.get(this, PathingLocation::cell_key) {
            let world_space = e.get(this, PathingLocation::world_space);
            typed_call!(
                FAMILY,
                0x006d_d280,
                setup_data(e, this, point, 0, world_space)
            );
        }
    }
}

// Typed from 006dd4d0
/// Sets the triangle.
pub fn set_triangle(e: &mut Engine, this: Ptr<PathingLocation>, triangle: u16) {
    e.set(this, PathingLocation::triangle, triangle);
}

// Typed from 006dd540
/// `PathingLocation::GetBestNavMeshInfo` (Xbox PDB): the navmesh info; else, if there is a
/// candidate list and the flag says the info was chosen by position, the list's first entry; else
/// null.
pub fn best_info(e: &mut Engine, this: Ptr<PathingLocation>) -> u32 {
    let info = e.get(this, PathingLocation::info);
    if info != 0 {
        return info;
    }
    let list = e.get(this, PathingLocation::unknown_14);
    if list == 0 {
        return 0;
    }
    if typed_call!(FAMILY, 0x006d_d5a0, chosen_by_position(e, this)) == 0 {
        return 0;
    }
    let list = e.get(this, PathingLocation::unknown_14);
    array_pointer(e, list, 0)
}

// Typed from 006dd5a0
/// Bit 0 of `uiFlags` (the navmesh info was chosen by position).
pub fn chosen_by_position(e: &mut Engine, this: Ptr<PathingLocation>) -> u32 {
    u32::from(e.get(this, PathingLocation::flags)) & 0x01
}

// Typed from 006dd5c0
/// `PathingLocation::GetNavMeshInfos`: the info, or a copy of the candidates; false without
/// either.
pub fn nav_mesh_infos(e: &mut Engine, this: Ptr<PathingLocation>, out: u32) -> bool {
    if e.get(this, PathingLocation::info) != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x007c_b2e0,
            crate::ai::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(out),
                crate::word_as(this.byte_add(PathingLocation::info.off))
            )
        );
        return true;
    }
    let list = e.get(this, PathingLocation::unknown_14);
    if list != 0 {
        typed_call!(
            FAMILY,
            0x006e_5330,
            super::covered_move::uint_array_copy_to(e, Ptr::new(list), Ptr::new(out))
        );
        return true;
    }
    false
}

// Unregistered: no family entry at 006dd6f0.
/// `PathingLocation::ResolveNavMeshInfo` (Xbox PDB): decides the location's navmesh info (and
/// triangle) from its candidate list; `arg` goes to the triangle search (`00696a50`). False if
/// `006a9520` says to give up, there is nothing to resolve, or the navmesh info is disabled (flag
/// `0x10`).
///
/// With a navmesh info already: only the triangle is searched, if missing. Otherwise, if the cell
/// is the kind `00450ff0` accepts, each candidate whose navmesh loads, is not flagged by
/// `00440da0` and has a triangle for the position is taken; when none is, the closest navmesh and
/// triangle are resolved (`006ddc00`, the position restored afterwards). In every other case the
/// first candidate that is not disabled and has bounds that contain the position is taken, else
/// the one with the closest bounds within 16384 (squared distance); failing both, the candidate
/// without bounds is taken and `006de490` decides the flag.
pub fn resolve_info(e: &mut Engine, this: Ptr<PathingLocation>, arg: u32) -> bool {
    if typed_call!(FAMILY, 0x006a_9520, is_valid(e, this)) {
        return false;
    }
    let info = e.get(this, PathingLocation::info);
    let list = e.get(this, PathingLocation::unknown_14);
    if info == 0 && list == 0 {
        return false;
    }
    if info != 0 {
        if e.call(INFO_IS_DISABLED, &args![info]).bool() {
            return false;
        }
        if e.get(this, PathingLocation::triangle) == NO_TRIANGLE {
            with_mesh_pointer(e, |e, slot| {
                if typed_call!(
                    FAMILY,
                    0x0069_ad00,
                    super::navmesh::resolve(e, Ptr::<NavMeshInfo>::new(info), slot)
                ) {
                    let triangle = find_triangle(e, slot, position(this), arg);
                    e.set(this, PathingLocation::triangle, triangle);
                }
            });
        }
        return true;
    }

    if typed_call!(FAMILY, 0x006d_d4f0, cell(e, this)) != 0 {
        let c = typed_call!(FAMILY, 0x006d_d4f0, cell(e, this));
        if e.call(CELL_IS_KIND, &args![c]).bool() {
            for index in 0..array_count(e, list) {
                let taken = with_mesh_pointer(e, |e, slot| {
                    let candidate = array_pointer(e, list, index);
                    if !typed_call!(
                        FAMILY,
                        0x0069_ad00,
                        super::navmesh::resolve(e, Ptr::<NavMeshInfo>::new(candidate), slot)
                    ) {
                        return false;
                    }
                    let mesh = pointed_mesh(e, slot);
                    if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, mesh)) {
                        return false;
                    }
                    let triangle = find_triangle(e, slot, position(this), arg);
                    if triangle == NO_TRIANGLE {
                        return false;
                    }
                    let chosen = array_pointer(e, list, index);
                    e.set(this, PathingLocation::info, chosen);
                    e.set(this, PathingLocation::unknown_14, 0);
                    e.set(this, PathingLocation::triangle, triangle);
                    typed_call!(FAMILY, 0x006d_cfe0, set_chosen_by_position(e, this, 1));
                    true
                });
                if taken {
                    return true;
                }
            }
            let p = position(this);
            let saved = [
                e.get(p, NiPoint3::x),
                e.get(p, NiPoint3::y),
                e.get(p, NiPoint3::z),
            ];
            let resolved = typed_call!(FAMILY, 0x006d_dc00, resolve_closest(e, this));
            e.set(this, PathingLocation::triangle, NO_TRIANGLE);
            for (i, value) in saved.into_iter().enumerate() {
                e.set(p, [NiPoint3::x, NiPoint3::y, NiPoint3::z][i], value);
            }
            if resolved {
                typed_call!(FAMILY, 0x006d_cfe0, set_chosen_by_position(e, this, 1));
            } else {
                let flag = typed_call!(FAMILY, 0x006d_d5a0, chosen_by_position(e, this));
                typed_call!(FAMILY, 0x006d_cfe0, set_chosen_by_position(e, this, flag));
            }
            return resolved;
        }
    }

    // The first candidate whose bounds contain the position.
    for index in 0..array_count(e, list) {
        let candidate = array_pointer(e, list, index);
        if e.call(INFO_IS_DISABLED, &args![candidate]).bool() {
            continue;
        }
        let bounds = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai::FAMILY,
            0x0062_86d0,
            crate::ai::methods::low_process_get_number_of_items_activated(
                e,
                crate::word_as(candidate)
            )
        ))
        .u32();
        if bounds != 0
            && e.call(BOUNDS_CONTAIN, &args![bounds, position(this)])
                .bool()
        {
            let chosen = array_pointer(e, list, index);
            e.set(this, PathingLocation::info, chosen);
            e.set(this, PathingLocation::unknown_14, 0);
            with_mesh_pointer(e, |e, slot| {
                if typed_call!(
                    FAMILY,
                    0x0069_ad00,
                    super::navmesh::resolve(e, Ptr::<NavMeshInfo>::new(chosen), slot)
                ) {
                    let triangle = find_triangle(e, slot, position(this), arg);
                    e.set(this, PathingLocation::triangle, triangle);
                }
            });
            typed_call!(FAMILY, 0x006d_cfe0, set_chosen_by_position(e, this, 1));
            return true;
        }
    }

    // The closest bounds, and the candidate without bounds.
    let mut without_bounds = NOT_FOUND;
    let mut closest_distance = float_global(e, FLOAT_MAX);
    let mut closest = NOT_FOUND;
    for index in 0..array_count(e, list) {
        let candidate = array_pointer(e, list, index);
        if e.call(INFO_IS_DISABLED, &args![candidate]).bool() {
            continue;
        }
        let bounds = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai::FAMILY,
            0x0062_86d0,
            crate::ai::methods::low_process_get_number_of_items_activated(
                e,
                crate::word_as(candidate)
            )
        ))
        .u32();
        if bounds == 0 {
            without_bounds = index;
        } else {
            let distance = e.with_stack(12, |e, offset| {
                e.call(
                    BOUNDS_OFFSET_TO,
                    &args![bounds, offset.addr(), position(this)],
                );
                typed_call!(
                    FAMILY,
                    0x004a_7290,
                    super::point::length_squared(e, offset.cast())
                )
            });
            if distance < closest_distance {
                closest = index;
                closest_distance = distance;
            }
        }
    }
    let far = double_global(e, FAR_DISTANCE);
    if f64::from(closest_distance) < far {
        let chosen = array_pointer(e, list, closest);
        e.set(this, PathingLocation::info, chosen);
        e.set(this, PathingLocation::unknown_14, 0);
        e.set(this, PathingLocation::triangle, NO_TRIANGLE);
        typed_call!(FAMILY, 0x006d_cfe0, set_chosen_by_position(e, this, 1));
        true
    } else {
        let chosen = array_pointer(e, list, without_bounds);
        e.set(this, PathingLocation::info, chosen);
        e.set(this, PathingLocation::unknown_14, 0);
        let neighbours_reach_all = typed_call!(FAMILY, 0x006d_e490, neighbours_reach_all(e, this));
        typed_call!(
            FAMILY,
            0x006d_cfe0,
            set_chosen_by_position(e, this, u32::from(neighbours_reach_all))
        );
        typed_call!(FAMILY, 0x006d_d5a0, chosen_by_position(e, this)) != 0
    }
}

// Typed from 006ddbe0
/// `PathingLocation::ClearTriangleData` (Xbox PDB): no triangle.
pub fn clear_triangle(e: &mut Engine, this: Ptr<PathingLocation>) {
    e.set(this, PathingLocation::triangle, NO_TRIANGLE);
}

/// Pulls an inexact location toward the centre along the intersecting edge.
fn pull_position_to_triangle_centre(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    slot: Ptr,
    chosen_triangle: Option<u16>,
) {
    use engine_core::x87::{x87_load32, x87_store32};

    e.with_stack(0x60, |e, temp| {
        let centre = temp.cast::<NiPoint3>();
        let edge = temp.byte_add(0x10);
        let triangle = chosen_triangle.unwrap_or_else(|| e.get(this, PathingLocation::triangle));
        let mesh = pointed_mesh(e, slot);
        typed_call!(
            FAMILY,
            0x0055_8220,
            super::navmesh::center(e, Ptr::new(mesh), centre, triangle)
        );
        let triangle = chosen_triangle.unwrap_or_else(|| e.get(this, PathingLocation::triangle));
        let mesh = pointed_mesh(e, slot);
        typed_call!(
            FAMILY,
            0x0069_8160,
            super::navmesh_util_edges::nav_mesh_find_interecting_edge2(
                e, Ptr::new(mesh), edge, triangle, -1, centre.addr(), position(this).cast()
            );
            words mesh, edge, u32::from(triangle), -1, centre.addr(), position(this)
        );
        if e.mem.u32(edge.addr()) == 0 {
            return;
        }

        let edge_point = edge.byte_add(8).cast::<NiPoint3>();
        let (first, first_weight, second, second_weight) = if chosen_triangle.is_some() {
            (edge_point, EDGE_WEIGHT, centre, CENTER_WEIGHT)
        } else {
            (centre, CENTER_WEIGHT, edge_point, EDGE_WEIGHT)
        };
        let first_scale = f32::from_bits(x87_store32(x87_load32(e.global::<u32>(first_weight))));
        let scaled_first = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(e, first, temp.byte_add(0x30).cast(), first_scale)
        );
        let second_scale = f32::from_bits(x87_store32(x87_load32(e.global::<u32>(second_weight))));
        let scaled_second = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(e, second, temp.byte_add(0x40).cast(), second_scale)
        );
        let result = typed_call!(
            FAMILY,
            0x0043_9e90,
            super::point::add(e, scaled_second, temp.byte_add(0x50).cast(), scaled_first)
        );
        copy_point(e, result, position(this));
    });
}

// Typed from 006ddc00
/// `PathingLocation::ResolveToClosestNavmeshAndTriangle`. Off its triangle, the point is pulled a
/// tenth of the way to the centre. Among candidates one that holds the point wins, then the
/// nearest at a fitting height.
pub fn resolve_closest(e: &mut Engine, this: Ptr<PathingLocation>) -> bool {
    let cell = e.get(this, PathingLocation::cell);
    let world_space = e.get(this, PathingLocation::world_space);
    typed_call!(
        FAMILY,
        0x006d_d280,
        setup_data(e, this, position(this).addr(), cell, world_space)
    );
    if e.get(this, PathingLocation::info) == 0 && e.get(this, PathingLocation::unknown_14) == 0 {
        return false;
    }
    if e.get(this, PathingLocation::info) != 0
        && e.get(this, PathingLocation::triangle) != NO_TRIANGLE
    {
        return true;
    }

    if e.get(this, PathingLocation::info) != 0 {
        return e.with_stack(4, |e, exact_slot| {
            e.mem.set_u8(exact_slot.addr(), 0);
            with_mesh_pointer(e, |e, slot| {
                let info = e.get(this, PathingLocation::info);

                if !typed_call!(
                    FAMILY,
                    0x0069_ad00,
                    super::navmesh::resolve(e, Ptr::<NavMeshInfo>::new(info), slot)
                ) {
                    return false;
                }
                let found = {
                    let mesh = pointed_mesh(e, slot);
                    let found = typed_call!(
                        FAMILY,
                        0x0069_6cf0,
                        super::navmesh::closest_triangle(
                            e,
                            Ptr::<NavMesh>::new(mesh),
                            position(this),
                            this.byte_add(PathingLocation::triangle.off),
                            exact_slot
                        )
                    );
                    found
                };
                if !found {
                    return false;
                }
                if e.mem.u8(exact_slot.addr()) == 0 {
                    pull_position_to_triangle_centre(e, this, slot, None);
                }
                true
            })
        });
    }

    use engine_core::x87::{x87_add, x87_load32};
    let mut best_distance = x87_load32(e.global::<u32>(FLOAT_MAX));
    let mut best_index = NOT_FOUND;
    let mut best_triangle = NO_TRIANGLE;
    let mut have_inside = false;
    let list = e.get(this, PathingLocation::unknown_14);
    let count = array_count(e, list);
    let ground_cell = e.get(this, PathingLocation::cell);
    let tes: u32 = e.global(TES_SINGLETON);
    let ground = f64::from(typed_call!(
        crate::game_update::FAMILY,
        0x0045_cbc0,
        crate::game_update::tes_settings::water_height(
            e,
            Ptr::new(tes),
            Ptr::new(position(this).addr()),
            Ptr::new(ground_cell)
        )
    ));
    let ground_limit = x87_add(ground, e.global::<f64>(GROUND_MARGIN));
    let height = x87_load32(e.mem.u32(position(this).addr() + 8));
    let near_ground = height < ground_limit;
    for index in 0..count {
        let exact_hit = e.with_stack(8, |e, block| {
            e.mem.set_u16(block.addr(), NO_TRIANGLE);
            e.mem.set_u8(block.addr() + 2, 0);
            with_mesh_pointer(e, |e, slot| {
                let list = e.get(this, PathingLocation::unknown_14);
                let candidate = array_pointer(e, list, index);
                let disabled = e.call(INFO_IS_DISABLED, &args![candidate]).bool();
                // A disabled candidate, or one whose navmesh does not load, goes on to the
                // processing below with the defaults.
                if !disabled
                    && typed_call!(
                        FAMILY,
                        0x0069_ad00,
                        super::navmesh::resolve(e, Ptr::<NavMeshInfo>::new(candidate), slot)
                    )
                {
                    let mesh = pointed_mesh(e, slot);
                    let found = typed_call!(
                        FAMILY,
                        0x0069_6cf0,
                        super::navmesh::closest_triangle(
                            e,
                            Ptr::<NavMesh>::new(mesh),
                            position(this),
                            block,
                            block.byte_add(2)
                        )
                    );
                    if !found {
                        return None;
                    }
                }
                let triangle = e.mem.u16(block.addr());
                if e.mem.u8(block.addr() + 2) != 0 {
                    let list = e.get(this, PathingLocation::unknown_14);
                    let chosen = array_pointer(e, list, index);
                    e.set(this, PathingLocation::info, chosen);
                    e.set(this, PathingLocation::unknown_14, 0);
                    e.set(this, PathingLocation::triangle, triangle);
                    return Some(true);
                }
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_8b50,
                    crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(slot))
                ) == 0
                {
                    return Some(false);
                }
                let (distance, height_difference) = e.with_stack(0x30, |e, temp| {
                    let mesh = pointed_mesh(e, slot);
                    let centre = typed_call!(
                        FAMILY,
                        0x0055_8220,
                        super::navmesh::center(e, Ptr::<NavMesh>::new(mesh), temp.cast(), triangle)
                    )
                    .addr();
                    typed_call!(
                        FAMILY,
                        0x0043_9ef0,
                        super::point::subtract(
                            e,
                            position(this),
                            temp.byte_add(0x10).cast(),
                            Ptr::<NiPoint3>::new(centre)
                        )
                    );
                    let difference = temp.byte_add(0x10).cast::<NiPoint3>();
                    let distance = typed_call!(
                        FAMILY,
                        0x0059_5c80,
                        super::point::length_xy_squared(e, difference)
                    );
                    (
                        x87_load32(distance.to_bits()),
                        x87_load32(e.mem.u32(difference.addr() + 8)),
                    )
                });
                let acceptable = (near_ground
                    || height_difference < e.global::<f64>(MAX_HEIGHT_ABOVE))
                    && height_difference > e.global::<f64>(MIN_HEIGHT_BELOW);
                let nearer = distance < best_distance;
                if have_inside {
                    if acceptable && nearer {
                        best_triangle = triangle;
                        best_index = index;
                        best_distance = distance;
                    }
                } else if acceptable {
                    best_triangle = triangle;
                    best_index = index;
                    have_inside = true;
                    best_distance = distance;
                } else if nearer {
                    best_triangle = triangle;
                    best_index = index;
                    best_distance = distance;
                }
                Some(false)
            })
        });
        if exact_hit == Some(true) {
            return true;
        }
    }
    if best_index == NOT_FOUND {
        return false;
    }
    let list = e.get(this, PathingLocation::unknown_14);
    let chosen = array_pointer(e, list, best_index);
    e.set(this, PathingLocation::info, chosen);
    e.set(this, PathingLocation::unknown_14, 0);
    e.set(this, PathingLocation::triangle, best_triangle);
    with_mesh_pointer(e, |e, slot| {
        let info = e.get(this, PathingLocation::info);
        if !typed_call!(
            FAMILY,
            0x0069_ad00,
            super::navmesh::resolve(e, Ptr::<NavMeshInfo>::new(info), slot)
        ) {
            return false;
        }
        pull_position_to_triangle_centre(e, this, slot, Some(best_triangle));
        true
    })
}

// Typed from 006de250
/// Decides the navmesh info among the candidates by position: false if `006a9520` says to give up
/// or there is nothing; with a navmesh info, true unless it is disabled. Otherwise a copy of the
/// list is pruned: a candidate that has bounds is kept alone (and the pruning ends) when the
/// bounds contain the position, else dropped; one without bounds is dropped when its navmesh
/// loads and `00440d80` holds for it. A single survivor becomes the info (flag 1); otherwise
/// `006de490` decides the flag.
pub fn resolve_by_position(e: &mut Engine, this: Ptr<PathingLocation>) -> bool {
    if typed_call!(FAMILY, 0x006a_9520, is_valid(e, this)) {
        return false;
    }
    if e.get(this, PathingLocation::info) == 0 && e.get(this, PathingLocation::unknown_14) == 0 {
        return false;
    }
    if e.get(this, PathingLocation::info) != 0 {
        let info = e.get(this, PathingLocation::info);
        return !e.call(INFO_IS_DISABLED, &args![info]).bool();
    }
    e.with_stack(0x10, |e, copy| {
        let copy = copy.addr();
        typed_call!(
            crate::scripts::FAMILY,
            0x005e_0510,
            crate::scripts::operations::tesscriptfunctions_construct_7(e, crate::word_as(copy))
        );
        let list = e.get(this, PathingLocation::unknown_14);
        typed_call!(
            FAMILY,
            0x006e_5330,
            super::covered_move::uint_array_copy_to(e, Ptr::new(list), Ptr::new(copy))
        );
        let mut index: u32 = 0;
        while index < array_count(e, copy) {
            let candidate = stack_array_pointer(e, copy, index);
            let bounds = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::ai::FAMILY,
                0x0062_86d0,
                crate::ai::methods::low_process_get_number_of_items_activated(
                    e,
                    crate::word_as(candidate)
                )
            ))
            .u32();
            if bounds != 0 {
                if typed_call!(
                    FAMILY,
                    0x0069_bea0,
                    super::navmesh_bounds::contains(e, Ptr::new(bounds), position(this))
                ) {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0084_54f0,
                        crate::dispatch::refs::array_clear(e, Ptr::new(copy), 0)
                    );
                    add_pointer(e, copy, candidate);
                    break;
                }
                typed_call!(
                    crate::ai::FAMILY,
                    0x009a_4320,
                    crate::ai::methods::bs_simple_array_body_part_move_items(
                        e,
                        crate::word_as(copy),
                        crate::word_as(index),
                        1u32
                    )
                );
                index = index.wrapping_sub(1);
            } else {
                with_mesh_pointer(e, |e, slot| {
                    if typed_call!(
                        FAMILY,
                        0x0069_ad00,
                        super::navmesh::resolve(e, Ptr::<NavMeshInfo>::new(candidate), slot)
                    ) {
                        let mesh = pointed_mesh(e, slot);
                        if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, mesh)) {
                            typed_call!(
                                crate::ai::FAMILY,
                                0x009a_4320,
                                crate::ai::methods::bs_simple_array_body_part_move_items(
                                    e,
                                    crate::word_as(copy),
                                    crate::word_as(index),
                                    1u32
                                )
                            );
                            index = index.wrapping_sub(1);
                        }
                    }
                });
            }
            index = index.wrapping_add(1);
        }
        let result = if array_count(e, copy) == 1 {
            let first = typed_call!(
                FAMILY,
                0x006d_f160,
                super::search::first_element(e, Ptr::<SimpleArray>::new(copy))
            );
            let only = e.mem.u32(first);
            e.set(this, PathingLocation::info, only);
            e.set(this, PathingLocation::unknown_14, 0);
            typed_call!(FAMILY, 0x006d_cfe0, set_chosen_by_position(e, this, 1));
            true
        } else {
            let reaches_all = typed_call!(FAMILY, 0x006d_e490, neighbours_reach_all(e, this));
            typed_call!(
                FAMILY,
                0x006d_cfe0,
                set_chosen_by_position(e, this, u32::from(reaches_all))
            );
            typed_call!(FAMILY, 0x006d_d5a0, chosen_by_position(e, this)) != 0
        };
        typed_call!(
            crate::scripts::FAMILY,
            0x005e_0540,
            crate::scripts::operations::bs_simple_array_destruct_2(e, crate::word_as(copy))
        );
        result
    })
}

// Typed from 006de490
/// Whether every candidate can be reached from the first through the neighbours' arrays.
pub fn neighbours_reach_all(e: &mut Engine, this: Ptr<PathingLocation>) -> bool {
    e.with_stack(0x38, |e, frame| {
        let reached = frame.byte_add(0x24);
        typed_call!(FAMILY, 0x006d_f180, scrap_array_new(e, reached));
        let result = visit_neighbours(e, this, reached, frame.byte_add(0x10), frame);
        typed_call!(
            FAMILY,
            0x006c_f340,
            super::path_arrays::array_drop_with_base(e, reached.cast())
        );
        result
    })
}

fn visit_neighbours(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    reached: Ptr,
    first_neighbour: Ptr,
    next_neighbour: Ptr,
) -> bool {
    if e.get(this, PathingLocation::info) != 0 {
        return true;
    }
    let list = e.get(this, PathingLocation::unknown_14);
    if list == 0
        || typed_call!(
            crate::scene::FAMILY,
            0x0076_b610,
            crate::scene::helpers::word_8_is_zero(e, Ptr::new(list))
        )
    {
        return false;
    }
    let list = e.get(this, PathingLocation::unknown_14);
    let first_element = typed_call!(
        FAMILY,
        0x006a_7ad0,
        super::search::element(e, Ptr::new(list), 0)
    );
    add_pointer_from_slot(e, reached.addr(), Ptr::new(first_element));

    let list = e.get(this, PathingLocation::unknown_14);
    let first = array_pointer(e, list, 0);
    let adjacent = array_count(e, first + 0x24);
    let list = e.get(this, PathingLocation::unknown_14);
    let first = array_pointer(e, list, 0);
    let preferred = array_count(e, first + 0x34);
    for index in 0..adjacent.wrapping_add(preferred) {
        let list = e.get(this, PathingLocation::unknown_14);
        let first = array_pointer(e, list, 0);
        let neighbour = if index < adjacent {
            stack_array_pointer(e, first + 0x24, index)
        } else {
            stack_array_pointer(e, first + 0x34, index - adjacent)
        };
        e.mem.set_u32(first_neighbour.addr(), neighbour);
        let list = e.get(this, PathingLocation::unknown_14);
        if find_pointer(e, list, first_neighbour) != NOT_FOUND {
            add_pointer_from_slot(e, reached.addr(), first_neighbour);
        }
    }
    let count = array_count(e, reached.addr());
    let list = e.get(this, PathingLocation::unknown_14);
    if count == array_count(e, list) {
        return true;
    }
    loop {
        let mut added = false;
        let mut index = 1;
        while index < array_count(e, reached.addr()) {
            let taken = stack_array_pointer(e, reached.addr(), index);
            let adjacent = array_count(e, taken + 0x24);
            array_count(e, taken + 0x34);
            let mut neighbour_index = 0;
            while neighbour_index < array_count(e, taken + 0x24) {
                let neighbour = if neighbour_index < adjacent {
                    stack_array_pointer(e, taken + 0x24, neighbour_index)
                } else {
                    stack_array_pointer(e, taken + 0x34, neighbour_index - adjacent)
                };
                e.mem.set_u32(next_neighbour.addr(), neighbour);
                let list = e.get(this, PathingLocation::unknown_14);
                if find_pointer(e, list, next_neighbour) != NOT_FOUND
                    && find_pointer(e, reached.addr(), next_neighbour) == NOT_FOUND
                {
                    add_pointer_from_slot(e, reached.addr(), next_neighbour);
                    added = true;
                }
                neighbour_index = neighbour_index.wrapping_add(1);
            }
            index = index.wrapping_add(1);
        }
        if !added {
            break;
        }
    }
    let count = array_count(e, reached.addr());
    let list = e.get(this, PathingLocation::unknown_14);
    count == array_count(e, list)
}

macro_rules! format_location {
    ($e:ident, $($arg:expr),+ $(,)?) => {
        typed_call!(
            crate::crt::FAMILY, 0x0040_6d00,
            crate::crt::game_wrappers::sprintf_s($e, &args![$($arg),+]); words $($arg),+
        )
    };
}

/// The executable promotes the three coordinates to doubles in reverse push order.
fn debug_coordinates(e: &Engine, this: Ptr<PathingLocation>) -> (f64, f64, f64) {
    use engine_core::x87::x87_load32;

    let point = position(this).addr();
    let z = x87_load32(e.mem.u32(point + 8));
    let y = x87_load32(e.mem.u32(point + 4));
    let x = x87_load32(e.mem.u32(point));
    (x, y, z)
}

fn debug_grid(e: &mut Engine, this: Ptr<PathingLocation>) -> (i32, i32) {
    use engine_core::x87::x87_load32;

    let point = position(this).addr();
    let x = x87_load32(e.mem.u32(point));
    let x = crate::crt::low_word(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, x)
    )) as i32
        >> 12;
    let y = x87_load32(e.mem.u32(point + 4));
    let y = crate::crt::low_word(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, y)
    )) as i32
        >> 12;
    (x, y)
}

// Typed from 006de790
/// Writes the location as text: cell, worldspace and grid square, or navmesh and triangle.
pub fn print_debug_text(e: &mut Engine, this: Ptr<PathingLocation>, buffer: u32, size: u32) {
    if e.get(this, PathingLocation::info) == 0 || empty_candidate_list(e, this) {
        let world_space = e.get(this, PathingLocation::world_space);
        if world_space == 0 {
            let cell = e.get(this, PathingLocation::cell);
            let name = if cell != 0 {
                e.vcall(cell, SLOT_NAME, &args![]).u32()
            } else {
                TEXT_NONE
            };
            let (x, y, z) = debug_coordinates(e, this);
            format_location!(e, buffer, size, FORMAT_CELL, name, x, y, z);
        } else {
            let (grid_x, grid_y) = debug_grid(e, this);
            let world_space = e.get(this, PathingLocation::world_space);
            let cell = typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_7550,
                crate::cell_refs::components::tes_world_space_get_cell_from_world_coord(
                    e,
                    Ptr::new(world_space),
                    position(this).cast()
                )
            )
            .addr();
            let (x, y, z) = debug_coordinates(e, this);
            if cell != 0 {
                let cell_name = e.vcall(cell, SLOT_NAME, &args![]).u32();
                let world_space = e.get(this, PathingLocation::world_space);
                let world_name = e.vcall(world_space, SLOT_NAME, &args![]).u32();
                format_location!(
                    e,
                    buffer,
                    size,
                    FORMAT_WORLD_CELL_NAMED,
                    world_name,
                    grid_x,
                    grid_y,
                    cell_name,
                    x,
                    y,
                    z
                );
            } else {
                let world_space = e.get(this, PathingLocation::world_space);
                let world_name = e.vcall(world_space, SLOT_NAME, &args![]).u32();
                format_location!(
                    e,
                    buffer,
                    size,
                    FORMAT_WORLD_CELL,
                    world_name,
                    grid_x,
                    grid_y,
                    x,
                    y,
                    z
                );
            }
        }
        return;
    }
    if e.get(this, PathingLocation::info) != 0 {
        // The game passes an unwritten text buffer.
        e.with_stack(0x100, |e, text| {
            let triangle = e.get(this, PathingLocation::triangle);
            let (x, y, z) = debug_coordinates(e, this);
            if triangle == NO_TRIANGLE {
                format_location!(e, buffer, size, FORMAT_NAV_MESH, text, x, y, z);
            } else {
                let triangle = e.get(this, PathingLocation::triangle);
                format_location!(
                    e,
                    buffer,
                    size,
                    FORMAT_TRIANGLE,
                    text,
                    u32::from(triangle),
                    x,
                    y,
                    z
                );
            }
        });
        return;
    }
    print_candidate_debug_text(e, this, buffer, size);
}

fn empty_candidate_list(e: &mut Engine, this: Ptr<PathingLocation>) -> bool {
    let list = e.get(this, PathingLocation::unknown_14);
    list != 0 && array_count(e, list) == 0
}

fn print_candidate_debug_text(e: &mut Engine, this: Ptr<PathingLocation>, buffer: u32, size: u32) {
    e.with_stack(0x150, |e, frame| {
        let text = frame.byte_add(0x50);
        format_location!(e, text, size, 0x0106_3e28u32);
        let mut index = 0u32;
        loop {
            let list = e.get(this, PathingLocation::unknown_14);
            if index >= array_count(e, list) {
                break;
            }
            let list = e.get(this, PathingLocation::unknown_14);
            let candidate = array_pointer(e, list, index);
            let id = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, candidate));
            format_location!(e, frame, 0x40u32, 0x0106_cdd0u32, id);
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d50,
                crate::crt::game_wrappers::strcat_s(e, text, 0x100, frame)
            );
            let list = e.get(this, PathingLocation::unknown_14);
            if index < array_count(e, list).wrapping_sub(1) {
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(e, text, 0x100, Ptr::new(0x0101_2630))
                );
            }
            index = index.wrapping_add(1);
        }
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(e, text, 0x100, Ptr::new(0x0106_3e18))
        );
        let list = e.get(this, PathingLocation::unknown_14);
        let first = array_pointer(e, list, 0);
        let world = typed_call!(
            FAMILY,
            0x0069_0800,
            super::navmesh::parent_world_space(e, Ptr::new(first))
        );
        let list = e.get(this, PathingLocation::unknown_14);
        let first = array_pointer(e, list, 0);
        let cell = typed_call!(
            FAMILY,
            0x006b_7770,
            super::navmesh_info_map::cell_of(e, Ptr::new(first))
        );
        if world == 0 {
            let (x, y, z) = debug_coordinates(e, this);
            let name = e.vcall(cell, SLOT_NAME, &args![]).u32();
            format_location!(e, buffer, size, 0x0106_cdb4u32, text, name, x, y, z);
            return;
        }
        let (grid_x, grid_y) = debug_grid(e, this);
        let named = if cell != 0 {
            let name = e.vcall(cell, SLOT_NAME, &args![]).u32();
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_8b20,
                crate::dispatch::forward::forward_strcmp(
                    e,
                    crate::word_as(name),
                    crate::word_as(0x0101_1584u32)
                )
            ) != 0
        } else {
            false
        };
        let (x, y, z) = debug_coordinates(e, this);
        if named {
            let cell_name = e.vcall(cell, SLOT_NAME, &args![]).u32();
            let world_name = e.vcall(world, SLOT_NAME, &args![]).u32();
            format_location!(
                e,
                buffer,
                size,
                0x0106_cd8cu32,
                text,
                world_name,
                grid_x,
                grid_y,
                cell_name,
                x,
                y,
                z
            );
        } else {
            let world_name = e.vcall(world, SLOT_NAME, &args![]).u32();
            format_location!(
                e,
                buffer,
                size,
                0x0106_cd68u32,
                text,
                world_name,
                grid_x,
                grid_y,
                x,
                y,
                z
            );
        }
    });
}

// Typed from 006ded70
/// `PathingLocation::IsValidLocation`: on a loaded navmesh's triangle and, for a radius above 0,
/// in clear sight of the four points that far away along x and y.
pub fn is_valid_location(e: &mut Engine, this: Ptr<PathingLocation>, radius: f32) -> bool {
    e.call(0x006d_d6f0, &args![this, 0]);
    if !typed_call!(FAMILY, 0x006d_d6a0, has_triangle(e, this)) {
        return false;
    }
    use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_store32, x87_sub};
    let zero = double_global(e, ZERO);
    if x87_load32(radius.to_bits()) <= zero {
        return true;
    }
    let radius = x87_m32(radius.to_bits());
    e.with_stack(0x40, |e, block| {
        let here = block.addr() + 0x34;
        typed_call!(
            crate::scripts::FAMILY,
            0x005c_3420,
            crate::scripts::quest_commands::copy_position_words(e, this.cast(), Ptr::new(here))
        );
        // (axis, away): the x axis first, then y, each below and above.
        for (offset, axis, below) in [
            (0x10, 0u32, true),
            (0x28, 0, false),
            (4, 1, true),
            (0x1c, 1, false),
        ] {
            let point = block.addr() + offset;
            copy_point(e, Ptr::<NiPoint3>::new(here), Ptr::<NiPoint3>::new(point));
            let coordinate = point + 4 * axis;
            let value = x87_load32(e.mem.u32(coordinate));
            let shifted = if below {
                x87_sub(value, radius)
            } else {
                x87_add(value, radius)
            };
            e.mem.set_u32(coordinate, x87_store32(shifted));
            if !typed_call!(
                FAMILY,
                0x006d_7490,
                super::pathfind_misc::check_line_of_sight(
                    e,
                    this.cast(),
                    Ptr::new(point),
                    Ptr::NULL,
                    Ptr::NULL
                )
            ) {
                return false;
            }
        }
        true
    })
}

// Typed from 006deeb0
/// Whether `other` is in the same space and at most `radius` away.
pub fn within(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    other: Ptr<PathingLocation>,
    radius: f32,
) -> bool {
    if e.get(other, PathingLocation::world_space) != e.get(this, PathingLocation::world_space) {
        return false;
    }
    if e.get(this, PathingLocation::world_space) != 0 {
        if e.get(other, PathingLocation::cell_key) != e.get(this, PathingLocation::cell_key) {
            return false;
        }
    } else if e.get(other, PathingLocation::cell) != e.get(this, PathingLocation::cell) {
        return false;
    }
    e.with_stack(0x10, |e, difference| {
        let result = typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, position(other), difference.cast(), position(this))
        );
        let squared = typed_call!(FAMILY, 0x004a_7290, super::point::length_squared(e, result));
        let radius = engine_core::x87::x87_load32(radius.to_bits());
        let limit = engine_core::x87::x87_mul(radius, radius);
        // `FCOMPP` of the limit against the squared distance: false only when the limit is below
        // it (a NaN counts as within).
        limit.partial_cmp(&f64::from(squared)) != Some(std::cmp::Ordering::Less)
    })
}

// Typed from 006def40
/// `PathingLocation::SaveGame`; a byte stands for the candidates, which are not saved.
pub fn save_game(e: &mut Engine, this: Ptr<PathingLocation>, buffer: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(position(this)),
            0x0cu32,
            0u32
        )
    );
    let info = e.get(this, PathingLocation::info);
    let id = if info != 0 {
        // `NavMeshInfo::NavMeshID` (Xbox PDB) +0x00, read by `00559450`.
        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, info))
    } else {
        0
    };
    typed_call!(
        crate::save::FAMILY,
        0x0086_5db0,
        crate::save::refs::save_numeric_form_id(e, Ptr::new(buffer), id, 0)
    );
    let cell = e.get(this, PathingLocation::cell);
    typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, Ptr::new(buffer), Ptr::new(cell), 0)
    );
    let world_space = e.get(this, PathingLocation::world_space);
    typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, Ptr::new(buffer), Ptr::new(world_space), 0)
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.byte_add(PathingLocation::cell_key.off)),
            4u32,
            0u32
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.byte_add(PathingLocation::triangle.off)),
            2u32,
            0u32
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.byte_add(PathingLocation::flags.off)),
            1u32,
            0u32
        )
    );
    let has_list = e.get(this, PathingLocation::unknown_14) != 0;
    e.with_stack(4, |e, flag| {
        e.mem.set_u8(flag.addr(), has_list as u8);
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(flag),
                1u32,
                0u32
            )
        );
    });
}

// Typed from 006df010
/// `PathingLocation::LoadGame`. The saved triangle is read and dropped, and the candidates are
/// looked up again. The id and the byte start at 0, for reads that fail.
pub fn load_game(e: &mut Engine, this: Ptr<PathingLocation>, buffer: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(position(this)),
            0x0cu32
        )
    );
    let id = e.with_stack(4, |e, out| {
        e.mem.set_u32(out.addr(), 0);
        typed_call!(
            crate::save::FAMILY,
            0x0086_48e0,
            crate::save::load_game_buffer::load_form_id_into(
                e,
                crate::word_as(buffer),
                crate::word_as(out)
            )
        );
        e.mem.u32(out.addr())
    });
    let tes: u32 = e.global(TES_SINGLETON);
    let map = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_af00,
        crate::cell_refs::tes_p2::tes_get_nav_mesh_info_map(e, crate::word_as(tes))
    )
    .addr();
    let info = typed_call!(
        FAMILY,
        0x0069_3d70,
        super::navmesh::reference_by_id(e, Ptr::new(map), id)
    );
    e.set(this, PathingLocation::info, info);
    for (field, target) in [
        (PathingLocation::cell, TYPE_CELL),
        (PathingLocation::world_space, TYPE_WORLD_SPACE),
    ] {
        let form_id = typed_call!(
            crate::save::FAMILY,
            0x0086_48a0,
            crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
        );
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, form_id)
        );
        let cast = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(e, form, 0, TYPE_TES_FORM, target, 0)
        );
        e.set(this, field, cast);
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.byte_add(PathingLocation::cell_key.off)),
            4u32
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.byte_add(PathingLocation::triangle.off)),
            2u32
        )
    );
    e.set(this, PathingLocation::triangle, NO_TRIANGLE);
    typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.byte_add(PathingLocation::flags.off)),
            1u32
        )
    );
    let has_list = e.with_stack(4, |e, flag| {
        e.mem.set_u8(flag.addr(), 0);
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(flag),
                1u32
            )
        );
        e.mem.u8(flag.addr()) != 0
    });
    if has_list {
        let world_space = e.get(this, PathingLocation::world_space);
        if world_space != 0 {
            let key = e.get(this, PathingLocation::cell_key);
            let list = typed_call!(
                FAMILY,
                0x006d_6f60,
                super::navmesh::potential_info_in_world(e, world_space, key)
            );
            e.set(this, PathingLocation::unknown_14, list);
        } else {
            let cell = e.get(this, PathingLocation::cell);
            if cell != 0 {
                let list =
                    typed_call!(FAMILY, 0x006d_6f40, super::navmesh::potential_info(e, cell));
                e.set(this, PathingLocation::unknown_14, list);
            }
        }
    }
}

// Typed from 006df180
/// Constructs the scrap-heap `BSSimpleArray` (0x14 bytes): the plain array's constructor
/// (`005e0510`), then the scrap-array vtable (`0106c968`), the thread's scrap heap
/// (`MemoryManager::GetThreadScrapHeap`) at +0x10 and the set-up call `006b3eb0(0, 0)`. Returns
/// `this`.
pub fn scrap_array_new(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::scripts::FAMILY,
        0x005e_0510,
        crate::scripts::operations::tesscriptfunctions_construct_7(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
    let manager = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1020,
        crate::draw_f::memory::memory_manager(e)
    );
    let heap = e.call(THREAD_SCRAP_HEAP, &args![manager]).u32();
    e.mem.set_u32(this.addr() + 0x10, heap);
    typed_call!(
        FAMILY,
        0x006b_3eb0,
        super::search::init_vertices(e, this.cast(), 0, 0)
    );
    this
}
