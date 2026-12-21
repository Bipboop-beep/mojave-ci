//! `TESRecipe` lifecycle/record/copy/compare (`005a80a0`..`005a8910`), `BGSRagdoll::Copy` and
//! `Compare` (`005eeb70`..`005eec60`), and `BSSimpleArray` constructors, destructors, indexing,
//! and resize (`005eeda0`..`005ef010`).
//!
//! No floating-point operations are present in these functions.

use super::super::{
    actor_forms, component_queries, components, conditions, fields, form_components, lifecycle,
    load_screen, methods, operations, plugin_loading, records, run_005e, tesform, FAMILY,
};
use super::creature_notes_misc::word_at_24;
use crate::{
    ai, crt, dispatch, extra_data, havok, interface, io_tasks, multibound, pathing, save, scene,
    scripts, sky,
};
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// RTTI type descriptors.
const RTTI_TES_FORM: u32 = 0x0118_3028;
const RTTI_TES_RECIPE: u32 = 0x0118_64b0;
const RTTI_BGS_RAGDOLL: u32 = 0x0118_614c;

/// Non-native callees kept as `e.call`.
const LIST_COUNT: u32 = 0x005a_e380;

/// Recipe record tags.
const TAG_EDID: u32 = 0x4449_4445;
const TAG_OBND: u32 = 0x444e_424f;
const TAG_FULL: u32 = 0x4c4c_5546;
const TAG_DATA: u32 = 0x4154_4144;
const TAG_CTDA: u32 = 0x4144_5443;
const TAG_RCIL: u32 = 0x4c49_4352;
const TAG_RCOD: u32 = 0x444f_4352;
const TAG_RCQY: u32 = 0x5951_4352;

/// `BSSimpleArray` vtable addresses.
const VTABLE_STRING_ARRAY: u32 = 0x0104_72d0;
const VTABLE_SHORT_ARRAY: u32 = 0x0104_72e4;
const VTABLE_LEG_ARRAY: u32 = 0x0104_72f8;

/// Element size of `FootIK_Leg_DATA`.
const LEG_ELEMENT_SIZE: u32 = 0x38;

/// `BSSimpleArray` field offsets.
const ARRAY_BUFFER: u32 = 0x04;
const ARRAY_SIZE: u32 = 0x08;
const ARRAY_RESERVED: u32 = 0x0c;

/// Allocates and constructs an 8-byte recipe entry (`00401000` + `005a7be0`).
fn alloc_recipe_entry(e: &mut Engine) -> u32 {
    let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 8));
    if block.is_null() {
        0
    } else {
        typed_call!(
            FAMILY,
            0x005a_7be0,
            load_screen::recipe_entry_construct(e, block)
        )
        .addr()
    }
}

/// Reads a 4-byte form ID chunk and adjusts its compile index for `this`.
fn read_recipe_form_id(e: &mut Engine, this: Ptr, file: Ptr) -> u32 {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        typed_call!(
            FAMILY,
            0x0047_27f0,
            operations::tes_file_get_chunk_data(e, file, slot)
        );
        let owner = typed_call!(
            FAMILY,
            0x0048_4e60,
            tesform::get_file(e, this.addr(), -1i32)
        );
        typed_call!(
            FAMILY,
            0x0048_5d50,
            tesform::add_compile_index(e, slot.addr(), owner)
        );
        e.mem.u32(slot.addr())
    })
}

#[inline]
fn recipe_conditions(e: &mut Engine, recipe: u32) -> u32 {
    typed_call!(
        pathing::FAMILY,
        0x006a_9540,
        pathing::search::at_34(e, Ptr::new(recipe))
    )
}

#[inline]
fn recipe_inputs_list(e: &mut Engine, recipe: Ptr) -> u32 {
    typed_call!(
        multibound::FAMILY,
        0x005a_8080,
        multibound::getters::address_3c(e, recipe)
    )
}

#[inline]
fn recipe_outputs_list(e: &mut Engine, recipe: Ptr) -> u32 {
    typed_call!(
        scripts::FAMILY,
        0x005d_43c0,
        scripts::fields::tesscriptfunctions_member_address_at_44(e, recipe.addr())
    )
}

