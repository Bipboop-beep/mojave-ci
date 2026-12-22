use super::bsfacegenmanager::pointer_get;
use engine_core::prelude::*;
use engine_core::types::NiPoint3;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `PathingLocation` (Xbox PDB), 0x28 bytes: vtable, position, navmesh
    /// info, cell, worldspace, triangle and flags.
    pub struct PathingLocation: 0x28 {
        /// `Location` (Xbox PDB): the position.
        0x04 Location: Inline<NiPoint3>,
        /// `pCell` (Xbox PDB): `TESObjectCELL*`.
        0x18 pCell: Ptr,
        /// `pWorldSpace` (Xbox PDB): `TESWorldSpace*`.
        0x1C pWorldSpace: Ptr,
        /// `usTriangle` (Xbox PDB).
        0x24 usTriangle: u16,
        /// `uiFlags` (Xbox PDB): bit 1 (`2`) is set by `fn_006d2c00` and
        /// tested by `006a9520`.
        0x26 uiFlags: u8,
    }
}

// ---------------------------------------------------------------------------
// Layout and constants
// ---------------------------------------------------------------------------

/// `pNavMesh` (Xbox PDB), `const NavMeshInfo*`, at +0x10 (not in the shared
/// layout).
const NAV_MESH: u32 = 0x10;
/// `pNavMeshes` (Xbox PDB), `const BSSimpleArray<NavMeshInfo const *,1024>*`,
/// at +0x14.
const NAV_MESHES: u32 = 0x14;
/// Offset of the position (`Location`, a `NiPoint3`) inside a
/// `PathingLocation`.
const LOCATION: u32 = 0x04;
/// "No triangle" in `usTriangle`.
const NO_TRIANGLE: u16 = 0xffff;
/// "Not found" from the array search, and the index of a candidate that was
/// not found in the closest-candidate scans.
const NOT_FOUND: u32 = u32::MAX;

/// `float` `FLT_MAX`, loaded from the exe's data.
const FLOAT_MAX: u32 = 0x0101_6970;
/// `16384.0` (`double`): the nearest-bounds distance (squared) from which
/// `ResolveNavMeshInfo` falls back to a navmesh without bounds.
const FAR_DISTANCE: u32 = 0x0106_cd60;
/// `NavMeshInfo` helpers: `0068f320` (flag `0x10`), `0069ad00(out)` (loads
/// the navmesh into a `NiPointer`, true on success), `0069dfb0` (a navmesh is
/// loaded), `006286d0` (the bounds pointer).
const INFO_IS_DISABLED: u32 = 0x0068_f320;

// ---------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------

fn word(e: &Engine, this: Ptr<PathingLocation>, offset: u32) -> u32 {
    e.mem.u32(this.addr() + offset)
}

fn set_word(e: &mut Engine, this: Ptr<PathingLocation>, offset: u32, value: u32) {
    e.mem.set_u32(this.addr() + offset, value);
}

/// The address of the position inside the location.
fn position(this: Ptr<PathingLocation>) -> u32 {
    this.addr() + LOCATION
}

fn array_count(e: &mut Engine, array: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

/// The pointer stored at `index` of the array of navmesh infos at `array`.
fn array_pointer(e: &mut Engine, array: u32, index: u32) -> u32 {
    let element = typed_call!(
        crate::pathing::FAMILY,
        0x006a_7ad0,
        crate::pathing::search::element(e, crate::word_as(array), crate::word_as(index))
    )
    .into_ret()
    .u32();
    e.mem.u32(element)
}

/// A `NiPointer<NavMesh>` the game keeps on its stack for the duration of
/// `body`.
fn with_mesh_pointer<R>(e: &mut Engine, body: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(4, |e, slot| {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, crate::word_as(slot))
        );
        let result = body(e, slot.addr());
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fa40,
            crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(slot))
        );
        result
    })
}

/// The triangle of `position` in the mesh held by `slot` (`00696a50`).
fn find_triangle(e: &mut Engine, slot: u32, point: u32, arg: u32) -> u16 {
    let mesh = pointer_get(e, slot);
    typed_call!(
        crate::pathing::FAMILY,
        0x0069_6a50,
        crate::pathing::navmesh::triangle_for(
            e,
            crate::word_as(mesh),
            crate::word_as(point),
            crate::word_as(arg)
        )
    )
    .into_ret()
    .u16()
}

