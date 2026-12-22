//! A navmesh info filled again from its navmesh (`006b5560`).

use engine_core::prelude::*;
use engine_core::{entry, typed_call, AbiFn};
const POINT_011F426C: u32 = 0x011f_426c;

/// The reference-matching step of `006b5560` for one entry whose reference
/// is at `reference` (the entry's `+4`): whether the entry's word is added.
fn keep_entry(e: &mut Engine, this: u32, reference: u32, flag: bool, local: u32) -> bool {
    let mut keep = true;
    let target = e.mem.u32(reference);
    if !typed_call!(
        crate::pathing::FAMILY,
        0x0069_0860,
        crate::pathing::navmesh_records::info_get_mesh(
            e,
            crate::word_as(target),
            crate::word_as(local)
        )
    )
    .into_ret()
    .bool()
    {
        return false;
    }
    let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, local));
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, object)) {
        return false;
    }
    if flag {
        let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this + 0x24));
        let mut index = 0u32;
        while index < count {
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, this + 0x24, index)
            );
            if e.mem.u32(slot) == e.mem.u32(reference) {
                typed_call!(
                    crate::ai::FAMILY,
                    0x009a_4320,
                    crate::ai::methods::bs_simple_array_body_part_move_items(
                        e,
                        crate::word_as(this + 0x24),
                        crate::word_as(index),
                        crate::word_as(1u32)
                    )
                );
                break;
            }
            index += 1;
        }
        let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this + 0x34));
        let mut index = 0u32;
        while index < count {
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, this + 0x34, index)
            );
            if e.mem.u32(slot) == e.mem.u32(reference) {
                keep = false;
                break;
            }
            index += 1;
        }
    } else {
        let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this + 0x24));
        let mut index = 0u32;
        while index < count {
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, this + 0x24, index)
            );
            if e.mem.u32(slot) == e.mem.u32(reference) {
                keep = false;
                break;
            }
            index += 1;
        }
    }
    keep
}

