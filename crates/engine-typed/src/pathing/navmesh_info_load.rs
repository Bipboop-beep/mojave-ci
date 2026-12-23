//! The navmesh info map read from a plugin (`006b5d80`).

use engine_core::prelude::*;
use engine_core::{args, entry, typed_call, AbiFn};

/// The name of the source file the game gives its timers and reports.
const SOURCE_FILE_NAME: u32 = 0x0106_bcc8;
/// The form's virtual slot (byte offset) given the editor id.
const SLOT_SET_EDITOR_ID: u32 = 0x134;
/// The form's virtual slot (byte offset) that reads the bounds chunk.
const SLOT_LOAD_BOUNDS: u32 = 0xe0;

/// Reads the current chunk into the shared buffer (grown when the chunk is
/// larger, signed comparison): returns the chunk size.
fn read_into_buffer(e: &mut Engine, file: Ptr, buffer: &mut u32, capacity: &mut i32) -> u32 {
    let size = typed_call!(
        crate::forms::FAMILY,
        0x0040_1660,
        crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
    )
    .into_ret()
    .u32();
    if size as i32 > *capacity {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(*buffer))
        );
        *capacity = size as i32;
        *buffer = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(*capacity as u32))
        )
        .into_ret()
        .u32();
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0047_2890,
        crate::forms::plugin_loading::read_sized_chunk(
            e,
            crate::word_as(file),
            crate::word_as(*buffer),
            crate::word_as(size)
        )
    );
    size
}