#[inline]
fn cast_to_recipe(e: &mut Engine, form: Ptr) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, form.addr(), 0, RTTI_TES_FORM, RTTI_TES_RECIPE, 0)
    )
}

/// Emits `tag` (form ID) and `RCQY` (quantity) chunks for each non-null entry in `list`.
fn save_recipe_entries(e: &mut Engine, list: u32, tag: u32) {
    let mut node = list;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(slot);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        let form = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry));
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        typed_call!(
            FAMILY,
            0x0048_5910,
            tesform::add_chunk_word(e, tag, form_id)
        );
        let qty = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
        typed_call!(
            FAMILY,
            0x0048_5910,
            tesform::add_chunk_word(e, TAG_RCQY, qty)
        );
    }
}

/// Empties `this`'s list and appends deep-copied entries from `source`'s list.
fn copy_recipe_list(e: &mut Engine, this: Ptr, source: u32, list_of: fn(&mut Engine, Ptr) -> u32) {
    loop {
        let list = list_of(e, this);
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            break;
        }
        let list = list_of(e, this);
        typed_call!(
            sky::FAMILY,
            0x0063_f7b0,
            sky::runs::pop_first_node(e, Ptr::new(list))
        );
    }
    let mut node = list_of(e, Ptr::new(source));
    e.with_stack(4, |e, slot| {
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let item_ptr = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let entry = e.mem.u32(item_ptr);
            let copy = alloc_recipe_entry(e);
            e.mem.set_u32(slot.addr(), copy);
            let copy = e.mem.u32(slot.addr());
            let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
            typed_call!(
                save::FAMILY,
                0x0053_7e90,
                save::unloaded_form_buffer::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
                    e,
                    crate::word_as(copy),
                    first
                )
            );
            let second = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry));
            let copy = e.mem.u32(slot.addr());
            typed_call!(
                ai::FAMILY,
                0x006e_cd40,
                ai::fields::combatprocedureattackmelee_write_u32_at_4(e, Ptr::new(copy), second)
            );
            let list = list_of(e, this);
            typed_call!(
                ai::FAMILY,
                0x0090_5820,
                ai::actor_state::highprocess_update_operator_new(e, Ptr::new(list), slot)
            );
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    });
}

/// Compares two recipe entry lists node by node (`005a7c00`), returning `true` on difference.
fn recipe_lists_differ(
    e: &mut Engine,
    this: Ptr,
    other: u32,
    list_of: fn(&mut Engine, Ptr) -> u32,
) -> bool {
    let mut mine = list_of(e, this);
    let mut theirs = list_of(e, Ptr::new(other));
    while theirs != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, theirs)) {
        if mine == 0 || typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, mine)) {
            return true;
        }
        let my_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, mine));
        let my_entry = e.mem.u32(my_slot);
        let their_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, theirs));
        let their_entry = e.mem.u32(their_slot);
        if typed_call!(
            FAMILY,
            0x005a_7c00,
            load_screen::words_differ(e, Ptr::new(my_entry), their_entry)
        ) {
            return true;
        }
        theirs = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, theirs));
        mine = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, mine));
    }
    false
}

// Typed from 005a80a0
/// Clears `TESRecipe`: empties conditions and all three item lists, then resets skill, level,
/// category, and subcategory fields.
pub fn recipe_clear(e: &mut Engine, this: Ptr) {
    let conds = recipe_conditions(e, this.addr());
    typed_call!(FAMILY, 0x0068_0fe0, conditions::clear(e, conds));
    let list = recipe_inputs_list(e, this);
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, Ptr::new(list))
    );
    let list = recipe_outputs_list(e, this);
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, Ptr::new(list))
    );
    let list = typed_call!(
        scripts::FAMILY,
        0x005d_43e0,
        scripts::commands::fn_005d43e0(e, this.addr())
    );
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, Ptr::new(list))
    );
    typed_call!(
        dispatch::FAMILY,
        0x0070_37c0,
        dispatch::refs::set_date(e, this, u32::MAX)
    );
    typed_call!(
        FAMILY,
        0x0061_cc40,
        records::set_tes_response_p_next(e, this, 0)
    );
    typed_call!(
        io_tasks::FAMILY,
        0x005a_8040,
        io_tasks::fn_005a8040(e, this, 0u32)
    );
    typed_call!(
        ai::FAMILY,
        0x005a_8060,
        ai::lifecycle::low_process_set_number_of_items_activated(e, this, 0i32)
    );
}

