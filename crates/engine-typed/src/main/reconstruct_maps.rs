//! The maps of forms to reconstruct when a save loads: `BGSReconstructFormsMap::AddForm`
//! (`00841250`) and the destructors of the maps by cell, sub-block, block and worldspace
//! (`008413a0`, `00841720`, `00841a60`, `00841f00`).

use engine_core::prelude::*;
use engine_core::{args, entry, typed_call, AbiFn};

/// `.?AVBGSReconstructCellsMap@@`
const CELLS_MAP_VTABLE: u32 = 0x0107_e950;
/// `.?AVBGSReconstructCellSubBlocksMap@@`
const SUB_BLOCKS_MAP_VTABLE: u32 = 0x0107_e970;
/// `.?AVBGSReconstructCellBlocksMap@@`
const CELL_BLOCKS_MAP_VTABLE: u32 = 0x0107_e990;
/// `.?AVBGSReconstructWorldSpacesMap@@`
const WORLD_SPACES_MAP_VTABLE: u32 = 0x0107_e9b0;

/// Walks the map (`004b9ba0`, `006b7f20` with a cleared key and value) and runs vtable slot
/// 0 with 1 (the deleting destructor) on every value that is not null.
fn delete_values(e: &mut Engine, this: Ptr) {
    e.with_stack(12, |e, locals| {
        let position_at = locals;
        let key_at = locals.byte_add(4);
        let value_at = locals.byte_add(8);
        let position = typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(position_at.addr(), position);
        while e.mem.u32(position_at.addr()) != 0 {
            e.mem.set_u32(key_at.addr(), 0);
            e.mem.set_u32(value_at.addr(), 0);
            typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(
                    e,
                    crate::word_as(this),
                    crate::word_as(position_at),
                    crate::word_as(key_at),
                    crate::word_as(value_at)
                )
            );
            let value = e.mem.u32(value_at.addr());
            if value != 0 {
                e.vcall(value, 0, &args![1u32]);
            }
        }
    });
}

// Typed from 00841250
/// `BGSReconstructFormsMap::AddForm`: the value under the form's id, or under `form_id` without a
/// form, and the flags its kind needs.
pub fn bgs_reconstruct_forms_map_add_form(
    e: &mut Engine,
    this: Ptr,
    form: u32,
    form_id: u32,
    data: u32,
) {
    let key = if form != 0 {
        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
    } else {
        form_id
    };
    // The exe's locals from EBP-0x20: the form data at EBP-0x18 (+8), the other local at
    // EBP-8 (+0x18).
    e.with_stack(0x20, |e, locals| {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(locals.byte_add(0x18)))
        );
        let made = typed_call!(
            crate::animation::FAMILY,
            0x004b_0680,
            crate::animation::anim_note_receiver::construct_type(
                e,
                crate::word_as(locals.byte_add(8)),
                crate::word_as(form),
                crate::word_as(data)
            )
        )
        .addr();
        let first = e.mem.u32(made);
        let second = e.mem.u32(made + 4);
        typed_call!(
            crate::ai::FAMILY,
            0x0084_4310,
            crate::ai::actor_state::ni_t_map_base_actor_int64_set_at(
                e,
                crate::word_as(this),
                crate::word_as(key),
                crate::word_as(first),
                crate::word_as(second)
            )
        );
    });
    if form == 0 {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0084_1320,
            crate::main_unit::methods::bgs_reconstruct_forms_map_set_offset(
                e,
                crate::word_as(this),
                crate::word_as(6u32)
            )
        );
    } else if e.vcall(form, 0xf0, &args![]).bool() {
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_5450,
            crate::cell_refs::refr_animation::persistent_flag(e, crate::word_as(form))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::main_unit::FAMILY,
                0x0084_1320,
                crate::main_unit::methods::bgs_reconstruct_forms_map_set_offset(
                    e,
                    crate::word_as(this),
                    crate::word_as(2u32)
                )
            );
        } else {
            typed_call!(
                crate::main_unit::FAMILY,
                0x0084_1320,
                crate::main_unit::methods::bgs_reconstruct_forms_map_set_offset(
                    e,
                    crate::word_as(this),
                    crate::word_as(4u32)
                )
            );
        }
    } else if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )
    .into_ret()
    .u32()
        == 0x43
    {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0084_1320,
            crate::main_unit::methods::bgs_reconstruct_forms_map_set_offset(
                e,
                crate::word_as(this),
                crate::word_as(4u32)
            )
        );
    }
}

// Typed from 008413a0
/// Destroys a cells map: its forms maps deleted, then the table.
pub fn fn_008413a0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), CELLS_MAP_VTABLE);
    delete_values(e, this);
    typed_call!(
        crate::ai::FAMILY,
        0x0084_4600,
        crate::ai::operations::ni_t_map_base_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 00841720
/// Destroys a sub-blocks map: its cells maps deleted, then the table.
pub fn fn_00841720(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SUB_BLOCKS_MAP_VTABLE);
    delete_values(e, this);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0084_47e0,
        crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_destruct(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 00841a60
/// Destroys a blocks map: its sub-blocks maps deleted, then the table. The map at `+0x10` stays.
pub fn fn_00841a60(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), CELL_BLOCKS_MAP_VTABLE);
    delete_values(e, this);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0084_48e0,
        crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_destruct_2(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 00841f00
/// Destroys a worldspaces map: its blocks maps deleted, then the table.
pub fn fn_00841f00(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), WORLD_SPACES_MAP_VTABLE);
    delete_values(e, this);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0084_49e0,
        crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_destruct_3(
            e,
            crate::word_as(this)
        )
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0084_1250,
            bgs_reconstruct_forms_map_add_form(Ptr, u32, u32, u32)
        ),
        entry!(0x0084_13a0, fn_008413a0(Ptr)),
        entry!(0x0084_1720, fn_00841720(Ptr)),
        entry!(0x0084_1a60, fn_00841a60(Ptr)),
        entry!(0x0084_1f00, fn_00841f00(Ptr)),
    ]
}
