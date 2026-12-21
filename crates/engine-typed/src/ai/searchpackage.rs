use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `PathingLocation::PathingLocation_ov7` (`006dcee0`, engine map;
/// `thiscall`, `RET 0xC`: the address of a point, the cell, the worldspace).
const PATHING_LOCATION_CONSTRUCT: u32 = 0x006d_cee0;
/// `004ff7e0` (`ECX` only): the `PathingLocation` destructor body.
const PATHING_LOCATION_DESTRUCT_004FF7E0: u32 = 0x004f_f7e0;
/// `006d3ac0` (`thiscall` on the cover request, `RET 4`): sets its start
/// location.
const REQUEST_SET_START_006D3AC0: u32 = 0x006d_3ac0;
/// `006dad40` (`thiscall` on the cover request, `RET 4`: the address of a
/// point): sets the point the cover is searched around.
const REQUEST_SET_POINT_006DAD40: u32 = 0x006d_ad40;
/// `006d3b00` (`thiscall` on the cover request, `RET 4`: a `float`): sets
/// the search distance.
const REQUEST_SET_DISTANCE_006D3B00: u32 = 0x006d_3b00;
/// `006d62e0` (cdecl: the cover request, the cover location array): runs
/// the search into the array.
const FIND_COVER_006D62E0: u32 = 0x006d_62e0;
/// `1000.0` (`float`).
const THOUSAND: u32 = 0x0101_3974;
/// `800.0` (`float`).
const EIGHT_HUNDRED: u32 = 0x0102_2454;
/// `300.0` (`float`).
const THREE_HUNDRED: u32 = 0x0101_3dc0;
/// `004390c0` (`thiscall`, `RET 4`): whether two points are equal.
const POINT_EQUALS_004390C0: u32 = 0x0043_90c0;
/// The point at `011f426c` the stored point is compared with.
const POINT_011F426C: u32 = 0x011f_426c;
/// The actor's virtual slot (byte offset) that returns the address of its
/// position.
const SLOT_POSITION: u32 = 0x1f4;
/// `008e3dc0` (cdecl, seven words: the result, a point by value, two
/// `float`s and a word; `highprocess.cpp`): a point near the given one;
/// returns the result's address.
const POINT_NEAR_008E3DC0: u32 = 0x008e_3dc0;
/// `008d6f30` (`ECX` only): a reference's cell.
const REFERENCE_CELL_008D6F30: u32 = 0x008d_6f30;
/// `TESObjectREFR::GetWorldSpace` (`00575d70`, engine map; `ECX` only).
const REFERENCE_GET_WORLD_SPACE: u32 = 0x0057_5d70;
/// `Pathing::FindPointOnNavMesh` (`006d7110`, engine map; cdecl: the
/// worldspace, the cell, the address of a point, a `float` and the address
/// of the result).
const FIND_POINT_ON_NAV_MESH: u32 = 0x006d_7110;
/// `0076b610` (`ECX` only): whether an array's size (+8) is zero.
const ARRAY_IS_EMPTY_0076B610: u32 = 0x0076_b610;
/// `009a3280` (`thiscall`, `RET 4`): the address of a cover location by index.
const COVER_AT_009A3280: u32 = 0x009a_3280;
/// `PathingCoverLocation::PathingCoverLocation` (`0099aa80`, engine map;
/// `thiscall`, `RET 4`: the one copied).
const COVER_LOCATION_COPY: u32 = 0x0099_aa80;
/// `005c3420` (`thiscall`, `RET 4`: the result): the cover location's point;
/// returns the result's address.
const COVER_LOCATION_POINT_005C3420: u32 = 0x005c_3420;
/// `006d32c0` (`ECX` only): the cover location's destructor body.
const COVER_LOCATION_DESTRUCT_006D32C0: u32 = 0x006d_32c0;

/// `SearchPackage` (Xbox PDB names where known; PC offsets as the code uses
/// them): the search point (three `float`s) at +0x94, the word at +0xA0,
/// the cover request at +0xA8, the found cover locations at +0x194 and the
/// index of the next one at +0x8C.
const SEARCH_POINT: u32 = 0x94;
const COVER_REQUEST: u32 = 0xa8;
const COVER_LOCATIONS: u32 = 0x194;
const NEXT_COVER: u32 = 0x8c;

fn copy_words(e: &mut Engine, to: u32, from: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

/// A `float` constant as `FLD dword; FSTP dword [ESP]` pushes it.
fn pushed_float(e: &Engine, address: u32) -> u32 {
    x87_quiet_bits(e.global::<u32>(address))
}

// Typed from 009f6830
/// Unnamed in the engine map (`RET 0x20`): searches cover. Its eight stack
/// words are a start point and a search point (three words each, by value),
/// a cell and a worldspace. A local `PathingLocation` (`006dcee0` with the
/// address of the start point, the cell and the worldspace) becomes the
/// cover request's start (`006d3ac0`) and is destroyed (`004ff7e0`); the
/// request gets the search point (`006dad40`, its address) and the distance
/// 1000.0 (`006d3b00`), and `006d62e0` runs it into the array at +0x194.
pub fn fn_009f6830(
    e: &mut Engine,
    this: Ptr,
    start_x: u32,
    start_y: u32,
    start_z: u32,
    point_x: u32,
    point_y: u32,
    point_z: u32,
    cell: u32,
    world: u32,
) {
    let base = this.addr();
    let request = base + COVER_REQUEST;
    // The stack words (EBP+8 on) and the local PathingLocation (EBP-0x34).
    e.with_stack(0x48, |e, frame| {
        let words = frame.addr();
        let location = words + 0x20;
        let stack = [
            start_x, start_y, start_z, point_x, point_y, point_z, cell, world,
        ];
        for (i, word) in stack.iter().enumerate() {
            e.mem.set_u32(words + 4 * i as u32, *word);
        }
        let start = typed_call!(
            crate::pathing::FAMILY,
            0x006d_cee0,
            crate::pathing::location::new_at(
                e,
                crate::word_as(location),
                crate::word_as(words),
                crate::word_as(cell),
                crate::word_as(world)
            )
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_3ac0,
            crate::pathing::pathfind_array_entries::set_origin(
                e,
                crate::word_as(request),
                crate::word_as(start)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_ad40,
            crate::pathing::pathfind_misc::copy_point_to_b0(
                e,
                crate::word_as(request),
                crate::word_as(words + 0xc)
            )
        );
    });
    let distance = pushed_float(e, THOUSAND);
    typed_call!(
        crate::pathing::FAMILY,
        0x006d_3b00,
        crate::pathing::pathfind_request_fields::set_target_radius(
            e,
            crate::word_as(request),
            crate::word_as(distance)
        )
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x006d_62e0,
        crate::pathing::pathfind_paths::fn_006d62e0(
            e,
            crate::word_as(request),
            crate::word_as(base + COVER_LOCATIONS)
        )
    );
}

/// `FindPointOnNavMesh(world, cell, point, 300.0, result)` with the actor's
/// worldspace and cell (asked for in the exe's order: the cell first).
fn find_point_on_nav_mesh(e: &mut Engine, actor: u32, point: u32, result: u32) {
    let distance = pushed_float(e, THREE_HUNDRED);
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    let world = typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(actor)
        )
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::pathing::FAMILY,
        0x006d_7110,
        crate::pathing::pathfind_query::pathing_find_point_on_nav_mesh(
            e,
            crate::word_as(world),
            crate::word_as(cell),
            crate::word_as(point),
            crate::word_as(distance),
            crate::word_as(result)
        )
    );
}

// Typed from 009f6900
/// `SearchPackage::CalculateLocationToExamine` (engine map; `RET 8`): the
/// point to examine into `result`, which it returns. When the search point
/// (+0x94) equals the point at `011f426c`, it becomes a point near the
/// actor's position (`008e3dc0` with 800.0, 1000.0 and 0), moved onto the
/// navmesh (`FindPointOnNavMesh` from the actor's position with 300.0 into
/// the search point itself), and is the result. Otherwise, with no cover
/// found yet, cover is searched (`009f6830` with the actor's position, the
/// search point, the actor's cell and worldspace). Then the next unused
/// cover location (+0x8C, counted up), copied into a local
/// (`0099aa80`), gives the point (`005c3420`; the local destroyed by
/// `006d32c0`); without one, a point near the search point (`008e3dc0` with
/// 800.0, 300.0 and 0) moved onto the navmesh in place.
pub fn search_package_calculate_location_to_examine(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    actor: Ptr,
) -> Ptr {
    let base = this.addr();
    let actor = actor.addr();
    let search_point = base + SEARCH_POINT;
    let covers = base + COVER_LOCATIONS;
    // The frame from EBP-0x9C; `at(n)` is EBP-n. The point (EBP-0x18), the
    // cover location copy (EBP-0x74), the results of `008e3dc0` (EBP-0x80,
    // EBP-0x98) and of `005c3420` (EBP-0x8C).
    e.with_stack(0x90, |e, frame| {
        let origin = frame.addr();
        let at = move |offset: u32| origin + 0x9c - offset;
        let point = at(0x18);
        copy_words(e, point, search_point, 3);
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_90c0,
            crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
                e,
                crate::word_as(search_point),
                crate::word_as(POINT_011F426C)
            )
        )
        .into_ret()
        .u8()
            != 0
        {
            let near_distance = pushed_float(e, THOUSAND);
            let spread = pushed_float(e, EIGHT_HUNDRED);
            let position = e.vcall(actor, SLOT_POSITION, &args![]).u32();
            let (x, y, z) = (
                e.mem.u32(position),
                e.mem.u32(position + 4),
                e.mem.u32(position + 8),
            );
            let near = typed_call!(
                crate::ai::FAMILY,
                0x008e_3dc0,
                crate::ai::active_process::offset_point_randomly(
                    e,
                    crate::word_as(at(0x80)),
                    crate::word_as(x),
                    crate::word_as(y),
                    crate::word_as(z),
                    crate::word_as(spread),
                    crate::word_as(near_distance),
                    crate::word_as(0u32)
                )
            )
            .addr();
            copy_words(e, search_point, near, 3);
            let distance = pushed_float(e, THREE_HUNDRED);
            let position = e.vcall(actor, SLOT_POSITION, &args![]).u32();
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
            )
            .into_ret()
            .u32();
            let world = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5d70,
                crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                    e,
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::pathing::FAMILY,
                0x006d_7110,
                crate::pathing::pathfind_query::pathing_find_point_on_nav_mesh(
                    e,
                    crate::word_as(world),
                    crate::word_as(cell),
                    crate::word_as(position),
                    crate::word_as(distance),
                    crate::word_as(search_point)
                )
            );
            copy_words(e, result.addr(), search_point, 3);
            return;
        }
        if typed_call!(
            crate::scene::FAMILY,
            0x0076_b610,
            crate::scene::helpers::word_8_is_zero(e, crate::word_as(covers))
        )
        .into_ret()
        .u8()
            != 0
        {
            let world = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5d70,
                crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                    e,
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .u32();
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
            )
            .into_ret()
            .u32();
            let (point_x, point_y, point_z) = (
                e.mem.u32(search_point),
                e.mem.u32(search_point + 4),
                e.mem.u32(search_point + 8),
            );
            let position = e.vcall(actor, SLOT_POSITION, &args![]).u32();
            let (x, y, z) = (
                e.mem.u32(position),
                e.mem.u32(position + 4),
                e.mem.u32(position + 8),
            );
            typed_call!(
                crate::ai::FAMILY,
                0x009f_6830,
                crate::ai::searchpackage::fn_009f6830(
                    e,
                    crate::word_as(this),
                    crate::word_as(x),
                    crate::word_as(y),
                    crate::word_as(z),
                    crate::word_as(point_x),
                    crate::word_as(point_y),
                    crate::word_as(point_z),
                    crate::word_as(cell),
                    crate::word_as(world)
                )
            );
        }
        let has_next = typed_call!(
            crate::scene::FAMILY,
            0x0076_b610,
            crate::scene::helpers::word_8_is_zero(e, crate::word_as(covers))
        )
        .into_ret()
        .u8()
            == 0
            && e.mem.u32(base + NEXT_COVER)
                < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, covers));
        if has_next {
            let index = e.mem.u32(base + NEXT_COVER);
            let cover = typed_call!(
                crate::dispatch::FAMILY,
                0x009a_3280,
                crate::dispatch::forward::combatstate_forward_5(
                    e,
                    crate::word_as(covers),
                    crate::word_as(index)
                )
            )
            .addr();
            let copy = at(0x74);
            typed_call!(
                crate::ai::FAMILY,
                0x0099_aa80,
                crate::ai::actor_state::pathing_cover_location_pathing_cover_location(
                    e,
                    crate::word_as(copy),
                    crate::word_as(cover)
                )
            );
            let next = e.mem.u32(base + NEXT_COVER).wrapping_add(1);
            e.mem.set_u32(base + NEXT_COVER, next);
            let found = typed_call!(
                crate::scripts::FAMILY,
                0x005c_3420,
                crate::scripts::quest_commands::copy_position_words(
                    e,
                    crate::word_as(copy),
                    crate::word_as(at(0x8c))
                )
            )
            .addr();
            copy_words(e, point, found, 3);
            typed_call!(
                crate::pathing::FAMILY,
                0x006d_32c0,
                crate::pathing::pathfind_cover_objects::cover_location_destruct(
                    e,
                    crate::word_as(copy)
                )
            );
        } else {
            let near_distance = pushed_float(e, THREE_HUNDRED);
            let spread = pushed_float(e, EIGHT_HUNDRED);
            let (x, y, z) = (
                e.mem.u32(search_point),
                e.mem.u32(search_point + 4),
                e.mem.u32(search_point + 8),
            );
            let near = typed_call!(
                crate::ai::FAMILY,
                0x008e_3dc0,
                crate::ai::active_process::offset_point_randomly(
                    e,
                    crate::word_as(at(0x98)),
                    crate::word_as(x),
                    crate::word_as(y),
                    crate::word_as(z),
                    crate::word_as(spread),
                    crate::word_as(near_distance),
                    crate::word_as(0u32)
                )
            )
            .addr();
            copy_words(e, point, near, 3);
            find_point_on_nav_mesh(e, actor, point, point);
        }
        copy_words(e, result.addr(), point, 3);
    });
    result
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x009f_6830,
            fn_009f6830(Ptr, u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x009f_6900, search_package_calculate_location_to_examine(Ptr, Ptr, Ptr) -> Ptr),
    ]
}