// Typed from 005a8110
/// `TESRecipe::Load`: clears the form via vtable `+0x18`, verifies form type `0x6a`, loads the
/// base form and all recipe chunks (`EDID`, `OBND`, `FULL`, `DATA`, `CTDA`, `RCIL`, `RCOD`,
/// `RCQY`), and appends populated entries to the input or output list.
pub fn recipe_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let base = this.addr();
    let form_type = typed_call!(
        FAMILY,
        0x0047_2660,
        operations::tes_file_get_tes_form(e, file)
    );
    e.vcall(base, 0x18, &args![]);
    if (form_type & 0xff) != 0x6a {
        return false;
    }
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, base, file.addr())
    );
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, base, false));
    e.with_stack(4, |e, entry_slot| {
        let entry = entry_slot.addr();
        e.mem.set_u32(entry, 0);
        let mut form_id = 0u32;
        let mut is_rcod = false;
        loop {
            let chunk = typed_call!(FAMILY, 0x0047_26b0, operations::tes_file_get_tes_chunk(e, file));
            if chunk == 0 {
                break;
            }
            match chunk {
                TAG_RCOD => {
                    is_rcod = true;
                    let new_node = alloc_recipe_entry(e);
                    e.mem.set_u32(entry, new_node);
                    form_id = read_recipe_form_id(e, this, file);
                }
                TAG_EDID => {
                    let size = typed_call!(
                        FAMILY,
                        0x0040_1660,
                        records::get_tes_file_m_actual_chunk_size(e, file)
                    );
                    e.with_stack((size.wrapping_add(15) & !15).max(16), |e, text| {
                        typed_call!(
                            FAMILY,
                            0x0047_2890,
                            plugin_loading::read_sized_chunk(
                                e,
                                crate::word_as(file),
                                text,
                                0x200
                            )
                        );
                        e.vcall(base, 0x134, &args![text]);
                    });
                }
                TAG_CTDA => {
                    let conds = recipe_conditions(e, base);
                    typed_call!(
                        scripts::FAMILY,
                        0x0068_0960,
                        scripts::condition::condition_load(e, Ptr::new(conds), file)
                    );
                }
                TAG_DATA => {
                    typed_call!(
                        FAMILY,
                        0x0048_61f0,
                        tesform::load_data(e, base, file.addr(), base.wrapping_add(0x24), 0x10)
                    );
                    if typed_call!(
                        FAMILY,
                        0x0040_1680,
                        lifecycle::tes_file_get_b_must_endian_convert(e, file)
                    ) != 0
                    {
                        typed_call!(
                            extra_data::FAMILY,
                            0x0041_4220,
                            extra_data::records::swap_four_words(e, base.wrapping_add(0x24))
                        );
                    }
                }
                TAG_OBND => {
                    e.vcall(base, 0xe0, &args![file]);
                }
                TAG_RCIL => {
                    is_rcod = false;
                    let new_node = alloc_recipe_entry(e);
                    e.mem.set_u32(entry, new_node);
                    form_id = read_recipe_form_id(e, this, file);
                }
                TAG_FULL => {
                    let full = if this.is_null() {
                        0
                    } else {
                        base.wrapping_add(0x18)
                    };
                    typed_call!(
                        FAMILY,
                        0x0048_7050,
                        form_components::load_full_name(e, full, file.addr())
                    );
                }
                TAG_RCQY => {
                    let qty = e.with_stack(4, |e, slot| {
                        e.mem.set_u32(slot.addr(), 0);
                        typed_call!(
                            FAMILY,
                            0x0047_27f0,
                            operations::tes_file_get_chunk_data(e, file, slot)
                        );
                        e.mem.u32(slot.addr())
                    });
                    let current = e.mem.u32(entry);
                    typed_call!(
                        save::FAMILY,
                        0x0053_7e90,
                        save::unloaded_form_buffer::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
                            e,
                            crate::word_as(current),
                            qty
                        )
                    );
                }
                _ => {}
            }
            let current = e.mem.u32(entry);
            if current != 0
                && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, current)) != 0
                && form_id != 0
            {
                typed_call!(
                    ai::FAMILY,
                    0x006e_cd40,
                    ai::fields::combatprocedureattackmelee_write_u32_at_4(e, Ptr::new(current), form_id)
                );
                let list = if is_rcod {
                    recipe_outputs_list(e, this)
                } else {
                    recipe_inputs_list(e, this)
                };
                typed_call!(
                    ai::FAMILY,
                    0x0090_5820,
                    ai::actor_state::highprocess_update_operator_new(e, Ptr::new(list), entry_slot)
                );
            }
            if !typed_call!(FAMILY, 0x0047_26f0, components::tes_file_next_chunk(e, file)) {
                break;
            }
        }
    });
    true
}