// Typed from 006b5560
/// Rebuilds a navmesh info from its navmesh: its ids, the neighbours over its linked edges in two
/// arrays (by the triangle's flag), its cell key, the mean of its vertices and the share of
/// flagged triangles.
pub fn fn_006b5560(e: &mut Engine, this: Ptr, nav_mesh: Ptr) {
    let base = this.addr();
    let mesh = nav_mesh.addr();

    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, mesh));
    e.mem.set_u32(base, id);
    let parent = typed_call!(
        crate::pathing::FAMILY,
        0x0068_ef70,
        crate::pathing::navmesh::parent_space(e, crate::word_as(mesh))
    )
    .into_ret()
    .u32();
    e.mem.set_u32(base + 0x1c, parent);
    let parent = typed_call!(
        crate::pathing::FAMILY,
        0x0068_ef70,
        crate::pathing::navmesh::parent_space(e, crate::word_as(mesh))
    )
    .into_ret()
    .u32();
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, parent));
    e.mem.set_u32(base + 4, id);
    for array in [0x24, 0x34, 0x44] {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0084_54f0,
            crate::dispatch::refs::array_clear(
                e,
                crate::word_as(base + array),
                crate::word_as(1u32)
            )
        );
    }
    e.mem.set_u32(base + 8, 0);
    if e.mem.u32(base + 0x58) != 0 {
        let extra = e.mem.u32(base + 0x58);
        if extra != 0 {
            typed_call!(
                crate::pathing::FAMILY,
                0x006b_4850,
                crate::pathing::loadsave::scalar_delete(
                    e,
                    crate::word_as(extra),
                    crate::word_as(1u32)
                )
            );
        }
        e.mem.set_u32(base + 0x58, 0);
    }
    if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, mesh)) {
        typed_call!(
            crate::pathing::FAMILY,
            0x0069_3ef0,
            crate::pathing::navmesh_loadsave::info_flag_10(
                e,
                crate::word_as(this),
                crate::word_as(1u32)
            )
        );
    }

    let items = typed_call!(
        crate::pathing::FAMILY,
        0x0055_8200,
        crate::pathing::navmesh::triangle_count(e, crate::word_as(mesh))
    )
    .into_ret()
    .u32();
    // The local `[EBP-0x34]` the reference fills.
    e.with_stack(4, |e, local| {
        let local = local.addr();
        let mut index = 0u32;
        while index < items {
            let item = typed_call!(
                crate::pathing::FAMILY,
                0x0055_82f0,
                crate::pathing::navmesh::triangle(
                    e,
                    crate::word_as(mesh),
                    crate::word_as(index & 0xffff)
                )
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::pathing::FAMILY,
                0x0069_0e10,
                crate::pathing::triangle::has_edge_info(e, crate::word_as(item))
            )
            .into_ret()
            .bool()
            {
                let flag = typed_call!(
                    crate::pathing::FAMILY,
                    0x0069_3b70,
                    crate::pathing::navmesh::flag_40(e, crate::word_as(item))
                )
                .into_ret()
                .bool();
                let mut n = 0i32;
                while n < 3 {
                    if typed_call!(
                        crate::pathing::FAMILY,
                        0x0068_f1d0,
                        crate::pathing::navmesh::edge_flag(
                            e,
                            crate::word_as(item),
                            crate::word_as(n)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        let link = typed_call!(
                            crate::pathing::FAMILY,
                            0x0068_f2c0,
                            crate::pathing::navmesh::link(
                                e,
                                crate::word_as(item),
                                crate::word_as(n)
                            )
                        )
                        .into_ret()
                        .u16();
                        let entry = typed_call!(
                            crate::pathing::FAMILY,
                            0x0069_3d30,
                            crate::pathing::navmesh::edge_info_at(
                                e,
                                crate::word_as(mesh),
                                crate::word_as(u32::from(link))
                            )
                        )
                        .into_ret()
                        .u32();
                        let reference = entry.wrapping_add(4);
                        if typed_call!(
                            crate::pathing::FAMILY,
                            0x0069_e090,
                            crate::pathing::pov::ref_is_set(e, crate::word_as(reference))
                        )
                        .into_ret()
                        .bool()
                        {
                            typed_call!(
                                crate::extra_data::FAMILY,
                                0x0042_fb00,
                                crate::extra_data::arrays::navmesh_ptr_null(
                                    e,
                                    crate::word_as(local)
                                )
                            );
                            if keep_entry(e, base, reference, flag, local) {
                                let array = if flag { 0x34 } else { 0x24 };
                                typed_call!(
                                    crate::ai::FAMILY,
                                    0x007c_b2e0,
                                    crate::ai::components::hitdata_update_array_reserve_slot(
                                        e,
                                        crate::word_as(base + array),
                                        crate::word_as(reference)
                                    )
                                );
                            }
                            typed_call!(
                                crate::extra_data::FAMILY,
                                0x0042_fa40,
                                crate::extra_data::arrays::navmesh_ptr_drop(
                                    e,
                                    crate::word_as(local)
                                )
                            );
                        }
                    }
                    n += 1;
                }
            }
            index += 1;
        }
    });

    let flags = e.mem.u32(base + 8);
    if items == 0 {
        e.mem.set_u32(base + 8, flags | 8);
    } else {
        e.mem.set_u32(base + 8, flags & 0xffff_fff7);
    }

    let words = typed_call!(
        crate::pathing::FAMILY,
        0x006b_5a90,
        crate::pathing::path_messages::bounds_array_count(e, crate::word_as(nav_mesh))
    )
    .into_ret()
    .u32();
    let mut index = 0u32;
    while index < words {
        let word = typed_call!(
            crate::pathing::FAMILY,
            0x0068_f6b0,
            crate::pathing::navmesh::door_portal(
                e,
                crate::word_as(mesh),
                crate::word_as(index & 0xffff)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::ai::FAMILY,
            0x007c_b2e0,
            crate::ai::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(base + 0x44),
                crate::word_as(word)
            )
        );
        index += 1;
    }

    let cell = typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(mesh))
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_ddd0,
        crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
    )
    .into_ret()
    .u32()
        != 0
    {
        let cell = typed_call!(
            crate::forms::FAMILY,
            0x0059_bb30,
            crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(mesh))
        )
        .into_ret()
        .u32();
        let y = typed_call!(
            crate::game_update::FAMILY,
            0x0054_4c60,
            crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
        )
        .into_ret()
        .u32();
        let cell = typed_call!(
            crate::forms::FAMILY,
            0x0059_bb30,
            crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(mesh))
        )
        .into_ret()
        .u32();
        let x = typed_call!(
            crate::game_update::FAMILY,
            0x0054_4c30,
            crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
        )
        .into_ret()
        .u32();
        let grid = typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_7410,
            crate::cell_refs::methods::tesworldspace_get_shift(
                e,
                crate::word_as(x),
                crate::word_as(y)
            )
        )
        .into_ret()
        .u32();
        e.mem.set_u32(base + 0xc, grid);
    } else {
        e.mem.set_u32(base + 0xc, 0);
    }

    for offset in [0, 4, 8] {
        let word = e.global::<u32>(POINT_011F426C + offset);
        e.mem.set_u32(base + 0x10 + offset, word);
    }
    let others = typed_call!(
        crate::ai::FAMILY,
        0x0099_0a60,
        crate::ai::methods::combatgroupstrategy_melee_members(e, crate::word_as(mesh))
    )
    .into_ret()
    .u32();
    if others > 0 {
        let mut index = 0u32;
        while index < others {
            let other = typed_call!(
                crate::pathing::FAMILY,
                0x0068_f0a0,
                crate::pathing::navmesh::vertex_point(
                    e,
                    crate::word_as(mesh),
                    crate::word_as(index & 0xffff)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::pathing::FAMILY,
                0x0063_c8a0,
                crate::pathing::point::add_to(
                    e,
                    crate::word_as(base + 0x10),
                    crate::word_as(other)
                )
            );
            index += 1;
        }
        // `FILD qword` of the count (high word 0), `FSTP float`.
        let count = x87_store32(f64::from(others));
        typed_call!(
            crate::animation::FAMILY,
            0x0049_41c0,
            crate::animation::anim_object::vector_scale_inverse(
                e,
                crate::word_as(base + 0x10),
                crate::word_as(count)
            )
        );
    }

    let items = typed_call!(
        crate::pathing::FAMILY,
        0x0055_8200,
        crate::pathing::navmesh::triangle_count(e, crate::word_as(mesh))
    )
    .into_ret()
    .u32();
    if items != 0 {
        let mut matched = 0u32;
        let mut index = 0u32;
        while index < items {
            let item = typed_call!(
                crate::pathing::FAMILY,
                0x0055_82f0,
                crate::pathing::navmesh::triangle(
                    e,
                    crate::word_as(mesh),
                    crate::word_as(index & 0xffff)
                )
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::pathing::FAMILY,
                0x0069_3b70,
                crate::pathing::navmesh::flag_40(e, crate::word_as(item))
            )
            .into_ret()
            .bool()
            {
                matched = matched.wrapping_add(1);
            }
            index += 1;
        }
        let share = x87_store32(x87_div(f64::from(matched), f64::from(items)));
        typed_call!(
            crate::dispatch::FAMILY,
            0x0069_3d50,
            crate::dispatch::refs::set_hour(
                e,
                crate::word_as(this),
                crate::word_as(x87_quiet_bits(share))
            )
        );
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(1u32))
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x006b_5560, fn_006b5560(Ptr, Ptr))]
}