/// How many candidates the location's list holds (`0044ddc0`); the list is read again each time.
fn candidate_count(e: &mut Engine, this: Ptr<PathingLocation>) -> u32 {
    let list = word(e, this, NAV_MESHES);
    array_count(e, list)
}

/// The navmesh info at `index` of the location's candidate list.
fn candidate_at(e: &mut Engine, this: Ptr<PathingLocation>, index: u32) -> u32 {
    let list = word(e, this, NAV_MESHES);
    array_pointer(e, list, index)
}

// Typed from 006dd6f0
/// `PathingLocation::ResolveNavMeshInfo`: picks the navmesh and the triangle the location is on. False when there is
/// none.
pub fn path_location_resolve_nav_mesh_info(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    arg: u32,
) -> bool {
    if typed_call!(
        crate::pathing::FAMILY,
        0x006a_9520,
        crate::pathing::location::is_valid(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        return false;
    }
    if word(e, this, NAV_MESH) == 0 && word(e, this, NAV_MESHES) == 0 {
        return false;
    }
    if word(e, this, NAV_MESH) != 0 {
        let info = word(e, this, NAV_MESH);
        if e.call(INFO_IS_DISABLED, &args![info]).bool() {
            return false;
        }
        if e.get(this, PathingLocation::usTriangle) == NO_TRIANGLE {
            with_mesh_pointer(e, |e, slot| {
                let info = word(e, this, NAV_MESH);
                if typed_call!(
                    crate::pathing::FAMILY,
                    0x0069_ad00,
                    crate::pathing::navmesh::resolve(e, crate::word_as(info), crate::word_as(slot))
                )
                .into_ret()
                .bool()
                {
                    let triangle = find_triangle(e, slot, position(this), arg);
                    e.set(this, PathingLocation::usTriangle, triangle);
                }
            });
        }
        return true;
    }

    if typed_call!(
        crate::pathing::FAMILY,
        0x006d_d4f0,
        crate::pathing::location::cell(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        != 0
    {
        let cell = typed_call!(
            crate::pathing::FAMILY,
            0x006d_d4f0,
            crate::pathing::location::cell(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::game_update::FAMILY,
            0x0045_0ff0,
            crate::game_update::cells::cell_is_loaded(e, crate::word_as(cell))
        )
        .into_ret()
        .bool()
        {
            let mut index = 0u32;
            while index < candidate_count(e, this) {
                let taken = with_mesh_pointer(e, |e, slot| {
                    let candidate = candidate_at(e, this, index);
                    if !typed_call!(
                        crate::pathing::FAMILY,
                        0x0069_ad00,
                        crate::pathing::navmesh::resolve(
                            e,
                            crate::word_as(candidate),
                            crate::word_as(slot)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        return false;
                    }
                    let mesh = pointer_get(e, slot);
                    if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, mesh)) {
                        return false;
                    }
                    let triangle = find_triangle(e, slot, position(this), arg);
                    if triangle == NO_TRIANGLE {
                        return false;
                    }
                    let chosen = candidate_at(e, this, index);
                    set_word(e, this, NAV_MESH, chosen);
                    set_word(e, this, NAV_MESHES, 0);
                    e.set(this, PathingLocation::usTriangle, triangle);
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006d_cfe0,
                        crate::pathing::location::set_chosen_by_position(
                            e,
                            crate::word_as(this),
                            1
                        )
                    );
                    true
                });
                if taken {
                    return true;
                }
                index += 1;
            }
            let saved = [
                word(e, this, LOCATION),
                word(e, this, LOCATION + 4),
                word(e, this, LOCATION + 8),
            ];
            let resolved = typed_call!(
                crate::pathing::FAMILY,
                0x006d_dc00,
                crate::pathing::location::resolve_closest(e, crate::word_as(this))
            );
            e.set(this, PathingLocation::usTriangle, NO_TRIANGLE);
            for (i, value) in saved.into_iter().enumerate() {
                set_word(e, this, LOCATION + 4 * crate::crt::small(i), value);
            }
            if resolved {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_cfe0,
                    crate::pathing::location::set_chosen_by_position(e, crate::word_as(this), 1)
                );
            } else {
                let flag = typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_d5a0,
                    crate::pathing::location::chosen_by_position(e, crate::word_as(this))
                );
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_cfe0,
                    crate::pathing::location::set_chosen_by_position(e, crate::word_as(this), flag)
                );
            }
            return resolved;
        }
    }

    // The first candidate whose bounds contain the position.
    let mut next = 0u32;
    while next < candidate_count(e, this) {
        let index = next;
        next += 1;
        let candidate = candidate_at(e, this, index);
        if e.call(INFO_IS_DISABLED, &args![candidate]).bool() {
            continue;
        }
        let bounds = typed_call!(
            crate::ai::FAMILY,
            0x0062_86d0,
            crate::ai::methods::low_process_get_number_of_items_activated(
                e,
                crate::word_as(candidate)
            )
        )
        .into_ret()
        .u32();
        if bounds != 0
            && typed_call!(
                crate::pathing::FAMILY,
                0x0069_bea0,
                crate::pathing::navmesh_bounds::contains(
                    e,
                    crate::word_as(bounds),
                    crate::word_as(position(this))
                )
            )
            .into_ret()
            .bool()
        {
            let chosen = candidate_at(e, this, index);
            set_word(e, this, NAV_MESH, chosen);
            set_word(e, this, NAV_MESHES, 0);
            with_mesh_pointer(e, |e, slot| {
                let info = word(e, this, NAV_MESH);
                if typed_call!(
                    crate::pathing::FAMILY,
                    0x0069_ad00,
                    crate::pathing::navmesh::resolve(e, crate::word_as(info), crate::word_as(slot))
                )
                .into_ret()
                .bool()
                {
                    let triangle = find_triangle(e, slot, position(this), arg);
                    e.set(this, PathingLocation::usTriangle, triangle);
                }
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_cfe0,
                    crate::pathing::location::set_chosen_by_position(e, crate::word_as(this), 1)
                );
            });
            return true;
        }
    }

    // The closest bounds, and the candidate without bounds.
    let mut without_bounds = NOT_FOUND;
    let mut closest_distance: f32 = e.global(FLOAT_MAX);
    let mut closest = NOT_FOUND;
    let mut next = 0u32;
    while next < candidate_count(e, this) {
        let index = next;
        next += 1;
        let candidate = candidate_at(e, this, index);
        if e.call(INFO_IS_DISABLED, &args![candidate]).bool() {
            continue;
        }
        let bounds = typed_call!(
            crate::ai::FAMILY,
            0x0062_86d0,
            crate::ai::methods::low_process_get_number_of_items_activated(
                e,
                crate::word_as(candidate)
            )
        )
        .into_ret()
        .u32();
        if bounds == 0 {
            without_bounds = index;
        } else {
            let distance = e.with_stack(12, |e, offset| {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0069_c070,
                    crate::pathing::navmesh_bounds::offset(
                        e,
                        crate::word_as(bounds),
                        crate::word_as(offset.addr()),
                        crate::word_as(position(this))
                    )
                );
                typed_call!(
                    crate::pathing::FAMILY,
                    0x004a_7290,
                    crate::pathing::point::length_squared(e, crate::word_as(offset.addr()))
                )
                .into_ret()
                .f32()
            });
            if distance < closest_distance {
                closest = index;
                closest_distance = distance;
            }
        }
    }
    let far: f64 = e.global(FAR_DISTANCE);
    if (closest_distance as f64) < far {
        let chosen = candidate_at(e, this, closest);
        set_word(e, this, NAV_MESH, chosen);
        set_word(e, this, NAV_MESHES, 0);
        e.set(this, PathingLocation::usTriangle, NO_TRIANGLE);
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_cfe0,
            crate::pathing::location::set_chosen_by_position(e, crate::word_as(this), 1)
        );
        true
    } else {
        let chosen = candidate_at(e, this, without_bounds);
        set_word(e, this, NAV_MESH, chosen);
        set_word(e, this, NAV_MESHES, 0);
        let neighbours_reach_all = typed_call!(
            crate::pathing::FAMILY,
            0x006d_e490,
            crate::pathing::location::neighbours_reach_all(e, crate::word_as(this))
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_cfe0,
            crate::pathing::location::set_chosen_by_position(
                e,
                crate::word_as(this),
                u32::from(neighbours_reach_all)
            )
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_d5a0,
            crate::pathing::location::chosen_by_position(e, crate::word_as(this))
        ) != 0
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x006d_d6f0,
        path_location_resolve_nav_mesh_info(Ptr<PathingLocation>, u32) -> bool
    )]
}