// Typed from 005a8490
/// `TESRecipe::Save` (vtable `+0x2c`): writes form header, full name, conditions, category and
/// subcategory form IDs into `+0x24` data, the 16-byte `DATA` chunk (endian-swapped if needed),
/// `RCIL`/`RCQY` and `RCOD`/`RCQY` chunks, and closes the form.
pub fn recipe_save(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, base));
    typed_call!(
        FAMILY,
        0x0048_7010,
        methods::tes_full_name_save(e, Ptr::new(base.wrapping_add(0x18)))
    );
    let conds = recipe_conditions(e, base);
    typed_call!(
        scripts::FAMILY,
        0x0068_0910,
        scripts::condition::condition_save(e, Ptr::new(conds))
    );

    let first = if typed_call!(
        pathing::FAMILY,
        0x006a_1b60,
        pathing::navmesh::info_mesh(e, crate::word_as(this))
    ) != 0
    {
        let form = typed_call!(
            pathing::FAMILY,
            0x006a_1b60,
            pathing::navmesh::info_mesh(e, crate::word_as(this))
        );
        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
    } else {
        0
    };
    let data = typed_call!(
        extra_data::FAMILY,
        0x0043_0830,
        extra_data::objects::angles_of(e, base)
    );
    e.mem.set_u32(data.wrapping_add(8), first);

    let second = if typed_call!(
        ai::FAMILY,
        0x0062_86d0,
        ai::methods::low_process_get_number_of_items_activated(e, this)
    ) != 0
    {
        let form = typed_call!(
            ai::FAMILY,
            0x0062_86d0,
            ai::methods::low_process_get_number_of_items_activated(e, this)
        ) as u32;
        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
    } else {
        0
    };
    let data = typed_call!(
        extra_data::FAMILY,
        0x0043_0830,
        extra_data::objects::angles_of(e, base)
    );
    e.mem.set_u32(data.wrapping_add(0xc), second);

    if typed_call!(FAMILY, 0x0040_1500, fields::read_byte_order_flag(e)) != 0 {
        typed_call!(
            extra_data::FAMILY,
            0x0041_4220,
            extra_data::records::swap_four_words(e, base.wrapping_add(0x24))
        );
    }
    typed_call!(
        FAMILY,
        0x0048_5e20,
        tesform::save_data_chunk(e, base, base.wrapping_add(0x24), 0x10)
    );
    if typed_call!(FAMILY, 0x0040_1500, fields::read_byte_order_flag(e)) != 0 {
        typed_call!(
            extra_data::FAMILY,
            0x0041_4220,
            extra_data::records::swap_four_words(e, base.wrapping_add(0x24))
        );
    }
    let inputs = recipe_inputs_list(e, this);
    save_recipe_entries(e, inputs, TAG_RCIL);
    let outputs = recipe_outputs_list(e, this);
    save_recipe_entries(e, outputs, TAG_RCOD);
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, base));
}