// Typed from 006b5d80
/// The `NavMeshInfoMap` record's loader, chunk by chunk. A record of another type leaves its
/// buffer allocated, as in the game.
pub fn fn_006b5d80(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let base = this.addr();
    // Frame locals whose addresses the calls get: the scope object, the
    // version word, the map walk's iterator, key and value, the found info,
    // the NVCI id, the held navmesh pointer and the three arrays.
    e.with_stack(0x70, |e, frame| {
        let f = frame.addr();
        let scope = f;
        let version = f + 4;
        let (it, key, value) = (f + 8, f + 0xc, f + 0x10);
        let found = f + 0x14;
        let id = f + 0x18;
        let mesh_pointer = f + 0x20;
        let (first, second, third) = (f + 0x30, f + 0x40, f + 0x50);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(scope),
                crate::word_as(0x2eu32),
                crate::word_as(1u32),
                crate::word_as(SOURCE_FILE_NAME),
                crate::word_as(0x5cu32)
            )
        );
        if e.mem.u8(base + 0x3c) != 0 {
            let info_map = base + 0x1c;
            let start = typed_call!(
                crate::scene::FAMILY,
                0x004b_9ba0,
                crate::scene::maths::map_first(e, crate::word_as(info_map))
            )
            .into_ret()
            .u32();
            e.mem.set_u32(it, start);
            while e.mem.u32(it) != 0 {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006b_7f20,
                    crate::pathing::navmesh_info_map::map_step(
                        e,
                        crate::word_as(info_map),
                        crate::word_as(it),
                        crate::word_as(key),
                        crate::word_as(value)
                    )
                );
                let mut index: u32 = 0;
                loop {
                    let array = e.mem.u32(value).wrapping_add(0x44);
                    if index >= typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array)) {
                        break;
                    }
                    let element = typed_call!(
                        leaf::FAMILY,
                        0x0087_7a30,
                        leaf::array_element(e, array, index)
                    );
                    let form = e.mem.u32(element);
                    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
                    let array = e.mem.u32(value).wrapping_add(0x44);
                    let element = typed_call!(
                        leaf::FAMILY,
                        0x0087_7a30,
                        leaf::array_element(e, array, index)
                    );
                    e.mem.set_u32(element, form_id);
                    index = index.wrapping_add(1);
                }
            }
            e.mem.set_u8(base + 0x3c, 0);
        }
        let mut capacity: i32 = 0x9b0;
        let mut buffer = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(capacity as u32))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::forms::FAMILY,
            0x0047_2660,
            crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
        )
        .into_ret()
        .u8()
            != 0x38
        {
            typed_call!(
                crate::scene::FAMILY,
                0x0040_4ee0,
                crate::scene::helpers::scope_leave(e, crate::word_as(scope))
            );
            return false;
        }
        // The form's own id, kept in a local the loader never reads again.
        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5110,
            crate::forms::tesform::load_form(e, crate::word_as(this), crate::word_as(file))
        );
        e.mem.set_u32(version, 1);
        loop {
            match typed_call!(
                crate::forms::FAMILY,
                0x0047_26b0,
                crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
            )
            .into_ret()
            .u32()
            {
                // NVCI
                0x4943_564e => {
                    read_into_buffer(e, file, &mut buffer, &mut capacity);
                    let word = e.mem.u32(buffer);
                    e.mem.set_u32(id, word);
                    if typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1680,
                        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                            e,
                            crate::word_as(file)
                        )
                    )
                    .into_ret()
                    .u8()
                        != 0
                    {
                        typed_call!(
                            crate::crt::FAMILY,
                            0x0040_1080,
                            crate::crt::game_wrappers::swap_word_in_place(
                                e,
                                crate::word_as(id),
                                crate::word_as(0u32)
                            )
                        );
                    }
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0048_5d50,
                        crate::forms::tesform::add_compile_index(
                            e,
                            crate::word_as(id),
                            crate::word_as(file)
                        )
                    );
                    let data = buffer.wrapping_add(4);
                    let info_id = e.mem.u32(id);
                    if typed_call!(
                        crate::dispatch::FAMILY,
                        0x0085_3130,
                        crate::dispatch::refs::map_lookup(
                            e,
                            crate::word_as(base + 0x1c),
                            crate::word_as(info_id),
                            crate::word_as(found)
                        )
                    )
                    .into_ret()
                    .u8()
                        == 0
                    {
                        typed_call!(
                            crate::scene::FAMILY,
                            0x0040_4ee0,
                            crate::scene::helpers::scope_leave(e, crate::word_as(scope))
                        );
                        return false;
                    }
                    let level = e.mem.i32(version);
                    if level >= 5 {
                        let info = e.mem.u32(found);
                        typed_call!(
                            crate::pathing::FAMILY,
                            0x006b_51a0,
                            crate::pathing::path_messages::nav_mesh_info_set_from_portal_chunk(
                                e,
                                crate::word_as(info),
                                crate::word_as(data),
                                crate::word_as(file),
                                crate::word_as(level as u32)
                            )
                        );
                    }
                }
                // EDID
                0x4449_4445 => {
                    let size = typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1660,
                        crate::forms::records::get_tes_file_m_actual_chunk_size(
                            e,
                            crate::word_as(file)
                        )
                    )
                    .into_ret()
                    .u32();
                    e.with_stack(size, |e, editor_id| {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0047_2890,
                            crate::forms::plugin_loading::read_sized_chunk(
                                e,
                                crate::word_as(file),
                                crate::word_as(editor_id),
                                crate::word_as(0x200u32)
                            )
                        );
                        e.vcall(base, SLOT_SET_EDITOR_ID, &args![editor_id]);
                    });
                }
                // OBND
                0x444e_424f => {
                    e.vcall(base, SLOT_LOAD_BOUNDS, &args![file]);
                }
                // NVMI
                0x494d_564e => {
                    read_into_buffer(e, file, &mut buffer, &mut capacity);
                    let block = typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1000,
                        crate::crt::crt_a::operator_new(e, crate::word_as(0x5cu32))
                    )
                    .into_ret()
                    .u32();
                    let info = if block != 0 {
                        typed_call!(
                            crate::pathing::FAMILY,
                            0x006b_46a0,
                            crate::pathing::navmesh::info_new(e, crate::word_as(block))
                        )
                        .addr()
                    } else {
                        0
                    };
                    let level = e.mem.u32(version);
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006b_4b50,
                        crate::pathing::loadsave::load_fixed_part(
                            e,
                            crate::word_as(info),
                            crate::word_as(buffer),
                            crate::word_as(file),
                            crate::word_as(level)
                        )
                    );
                    let info_key = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, info));
                    let existing = typed_call!(
                        crate::pathing::FAMILY,
                        0x0069_3d70,
                        crate::pathing::navmesh::reference_by_id(
                            e,
                            crate::word_as(this),
                            crate::word_as(info_key)
                        )
                    )
                    .into_ret()
                    .u32();
                    if existing != 0 {
                        typed_call!(
                            crate::extra_data::FAMILY,
                            0x0042_fb00,
                            crate::extra_data::arrays::navmesh_ptr_null(
                                e,
                                crate::word_as(mesh_pointer)
                            )
                        );
                        let held = typed_call!(
                            crate::pathing::FAMILY,
                            0x0069_0860,
                            crate::pathing::navmesh_records::info_get_mesh(
                                e,
                                crate::word_as(existing),
                                crate::word_as(mesh_pointer)
                            )
                        )
                        .into_ret()
                        .u8();
                        typed_call!(
                            crate::dispatch::FAMILY,
                            0x0069_aee0,
                            crate::dispatch::refs::order_array_new(e, crate::word_as(first))
                        );
                        typed_call!(
                            crate::dispatch::FAMILY,
                            0x0069_aee0,
                            crate::dispatch::refs::order_array_new(e, crate::word_as(second))
                        );
                        typed_call!(
                            crate::scripts::FAMILY,
                            0x005e_04c0,
                            crate::scripts::operations::tesscriptfunctions_construct_6(
                                e,
                                crate::word_as(third)
                            )
                        );
                        typed_call!(
                            crate::pathing::FAMILY,
                            0x006e_5330,
                            crate::pathing::covered_move::uint_array_copy_to(
                                e,
                                crate::word_as(existing + 0x24),
                                crate::word_as(first)
                            )
                        );
                        typed_call!(
                            crate::pathing::FAMILY,
                            0x006e_5330,
                            crate::pathing::covered_move::uint_array_copy_to(
                                e,
                                crate::word_as(existing + 0x34),
                                crate::word_as(second)
                            )
                        );
                        typed_call!(
                            crate::pathing::FAMILY,
                            0x006e_5330,
                            crate::pathing::covered_move::uint_array_copy_to(
                                e,
                                crate::word_as(existing + 0x44),
                                crate::word_as(third)
                            )
                        );
                        typed_call!(
                            crate::pathing::FAMILY,
                            0x006b_5ab0,
                            crate::pathing::path_messages::copy_mesh_info(
                                e,
                                crate::word_as(info),
                                crate::word_as(existing)
                            )
                        );
                        if held != 0 {
                            let mesh = typed_call!(
                                leaf::FAMILY,
                                0x0055_9450,
                                leaf::word_at_0(e, mesh_pointer)
                            );
                            typed_call!(
                                crate::io_tasks::FAMILY,
                                0x005a_8040,
                                crate::io_tasks::fn_005a8040(
                                    e,
                                    crate::word_as(existing),
                                    crate::word_as(mesh)
                                )
                            );
                        }
                        typed_call!(
                            crate::pathing::FAMILY,
                            0x006e_5330,
                            crate::pathing::covered_move::uint_array_copy_to(
                                e,
                                crate::word_as(first),
                                crate::word_as(existing + 0x24)
                            )
                        );
                        typed_call!(
                            crate::pathing::FAMILY,
                            0x006e_5330,
                            crate::pathing::covered_move::uint_array_copy_to(
                                e,
                                crate::word_as(second),
                                crate::word_as(existing + 0x34)
                            )
                        );
                        typed_call!(
                            crate::pathing::FAMILY,
                            0x006e_5330,
                            crate::pathing::covered_move::uint_array_copy_to(
                                e,
                                crate::word_as(third),
                                crate::word_as(existing + 0x44)
                            )
                        );
                        if info != 0 {
                            typed_call!(
                                crate::pathing::FAMILY,
                                0x006b_6390,
                                crate::pathing::path_messages::nav_mesh_info_destructor(
                                    e,
                                    crate::word_as(info),
                                    crate::word_as(1u32)
                                )
                            );
                        }
                        typed_call!(
                            crate::scripts::FAMILY,
                            0x005e_04f0,
                            crate::scripts::operations::bs_simple_array_destruct(
                                e,
                                crate::word_as(third)
                            )
                        );
                        typed_call!(
                            crate::dispatch::FAMILY,
                            0x0069_af10,
                            crate::dispatch::refs::info_array_drop(e, crate::word_as(second))
                        );
                        typed_call!(
                            crate::dispatch::FAMILY,
                            0x0069_af10,
                            crate::dispatch::refs::info_array_drop(e, crate::word_as(first))
                        );
                        typed_call!(
                            crate::extra_data::FAMILY,
                            0x0042_fa40,
                            crate::extra_data::arrays::navmesh_ptr_drop(
                                e,
                                crate::word_as(mesh_pointer)
                            )
                        );
                    } else {
                        let info_key =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, info));
                        typed_call!(
                            crate::save::FAMILY,
                            0x0084_4700,
                            crate::save::refs::set_at(
                                e,
                                crate::word_as(base + 0x1c),
                                crate::word_as(info_key),
                                crate::word_as(info)
                            )
                        );
                    }
                }
                // NVER
                0x5245_564e => {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(version),
                            crate::word_as(0u32)
                        )
                    );
                    if typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1680,
                        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                            e,
                            crate::word_as(file)
                        )
                    )
                    .into_ret()
                    .u8()
                        != 0
                    {
                        typed_call!(
                            crate::crt::FAMILY,
                            0x0040_1080,
                            crate::crt::game_wrappers::swap_word_in_place(
                                e,
                                crate::word_as(version),
                                crate::word_as(0u32)
                            )
                        );
                    }
                    if e.mem.i32(version) < 5 {
                        e.mem.set_u8(base + 0x18, 1);
                    }
                }
                _ => {}
            }
            if typed_call!(
                crate::forms::FAMILY,
                0x0047_26f0,
                crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
            )
            .into_ret()
            .u8()
                == 0
            {
                break;
            }
        }
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(buffer))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(scope))
        );
        true
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x006b_5d80, fn_006b5d80(Ptr, Ptr) -> bool)]
}