// Typed from 005a8660
/// `TESRecipe::Copy` (vtable `+0x108`): casts `source` to `TESRecipe`, copies conditions, inline
/// `DATA`, base components, both entry lists, and the four metadata fields.
pub fn recipe_copy(e: &mut Engine, this: Ptr, source: Ptr) {
    let recipe = cast_to_recipe(e, source);
    if recipe == 0 {
        return;
    }
    let theirs = recipe_conditions(e, recipe);
    let mine = recipe_conditions(e, this.addr());
    typed_call!(
        scripts::FAMILY,
        0x0068_0a70,
        scripts::condition::condition_list_copy(e, Ptr::new(mine), theirs, 0)
    );
    typed_call!(
        crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(
            e,
            Ptr::new(this.addr().wrapping_add(0x24)),
            Ptr::new(recipe.wrapping_add(0x24)),
            0x10
        )
    );
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, this.addr(), source.addr())
    );
    copy_recipe_list(e, this, recipe, recipe_inputs_list);
    copy_recipe_list(e, this, recipe, recipe_outputs_list);

    let src = Ptr::new(recipe);
    let v = typed_call!(FAMILY, 0x0059_bb30, word_at_24(e, src));
    typed_call!(
        dispatch::FAMILY,
        0x0070_37c0,
        dispatch::refs::set_date(e, this, v)
    );

    let v = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, src));
    typed_call!(
        FAMILY,
        0x0061_cc40,
        records::set_tes_response_p_next(e, this, v)
    );

    let v = typed_call!(
        pathing::FAMILY,
        0x006a_1b60,
        pathing::navmesh::info_mesh(e, crate::word_as(src))
    );
    typed_call!(
        io_tasks::FAMILY,
        0x005a_8040,
        io_tasks::fn_005a8040(e, this, v)
    );

    let v = typed_call!(
        ai::FAMILY,
        0x0062_86d0,
        ai::methods::low_process_get_number_of_items_activated(e, src)
    );
    typed_call!(
        ai::FAMILY,
        0x005a_8060,
        ai::lifecycle::low_process_set_number_of_items_activated(e, this, v)
    );
}

// Typed from 005a8910
/// `TESRecipe::Compare` (vtable `+0x10c`): returns `true` on the first mismatch in type, metadata
/// fields, base components, conditions, entry counts, or individual entries.
pub fn recipe_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let recipe = cast_to_recipe(e, other);
    if recipe == 0 {
        return true;
    }
    let other_ptr = Ptr::new(recipe);

    let a = typed_call!(
        pathing::FAMILY,
        0x006a_1b60,
        pathing::navmesh::info_mesh(e, crate::word_as(this))
    );
    let b = typed_call!(
        pathing::FAMILY,
        0x006a_1b60,
        pathing::navmesh::info_mesh(e, crate::word_as(other_ptr))
    );
    if a != b {
        return true;
    }

    let a = typed_call!(
        ai::FAMILY,
        0x0062_86d0,
        ai::methods::low_process_get_number_of_items_activated(e, this)
    );
    let b = typed_call!(
        ai::FAMILY,
        0x0062_86d0,
        ai::methods::low_process_get_number_of_items_activated(e, other_ptr)
    );
    if a != b {
        return true;
    }

    let a = typed_call!(FAMILY, 0x0059_bb30, word_at_24(e, this));
    let b = typed_call!(FAMILY, 0x0059_bb30, word_at_24(e, other_ptr));
    if a != b {
        return true;
    }

    let a = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this));
    let b = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, other_ptr));
    if a != b {
        return true;
    }

    if typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, this.addr(), recipe)
    ) != 0
    {
        return true;
    }

    let theirs = recipe_conditions(e, recipe);
    let mine = recipe_conditions(e, this.addr());
    if typed_call!(
        scripts::FAMILY,
        0x0068_0b70,
        scripts::condition::condition_lists_differ(e, Ptr::new(mine), theirs)
    ) {
        return true;
    }

    for list_of in [
        recipe_inputs_list as fn(&mut Engine, Ptr) -> u32,
        recipe_outputs_list,
    ] {
        let mine_list = list_of(e, this);
        let mine_count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(mine_list))
        ))
        .u32();
        let their_list = list_of(e, other_ptr);
        if mine_count
            != engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x005a_e380,
                crate::ai::vats::vats_get_count(e, crate::word_as(their_list))
            ))
            .u32()
        {
            return true;
        }
    }

    if recipe_lists_differ(e, this, recipe, recipe_inputs_list) {
        return true;
    }
    recipe_lists_differ(e, this, recipe, recipe_outputs_list)
}

#[inline]
fn cast_to_ragdoll(e: &mut Engine, source: u32) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, source, 0, RTTI_TES_FORM, RTTI_BGS_RAGDOLL, 0)
    )
}

// Typed from 005eeb70
/// `BGSRagdoll::Copy` (vtable `+0x108`): casts `source` to `BGSRagdoll`, copies base components,
/// the three scalar fields at `+0x144`, `+0x140`, `+0x13c`, and the five IK/pose sub-blocks.
pub fn ragdoll_copy(e: &mut Engine, this: Ptr, source: u32) {
    let other = cast_to_ragdoll(e, source);
    if other == 0 {
        return;
    }
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, base, source)
    );
    for offset in [0x144u32, 0x140, 0x13c] {
        let word = e.mem.u32(other.wrapping_add(offset));
        e.mem.set_u32(base.wrapping_add(offset), word);
    }
    typed_call!(
        havok::FAMILY,
        0x00c7_a790,
        havok::inertia_vectors::bhkragdollcontroller_update_resize(
            e,
            Ptr::new(base.wrapping_add(0x40)),
            Ptr::new(other.wrapping_add(0x40))
        )
    );
    for (offset, callee) in [
        (0x90u32, 0x005e_cb30u32),
        (0xd0, 0x005e_cfd0),
        (0xf4, 0x005e_d360),
    ] {
        crate::call_one_of!(e, callee, (base.wrapping_add(offset), other.wrapping_add(offset)); (crate::forms::FAMILY, 0x005e_cb30, crate::forms::ragdoll::copy_foot), (crate::forms::FAMILY, 0x005e_cfd0, crate::forms::ragdoll::copy_look), (crate::forms::FAMILY, 0x005e_d360, crate::forms::ragdoll::copy_grab));
    }
    typed_call!(
        FAMILY,
        0x005e_d5f0,
        actor_forms::update_offset(
            e,
            Ptr::new(base.wrapping_add(0x118)),
            other.wrapping_add(0x118)
        )
    );
}

// Typed from 005eec60
/// `BGSRagdoll::Compare` (vtable `+0x10c`): returns `true` on the first mismatch in type, base
/// components, skeleton ID (`+0x13c`), the five IK/pose sub-blocks, or body part data (`+0x140`).
pub fn ragdoll_compare(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let ragdoll = cast_to_ragdoll(e, other);
    if ragdoll == 0 {
        return true;
    }
    let base = this.addr();
    if typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, base, ragdoll)
    ) != 0
    {
        return true;
    }
    if e.mem.u32(base.wrapping_add(0x13c)) != e.mem.u32(ragdoll.wrapping_add(0x13c)) {
        return true;
    }
    if typed_call!(
        havok::FAMILY,
        0x00c7_4fb0,
        havok::ragdoll_motion::records_differ(
            e,
            Ptr::new(base.wrapping_add(0x40)),
            Ptr::new(ragdoll.wrapping_add(0x40))
        )
    ) {
        return true;
    }
    for (offset, callee) in [
        (0x90u32, 0x005e_c920u32),
        (0xd0, 0x005e_ce50),
        (0xf4, 0x005e_d1e0),
    ] {
        if crate::call_one_of!(e, callee, (base.wrapping_add(offset), ragdoll.wrapping_add(offset)); (crate::forms::FAMILY, 0x005e_c920, crate::forms::ragdoll::foot_differs), (crate::forms::FAMILY, 0x005e_ce50, crate::forms::ragdoll::look_differs), (crate::forms::FAMILY, 0x005e_d1e0, crate::forms::ragdoll::grab_differs))
        .bool()
        {
            return true;
        }
    }
    if typed_call!(
        FAMILY,
        0x005e_d4f0,
        component_queries::test_offset(
            e,
            Ptr::new(base.wrapping_add(0x118)),
            ragdoll.wrapping_add(0x118)
        )
    ) {
        return true;
    }
    e.mem.u32(base.wrapping_add(0x140)) != e.mem.u32(ragdoll.wrapping_add(0x140))
}

// Typed from 005eeda0
/// Returns the address of 2-byte element `index` in the array whose buffer pointer is at `+0x4`.
pub fn simple_array_elem_2(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    e.mem
        .u32(this.addr().wrapping_add(ARRAY_BUFFER))
        .wrapping_add(index.wrapping_mul(2))
}

// Typed from 005eedc0
/// Returns the address of `0x38`-byte element `index` in the array whose buffer is at `+0x4`.
pub fn simple_array_elem_38(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    index
        .wrapping_mul(LEG_ELEMENT_SIZE)
        .wrapping_add(e.mem.u32(this.addr().wrapping_add(ARRAY_BUFFER)))
}

// Typed from 005eede0
/// Constructs `BSSimpleArray<const char *, 1024>`: sets vtable `010472d0` and calls `006b3eb0`.
pub fn string_array_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_STRING_ARRAY);
    typed_call!(
        pathing::FAMILY,
        0x006b_3eb0,
        pathing::search::init_vertices(e, crate::word_as(this), 0, 0)
    );
    this
}

// Typed from 005eee10
/// Destructs `BSSimpleArray<const char *, 1024>`: restores vtable `010472d0` and releases buffer.
pub fn string_array_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_STRING_ARRAY);
    typed_call!(
        dispatch::FAMILY,
        0x0084_54f0,
        dispatch::refs::array_clear(e, this, 1u8)
    );
}

// Typed from 005eee30
/// Constructs `BSSimpleArray<short, 1024>`: sets vtable `010472e4` and calls `00692290`.
pub fn short_array_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_SHORT_ARRAY);
    typed_call!(
        pathing::FAMILY,
        0x0069_2290,
        pathing::search::init_indices(e, crate::word_as(this), 0, 0)
    );
    this
}

// Typed from 005eee60
/// Destructs `BSSimpleArray<short, 1024>`: restores vtable `010472e4` and releases buffer.
pub fn short_array_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_SHORT_ARRAY);
    typed_call!(
        dispatch::FAMILY,
        0x0084_54f0,
        dispatch::refs::array_clear(e, this, 1u8)
    );
}

// Typed from 005eefc0
/// Constructs `BSSimpleArray<FootIK_Leg_DATA, 1024>`: sets vtable `010472f8` and calls `005ef910`.
pub fn leg_array_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_LEG_ARRAY);
    typed_call!(
        FAMILY,
        0x005e_f910,
        run_005e::start_leg_array(e, this, 0, 0)
    );
    this
}

// Typed from 005eeff0
/// Destructs `BSSimpleArray<FootIK_Leg_DATA, 1024>`: restores vtable `010472f8` and releases.
pub fn leg_array_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_LEG_ARRAY);
    typed_call!(
        dispatch::FAMILY,
        0x0084_54f0,
        dispatch::refs::array_clear(e, this, 1u8)
    );
}

/// Constructs elements `[current_size..size)` of a `FootIK_Leg_DATA` array and stores `size`.
fn construct_leg_tail(e: &mut Engine, this: Ptr, size: u32) {
    let base = this.addr();
    let count = e.mem.u32(base.wrapping_add(ARRAY_SIZE));
    let buffer = e.mem.u32(base.wrapping_add(ARRAY_BUFFER));
    let first = count.wrapping_mul(LEG_ELEMENT_SIZE).wrapping_add(buffer);
    typed_call!(
        FAMILY,
        0x005e_f750,
        run_005e::construct_foot_entries(e, this, first, size.wrapping_sub(count))
    );
    e.mem.set_u32(base.wrapping_add(ARRAY_SIZE), size);
}

// Typed from 005ef010
/// `BSSimpleArray<FootIK_Leg_DATA, 1024>::SetSize`: clears on size 0, grows or allocates when
/// above capacity, destroys tail elements and optionally shrinks at `<= capacity / 4` when
/// shrinking, or constructs new elements within existing capacity.
pub fn leg_array_set_size(e: &mut Engine, this: Ptr, size: u32, allow_shrink: u8) {
    if size == 0 {
        typed_call!(
            dispatch::FAMILY,
            0x0084_54f0,
            dispatch::refs::array_clear(e, this, allow_shrink)
        );
        return;
    }
    let base = this.addr();
    let capacity = e.mem.u32(base.wrapping_add(ARRAY_RESERVED));
    if size > capacity {
        if capacity == 0 {
            let buffer = e.vcall(base, 4, &args![size]).u32();
            e.mem.set_u32(base.wrapping_add(ARRAY_BUFFER), buffer);
            e.mem.set_u32(base.wrapping_add(ARRAY_RESERVED), size);
        } else {
            let count = e.mem.u32(base.wrapping_add(ARRAY_SIZE));
            typed_call!(
                FAMILY,
                0x005e_f860,
                run_005e::resize_foot_array(e, this, size, count)
            );
            e.mem.set_u32(base.wrapping_add(ARRAY_RESERVED), size);
        }
        construct_leg_tail(e, this, size);
    } else if size < e.mem.u32(base.wrapping_add(ARRAY_SIZE)) {
        let count = e.mem.u32(base.wrapping_add(ARRAY_SIZE));
        let buffer = e.mem.u32(base.wrapping_add(ARRAY_BUFFER));
        let first = size.wrapping_mul(LEG_ELEMENT_SIZE).wrapping_add(buffer);
        typed_call!(
            interface::FAMILY,
            0x0072_ba80,
            interface::fields::recipemenu_empty_callback(e, this, first, count.wrapping_sub(size))
        );
        e.mem.set_u32(base.wrapping_add(ARRAY_SIZE), size);
        if allow_shrink != 0 && size <= (e.mem.u32(base.wrapping_add(ARRAY_RESERVED)) >> 2) {
            typed_call!(
                FAMILY,
                0x005e_f860,
                run_005e::resize_foot_array(e, this, size, size)
            );
            e.mem.set_u32(base.wrapping_add(ARRAY_RESERVED), size);
        }
    } else {
        construct_leg_tail(e, this, size);
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005a_80a0, recipe_clear(Ptr)),
        entry!(0x005a_8110, recipe_load(Ptr, Ptr) -> bool),
        entry!(0x005a_8490, recipe_save(Ptr)),
        entry!(0x005a_8660, recipe_copy(Ptr, Ptr)),
        entry!(0x005a_8910, recipe_compare(Ptr, Ptr) -> bool),
        entry!(0x005e_eb70, ragdoll_copy(Ptr, u32)),
        entry!(0x005e_ec60, ragdoll_compare(Ptr, u32) -> bool),
        entry!(0x005e_eda0, simple_array_elem_2(Ptr, u32) -> u32),
        entry!(0x005e_edc0, simple_array_elem_38(Ptr, u32) -> u32),
        entry!(0x005e_ede0, string_array_construct(Ptr) -> Ptr),
        entry!(0x005e_ee10, string_array_destruct(Ptr)),
        entry!(0x005e_ee30, short_array_construct(Ptr) -> Ptr),
        entry!(0x005e_ee60, short_array_destruct(Ptr)),
        entry!(0x005e_efc0, leg_array_construct(Ptr) -> Ptr),
        entry!(0x005e_eff0, leg_array_destruct(Ptr)),
        entry!(0x005e_f010, leg_array_set_size(Ptr, u32, u8)),
    ]
}
