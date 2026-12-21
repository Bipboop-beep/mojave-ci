use super::components::component_send_message;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

pub(super) fn component_reference_3d(e: &mut Engine, reference: u32) -> u32 {
    const SLOT: u32 = 0x1d0;
    e.vcall(reference, SLOT, &args![]).u32()
}

fn component_controller_manager(e: &mut Engine, reference: u32) -> u32 {
    const CONTROLLER_MANAGER_TABLE: u32 = 0x011f_36ac;
    let node = component_reference_3d(e, reference);
    let root = if node == 0 {
        0u32
    } else {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(node))
        )
        .addr()
    };
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(
            e,
            crate::word_as(CONTROLLER_MANAGER_TABLE),
            crate::word_as(root)
        )
    )
}

pub(super) fn component_new_array(
    e: &mut Engine,
    element_size: u32,
    count: u32,
    constructor: u32,
) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(element_size * count))
    )
    .addr();
    if block != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                crate::word_as(block),
                crate::word_as(element_size),
                crate::word_as(count),
                crate::word_as(constructor)
            )
        );
    }
    block
}

fn component_walk_flags(first: bool, second: bool, third: bool) -> u32 {
    const SHIFT: u32 = 2;
    (u32::from(first) | (u32::from(second) << 1)) | (u32::from(third) << SHIFT)
}

fn component_start_walk_context(e: &mut Engine, context: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const VALUE: u32 = 0x12;
    e.mem.set_u8(context.addr() + FIELD_4, 1);
    e.mem.set_u32(context.addr() + FIELD_8, VALUE);
}

pub(super) fn component_insert_item(e: &mut Engine, this: u32, item: u32) -> u32 {
    const FIELD_C: u32 = 0xc;
    const TVM_INSERTITEMA: u32 = 0x1100;
    let tree = e.mem.u32(this + FIELD_C);
    component_send_message(e, tree, TVM_INSERTITEMA, 0, item)
}

fn component_cast_to_activator(e: &mut Engine, form: u32) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_OBJECT_ACTI: u32 = 0x0118_6584;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_OBJECT_ACTI),
            0u32
        )
    )
}

// Typed from 00401350
pub fn init_item_update_frame_bytes(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_3060;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    let word = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(this))
    );
    if word != 0 {
        let resolved = e.with_stack(FRAME_BYTES, |e, slot| {
            e.mem.set_u32(slot.addr(), word);
            let file = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(u32::MAX))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(
                    e,
                    crate::word_as(slot),
                    crate::word_as(file)
                )
            );
            e.mem.u32(slot.addr())
        });
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(resolved))
        );
        let cast = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(RECORD),
                crate::word_as(RECORD_2),
                0u32
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_f9a0,
            crate::forms::object::set_previous(e, crate::word_as(this), crate::word_as(cast))
        );
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
    e.inline_helper().call(0x0040_16a0, &args![this]);
}

// Typed from 00430000
pub fn invoke_placement_new(e: &mut Engine, _this: Ptr, array: u32, count: u32) {
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    const FIELD_1: u32 = 1;
    let mut index = 0u32;
    while index < count {
        let place = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_6da0,
            crate::pathing::placement_new::placement_new(
                e,
                crate::word_as(ARGUMENT),
                crate::word_as(array.wrapping_add(index.wrapping_mul(STRIDE)))
            )
        );
        if place != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0043_00a0,
                crate::forms::lifecycle::initialize(e, crate::word_as(Ptr::<()>::new(place)))
            );
        }
        index += FIELD_1;
    }
}

// Typed from 00449dc0
pub fn query_guard_begin(e: &mut Engine, _this: Ptr, key: u32) -> u32 {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 6;
    const SOURCE_FILE: u32 = 0x0101_71a0;
    const ARGUMENT_2: u32 = 0x1d7;
    e.with_stack(FRAME_BYTES, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(ARGUMENT), 1u8, crate::word_as(SOURCE_FILE), crate::word_as(ARGUMENT_2)); words guard, ARGUMENT, 1u32, SOURCE_FILE, ARGUMENT_2);
        let size = engine_core::typed_call!(crate::forms::FAMILY, 0x0044_a670, crate::forms::debug_string::text_length(e, crate::word_as(key))).wrapping_add(1);
        let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(size))).addr();
        engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6d30, crate::crt::game_wrappers::strcpy_s(e, crate::word_as(block), crate::word_as(size), crate::word_as(key)));
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
        block
    })
}

// Typed from 00461820
pub fn tes_data_handler_add_addon_node(e: &mut Engine, this: Ptr, node: Ptr) {
    const ARRAY_ADDON_NODES: u32 = 0x1ec;
    const SLOT: u32 = 0x130;
    const ADDON_INDEX_CLASH_FORMAT: u32 = 0x0101_8700;
    const FRAME_BYTES: u32 = 4;
    if node.is_null() {
        return;
    }
    let nodes = this.byte_add(ARRAY_ADDON_NODES);
    let mut index = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_a830,
        crate::magic::fields::bstempeffectparticle_read_u32_at_50(e, crate::word_as(node))
    );
    let size = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(nodes)); registers nodes).u32();
    if index < size {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0087_7a30,
            engine_core::typed::leaf::array_element(e, nodes, index)
        );
        let existing = e.mem.u32(slot);
        if (existing != 0) && (existing != node.addr()) {
            let node_name = e.vcall(node.addr(), SLOT, &args![]).u32();
            let node_id = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, node)
            );
            let existing_name = e.vcall(existing, SLOT, &args![]).u32();
            let existing_id = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, existing)
            );
            let node_name_again = e.vcall(node.addr(), SLOT, &args![]).u32();
            let node_id_again = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, node)
            );
            e.call(
                0x005b_5e40,
                &args![
                    ADDON_INDEX_CLASH_FORMAT,
                    node_id_again,
                    node_name_again,
                    index,
                    existing_id,
                    existing_name,
                    node_id,
                    node_name
                ],
            );
            index = u32::MAX;
        }
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), node.addr());
        if index == u32::MAX {
            let new_index = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0099_38d0,
                crate::ai::combat_behavior::combatmanager_update_array_set_at_grow(
                    e,
                    crate::word_as(nodes),
                    crate::word_as(slot)
                )
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0058_e430,
                crate::forms::fields::write_u32_at_50(
                    e,
                    crate::word_as(node),
                    crate::word_as(new_index)
                )
            );
        } else {
            let node_index = engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0068_a830,
                crate::magic::fields::bstempeffectparticle_read_u32_at_50(e, crate::word_as(node))
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0047_0000,
                crate::dispatch::misc_018::ni_t_array_set_at_grow(
                    e,
                    crate::word_as(nodes),
                    crate::word_as(node_index),
                    crate::word_as(slot)
                )
            );
        }
    });
}

// Typed from 00462d80
pub fn tesdatahandler_update_frame_bytes(e: &mut Engine, this: Ptr, buffer: Ptr, size: u32) -> u32 {
    const FRAME_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, component| {
        e.mem.set_u32(component.addr(), 1);
        e.inline_helper()
            .call(0x0046_2dc0, &args![this, buffer, size, component, 1u32])
            .u32()
    })
}

// Typed from 00469500
pub fn tesdatahandler_destruct(e: &mut Engine, this: Ptr, argument: u32) -> u32 {
    const FRAME_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), argument);
        let result = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_f850,
            crate::extra_data::arrays::navmesh_array_add(
                e,
                crate::word_as(this),
                crate::word_as(slot)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fa40,
            crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(slot))
        );
        result
    })
}

// Typed from 004696f0
pub fn tes_data_handler_remove_id_from_data_handler(e: &mut Engine, this: Ptr, form_id: u32) {
    const SHIFT: u32 = 0x18;
    const LIMIT: u32 = 0xff;
    const B_DONT_REMOVE_I_DS: u32 = 0x621;
    const I_NEXT_ID: u32 = 0x208;
    const MASK: u32 = 0x00ff_ffff;
    const LIMIT_2: u32 = 0x7ff;
    if ((((form_id != 0) && ((form_id >> SHIFT) == LIMIT))
        && (!(e.mem.u8(this.byte_add(B_DONT_REMOVE_I_DS).addr()) != 0)))
        && (form_id < e.mem.u32(this.byte_add(I_NEXT_ID).addr())))
        && ((form_id & MASK) > LIMIT_2)
    {
        e.mem.set_u32(this.byte_add(I_NEXT_ID).addr(), form_id);
    }
}

// Typed from 00469800
pub fn tes_data_handler_get_next_id(e: &mut Engine, this: Ptr) -> u32 {
    const FUNCTION_TIMER: u32 = 0x011c_4000;
    const GET_NEXT_ID_NAME: u32 = 0x0101_8be0;
    const I_NEXT_ID: u32 = 0x208;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(
            e,
            crate::word_as(FUNCTION_TIMER),
            crate::word_as(GET_NEXT_ID_NAME)
        )
    );
    while engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_9760,
        crate::forms::methods::tesdatahandler_test_form_by_id(
            e,
            this,
            e.mem.u32(this.byte_add(I_NEXT_ID).addr())
        )
    ) {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_97a0,
            crate::forms::methods::tesdatahandler_initialize_i_next_id(e, crate::word_as(this))
        );
    }
    let id = e.mem.u32(this.byte_add(I_NEXT_ID).addr());
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_97a0,
        crate::forms::methods::tesdatahandler_initialize_i_next_id(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fba0,
        crate::dispatch::refs::unlock(e, crate::word_as(FUNCTION_TIMER))
    );
    id
}

// Typed from 00470650
pub fn form_endian(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_16: u32 = 0x16;
    for offset in [FIELD_0, FIELD_4, FIELD_8, FIELD_C, FIELD_10] {
        let word = this.byte_add(offset);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(e, crate::word_as(word), 0u32)
        );
    }
    for offset in [FIELD_14, FIELD_16] {
        let half = this.byte_add(offset);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_7a90,
            crate::magic::effect_setting::swap_half(e, crate::word_as(half), 0u32)
        );
    }
}

// Typed from 00473180
pub fn bs_file_update_bsfile_write(e: &mut Engine, this: Ptr, data: u32, size: u32) -> u32 {
    const FRAME_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, one| {
        e.mem.set_u32(one.addr(), 1);
        engine_core::typed_call!(
            crate::lockfree::FAMILY,
            0x0044_e120,
            crate::lockfree::library::stream_write(
                e,
                crate::word_as(this),
                crate::word_as(data),
                crate::word_as(size),
                crate::word_as(one),
                1u32
            )
        )
    })
}

// Typed from 00473440
pub fn tesfile_update_operator_new(e: &mut Engine, this: Ptr, header: Ptr) {
    const GROUP_ENTRY_SIZE: u32 = 0x1c;
    const FRAME_BYTES: u32 = 4;
    const M_GROUPLIST: u32 = 0x290;
    const ARGUMENT: u32 = 0x18;
    if header.is_null() {
        return;
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(GROUP_ENTRY_SIZE))
    )
    .addr();
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), block);
        crate::forms::unplaced_a_005::prepend(e, this.byte_add(M_GROUPLIST), slot);
        let entry = e.mem.u32(slot.addr());
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(
                e,
                crate::word_as(entry),
                crate::word_as(header),
                crate::word_as(ARGUMENT)
            )
        );
    });
}

// Typed from 00473830
pub fn tes_file_close_all_open_groups(e: &mut Engine, this: Ptr) {
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    while engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_32d0,
        crate::forms::components::tesfile_get_m_grouplist(e, crate::word_as(this))
    ) != 0
    {
        let handler = e.mem.u32(DATA_HANDLER);
        if (engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_16b0,
            crate::cell_refs::fields::tes_data_handler_read_u8_at_61a(e, crate::word_as(handler))
        ) != 0)
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_33a0,
                crate::forms::components::tes_file_end_group(e, crate::word_as(this))
            );
        } else {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_3490,
                crate::forms::components::tesfile_call_member_list_remove_head(
                    e,
                    crate::word_as(this)
                )
            );
        }
    }
}

// Typed from 004739b0
pub fn tes_file_get_thread_safe_file(e: &mut Engine, this: Ptr) -> Ptr {
    const PROCEDURE_OWNER: u32 = 0x011d_ea0c;
    let mut root = this;
    while !e
        .inline_helper()
        .call(0x0047_3c70, &args![root])
        .ptr::<()>()
        .is_null()
    {
        root = e.inline_helper().call(0x0047_3c70, &args![root]).ptr();
    }
    if !root.is_null() {
        let thread = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_fc90,
            crate::dispatch::refs::current_thread(e)
        );
        let owner = e.mem.u32(PROCEDURE_OWNER);
        if thread
            == engine_core::typed_call!(
                crate::facegen::FAMILY,
                0x0044_edb0,
                crate::facegen::keyframe::word_at_10(e, crate::word_as(owner))
            )
        {
            return root;
        }
    }
    let thread = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fc90,
        crate::dispatch::refs::current_thread(e)
    );
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0047_3ae0, crate::forms::plugin_loading::get_thread_safe_file_for_thread(e, crate::word_as(root), crate::word_as(thread)); inline))
        .ptr::<()>()
}

// Typed from 00478130
pub fn bgsdestructibleobjectform_invoke_offset(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    for offset in [FIELD_4, FIELD_8, FIELD_C, FIELD_10] {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(
                e,
                crate::word_as(this.addr() + offset),
                0u32
            )
        );
    }
}

// Typed from 0047b250
pub fn bgs_open_close_form_get_open_state(e: &mut Engine, reference: u32) -> u32 {
    const ARGUMENT: u32 = 4;
    const VALUE: u32 = 3;
    const VALUE_2: u32 = 2;
    const VALUE_3: u32 = 4;
    if reference == 0 {
        return 0;
    }
    let base = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    );
    if !e.inline_helper().call(0x0047_a490, &args![base]).bool() {
        return 0;
    }
    let mut state = if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0057_2d30,
        crate::game_update::script_blocks::has_action(
            e,
            crate::word_as(reference),
            crate::word_as(ARGUMENT)
        )
    ) {
        1u32
    } else {
        VALUE
    };
    let manager = component_controller_manager(e, reference);
    if manager != 0 {
        let name = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a500,
            crate::forms::fields::bgsopencloseform_read_open_sequence_name(e)
        );
        let open = e
            .inline_helper()
            .call(0x0047_a520, &args![Ptr::<()>::new(manager), name])
            .u32();
        let name = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a510,
            crate::forms::fields::bgsopencloseform_read_close_sequence_name(e)
        );
        let close = e
            .inline_helper()
            .call(0x0047_a520, &args![Ptr::<()>::new(manager), name])
            .u32();
        if (open != 0) && (close != 0) {
            if engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0080_41a0,
                crate::ai::actor_frame::generic_location(e, crate::word_as(open))
            ) == 1
            {
                state = VALUE_2;
            } else {
                if engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0080_41a0,
                    crate::ai::actor_frame::generic_location(e, crate::word_as(close))
                ) == 1
                {
                    state = VALUE_3;
                }
            }
        }
    }
    state
}

// Typed from 0047b8e0
pub fn bgs_repair_item_list_init_item(e: &mut Engine, this: Ptr, owner: Ptr) {
    const P_LIST_FORM: u32 = 4;
    const FRAME_BYTES: u32 = 4;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_BGS_LIST_FORM: u32 = 0x0118_63d4;
    const MESSAGE_UNKNOWN_OWNER: u32 = 0x0101_adf8;
    const SLOT: u32 = 0x130;
    const MESSAGE_OWNER_NAME: u32 = 0x0101_ae90;
    const MESSAGE_OWNER_ID: u32 = 0x0101_ae40;
    let loaded = e.mem.u32(this.byte_add(P_LIST_FORM).addr());
    if loaded == 0 {
        return;
    }
    let file = if owner.is_null() {
        0u32
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(e, crate::word_as(owner), crate::word_as(u32::MAX))
        )
    };
    let adjusted = e.with_stack(FRAME_BYTES, |e, id| {
        e.mem.set_u32(id.addr(), loaded);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(e, crate::word_as(id), crate::word_as(file))
        );
        e.mem.u32(id.addr())
    });
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(adjusted))
    );
    let list = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_BGS_LIST_FORM),
            0u32
        )
    );
    e.mem.set_u32(this.byte_add(P_LIST_FORM).addr(), list);
    if e.mem.u32(this.byte_add(P_LIST_FORM).addr()) == 0 {
        if owner.is_null() {
            e.call(0x005b_5e40, &args![MESSAGE_UNKNOWN_OWNER, adjusted]);
        } else {
            if e.call(0x0047_4cb0, &args![owner]).u32() != 0 {
                let name = e.vcall(owner.addr(), SLOT, &args![]).u32();
                e.call(0x005b_5e40, &args![MESSAGE_OWNER_NAME, adjusted, name]);
            } else {
                let owner_id = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0084_e3a0,
                    engine_core::typed::leaf::word_at_c(e, owner)
                );
                e.call(0x005b_5e40, &args![MESSAGE_OWNER_ID, adjusted, owner_id]);
            }
        }
    }
}

// Typed from 0047ba80
pub fn test_form_list(e: &mut Engine, this: Ptr, form: u32) -> bool {
    const FIELD_4: u32 = 4;
    const FRAME_BYTES: u32 = 4;
    let list = e.mem.u32(this.addr() + FIELD_4);
    if list == 0 {
        return false;
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), form);
        let member = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0050_0940,
            crate::scripts::run::plus_18(e, crate::word_as(list))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_65d0,
            crate::forms::record_values::get_offset(
                e,
                crate::word_as(member),
                crate::word_as(slot)
            )
        )
    })
}

// Typed from 00480750
pub fn tes_biped_model_form_init_item(e: &mut Engine, this: Ptr, form: u32) {
    const FIELD_C: u32 = 0xc;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_6C: u32 = 0x6c;
    for offset in [FIELD_C, FIELD_4C, FIELD_2C, FIELD_6C] {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_aa80,
            crate::forms::texture_swaps::resolve(
                e,
                crate::word_as(this.addr() + offset),
                crate::word_as(form)
            )
        );
    }
}

// Typed from 00481390
pub fn container_object_init_item(e: &mut Engine, this: Ptr, owner: Ptr) {
    const P_OBJ: u32 = 4;
    const FRAME_BYTES: u32 = 4;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
    const MESSAGE_UNKNOWN_OWNER: u32 = 0x0101_c048;
    const SLOT: u32 = 0x130;
    const MESSAGE_OWNER_NAME: u32 = 0x0101_c0e0;
    const MESSAGE_OWNER_ID: u32 = 0x0101_c090;
    const P_ITEM_EXTRA: u32 = 8;
    let form_id = e.mem.u32(this.byte_add(P_OBJ).addr());
    e.with_stack(FRAME_BYTES, |e, id| {
        e.mem.set_u32(id.addr(), form_id);
        let file = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(e, crate::word_as(owner), crate::word_as(u32::MAX))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(e, crate::word_as(id), crate::word_as(file))
        );
        let adjusted = e.mem.u32(id.addr());
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(adjusted))
        );
        let object = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(TYPE_TES_FORM),
                crate::word_as(TYPE_TES_BOUND_OBJECT),
                0u32
            )
        );
        e.mem.set_u32(this.byte_add(P_OBJ).addr(), object);
        if e.mem.u32(this.byte_add(P_OBJ).addr()) == 0 {
            if owner.is_null() {
                let adjusted = e.mem.u32(id.addr());
                e.call(0x005b_5e40, &args![MESSAGE_UNKNOWN_OWNER, adjusted]);
            } else {
                if e.call(0x0047_4cb0, &args![owner]).u32() != 0 {
                    let name = e.vcall(owner.addr(), SLOT, &args![]).u32();
                    let adjusted = e.mem.u32(id.addr());
                    e.call(0x005b_5e40, &args![MESSAGE_OWNER_NAME, adjusted, name]);
                } else {
                    let owner_id = engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x0084_e3a0,
                        engine_core::typed::leaf::word_at_c(e, owner)
                    );
                    let adjusted = e.mem.u32(id.addr());
                    e.call(0x005b_5e40, &args![MESSAGE_OWNER_ID, adjusted, owner_id]);
                }
            }
        }
    });
    let extra = e.mem.u32(this.byte_add(P_ITEM_EXTRA).addr());
    if extra != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_e7f0,
            crate::forms::container_item_extra::init_item(
                e,
                crate::word_as(extra),
                crate::word_as(owner)
            )
        );
    }
}

// Typed from 00482cd0
pub fn tes_description_save_description_data(e: &mut Engine, description: Ptr, chunk: u32) {
    const SLOT: u32 = 0x10;
    const CHUNK_DESC: u32 = 0x4353_4544;
    const FRAME_BYTES: u32 = 4;
    if description.is_null() {
        return;
    }
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_2d30,
        crate::dispatch::forward::tesdescription_forward_string_length(
            e,
            crate::word_as(description)
        )
    ) != 0
    {
        let size = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_2d30,
            crate::dispatch::forward::tesdescription_forward_string_length(
                e,
                crate::word_as(description)
            )
        )
        .wrapping_add(1);
        let text = e
            .vcall(description.addr(), SLOT, &args![0u32, CHUNK_DESC])
            .u32();
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_56f0,
            crate::forms::tesform::add_chunk_array(
                e,
                crate::word_as(chunk),
                crate::word_as(text),
                crate::word_as(size)
            )
        );
    } else {
        e.with_stack(FRAME_BYTES, |e, zero| {
            e.mem.set_u8(zero.addr(), 0);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_56f0,
                crate::forms::tesform::add_chunk_array(
                    e,
                    crate::word_as(chunk),
                    crate::word_as(zero),
                    1u32
                )
            );
        });
    }
}

// Typed from 00487490
pub fn tes_image_space_modifiable_form_init_item(e: &mut Engine, this: Ptr, owner: Ptr) {
    const FIELD_4: u32 = 4;
    const FRAME_BYTES: u32 = 4;
    const TES_FORM_TYPE: u32 = 0x0118_3028;
    const IMAGE_SPACE_MODIFIER_TYPE: u32 = 0x0118_62b8;
    const MISSING_ON_UNKNOWN_OWNER: u32 = 0x0101_cbe8;
    const SLOT: u32 = 0x130;
    const MISSING_ON_OWNER_NAME: u32 = 0x0101_cc80;
    const MISSING_ON_OWNER_ID: u32 = 0x0101_cc30;
    let base = this.addr();
    let loaded = e.mem.u32(base + FIELD_4);
    if loaded == 0 {
        return;
    }
    let id = e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), loaded);
        if !owner.is_null() {
            let file = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(e, crate::word_as(owner), crate::word_as(u32::MAX))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(
                    e,
                    crate::word_as(slot),
                    crate::word_as(file)
                )
            );
        }
        e.mem.u32(slot.addr())
    });
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    let modifier = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TES_FORM_TYPE),
            crate::word_as(IMAGE_SPACE_MODIFIER_TYPE),
            0u32
        )
    );
    e.mem.set_u32(base + FIELD_4, modifier);
    if e.mem.u32(base + FIELD_4) != 0 {
        return;
    }
    if owner.is_null() {
        e.call(0x005b_5e40, &args![MISSING_ON_UNKNOWN_OWNER, id]);
    } else {
        if e.call(0x0047_4cb0, &args![owner]).u32() != 0 {
            let name = e.vcall(owner.addr(), SLOT, &args![]).u32();
            e.call(0x005b_5e40, &args![MISSING_ON_OWNER_NAME, id, name]);
        } else {
            let owner_id = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, owner)
            );
            e.call(0x005b_5e40, &args![MISSING_ON_OWNER_ID, id, owner_id]);
        }
    }
}

// Typed from 00489fa0
pub fn tes_model_list_add_nif_file(e: &mut Engine, this: Ptr, name: u32) {
    const FRAME_BYTES: u32 = 4;
    const FIELD_4: u32 = 4;
    if engine_core::typed_call!(crate::forms::FAMILY,0x0048_9f20,crate::forms::models::contains_model(e,this,name); inline)
    {
        return;
    }
    let size = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(name))
    )
    .wrapping_add(1);
    let copy = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(copy),
            crate::word_as(size),
            crate::word_as(name)
        )
    );
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), copy);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5820,
            crate::ai::actor_state::highprocess_update_operator_new(
                e,
                crate::word_as(this.addr() + FIELD_4),
                crate::word_as(slot)
            )
        );
    });
}

// Typed from 0048a520
pub fn tes_model_texture_swap_save(
    e: &mut Engine,
    this: Ptr,
    model_chunk: u32,
    texture_chunk: u32,
    swap_chunk: u32,
) {
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_91d0,
        crate::forms::components::tes_model_save(
            e,
            crate::word_as(this),
            crate::word_as(model_chunk),
            crate::word_as(texture_chunk)
        )
    );
    e.with_stack(FRAME_BYTES, |e, out| {
        let block = out.addr();
        let size = out.addr() + FIELD_4;
        e.mem.set_u32(block, 0);
        e.mem.set_u32(size, 0);
        if engine_core::typed_call!(crate::forms::FAMILY,0x0048_a590,crate::forms::texture_swaps::pack(e,crate::word_as(this),crate::word_as(block),crate::word_as(size)); inline)
        {
            let data = e.mem.u32(block);
            let length = e.mem.u32(size);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5990,
                crate::forms::tesform::add_chunk_data(
                    e,
                    crate::word_as(swap_chunk),
                    crate::word_as(data),
                    crate::word_as(length)
                )
            );
            let data = e.mem.u32(block);
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(data))
            );
        }
    });
}

// Typed from 0048b920
pub fn tes_race_form_init_item(e: &mut Engine, this: Ptr, owner: Ptr) {
    const FIELD_4: u32 = 4;
    const FRAME_BYTES: u32 = 4;
    const TES_FORM_TYPE: u32 = 0x0118_3028;
    const RACE_TYPE: u32 = 0x0118_6370;
    const MISSING_ON_UNKNOWN_OWNER: u32 = 0x0101_d3a8;
    const SLOT: u32 = 0x130;
    const MISSING_ON_OWNER_NAME: u32 = 0x0101_d424;
    const MISSING_ON_OWNER_ID: u32 = 0x0101_d3e4;
    let base = this.addr();
    let loaded = e.mem.u32(base + FIELD_4);
    if loaded == 0 {
        return;
    }
    let id = e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), loaded);
        let file = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(e, crate::word_as(owner), crate::word_as(u32::MAX))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(e, crate::word_as(slot), crate::word_as(file))
        );
        e.mem.u32(slot.addr())
    });
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    let race = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TES_FORM_TYPE),
            crate::word_as(RACE_TYPE),
            0u32
        )
    );
    e.mem.set_u32(base + FIELD_4, race);
    if e.mem.u32(base + FIELD_4) != 0 {
        return;
    }
    if owner.is_null() {
        e.call(0x005b_5e40, &args![MISSING_ON_UNKNOWN_OWNER, id]);
    } else {
        if e.call(0x0047_4cb0, &args![owner]).u32() != 0 {
            let name = e.vcall(owner.addr(), SLOT, &args![]).u32();
            e.call(0x005b_5e40, &args![MISSING_ON_OWNER_NAME, id, name]);
        } else {
            let owner_id = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, owner)
            );
            e.call(0x005b_5e40, &args![MISSING_ON_OWNER_ID, id, owner_id]);
        }
    }
}

// Typed from 0048ca90
pub fn tes_reaction_form_load_game_ov2(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 4;
    const ARGUMENT_2: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_1: u32 = 1;
    let flagged = e.with_stack(FRAME_BYTES, |e, flags_at| {
        let flags = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(flags_at)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(e, crate::word_as(flags), crate::word_as(ARGUMENT))
        )
    });
    if !flagged {
        return;
    }
    e.inline_helper()
        .call(0x0048_bb10, &engine_core::args![this]);
    let count = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    e.with_stack(FRAME_BYTES, |e, item_at| {
        let mut index = 0u32;
        while index < count {
            let item = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_2))
            )
            .addr();
            e.mem.set_u32(item_at.addr(), item);
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_48e0,
                crate::save::load_game_buffer::load_form_id_into(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(item)
                )
            );
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(item + FIELD_4),
                    crate::word_as(ARGUMENT)
                )
            );
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(item + FIELD_8),
                    crate::word_as(ARGUMENT)
                )
            );
            crate::forms::unplaced_a_005::prepend(e, this.addr() + FIELD_4, item_at);
            index += FIELD_1;
        }
    });
}

// Typed from 0048d290
pub fn tes_spell_list_add_spell_ov3(e: &mut Engine, this: Ptr, form: u32) -> bool {
    const TES: u32 = 0x011c_3f2c;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_SPELL_ITEM: u32 = 0x0118_3060;
    const TYPE_TES_LEV_SPELL: u32 = 0x0118_7818;
    let tes = e.mem.u32(TES);
    if (engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_16b0,
        crate::cell_refs::fields::tes_data_handler_read_u8_at_61a(e, crate::word_as(tes))
    ) != 0)
    {
        engine_core::typed_call!(crate::forms::FAMILY,0x0048_d170,crate::forms::spell_lists::add(e,crate::word_as(this),crate::word_as(form)); inline);
        return true;
    }
    let spell = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_SPELL_ITEM),
            0u32
        )
    );
    let leveled = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_LEV_SPELL),
            0u32
        )
    );
    if spell != 0 {
        engine_core::typed_call!(crate::forms::FAMILY,0x0048_d170,crate::forms::spell_lists::add(e,crate::word_as(this),crate::word_as(spell)); inline)
    } else {
        if leveled != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_d210,
                crate::forms::inventory_updates::tes_spell_list_add_spell_ov2(
                    e,
                    crate::word_as(this),
                    crate::word_as(leveled)
                )
            )
        } else {
            false
        }
    }
}

// Typed from 0048d8d0
pub fn tesspelllist_update_spell_list(e: &mut Engine, this: Ptr, spell: u32) {
    const FRAME_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), spell);
        let list = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5330,
            crate::ai::combat_behavior::remove_list_item_by_pointer(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        );
    });
}

// Typed from 0049f8b0
pub fn initialize_offset(e: &mut Engine, this: Ptr, other: u32) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    for offset in [FIELD_4, FIELD_8, FIELD_C] {
        let value = e.mem.u32(other.wrapping_add(offset));
        e.mem.set_u32(this.addr() + offset, value);
    }
    this
}

// Typed from 0049f8f0
pub fn construct(e: &mut Engine, _this: Ptr, elements: u32, count: u32) {
    const STRIDE: u32 = 0xc;
    const ARGUMENT: u32 = 0xc;
    for index in 0..count {
        let place = index.wrapping_mul(STRIDE).wrapping_add(elements);
        let element = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_6da0,
            crate::pathing::placement_new::placement_new(
                e,
                crate::word_as(ARGUMENT),
                crate::word_as(place)
            )
        );
        if element != 0 {
            engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, element)
            );
        }
    }
}

// Typed from 0049fb50
pub fn invoke_placement_new_2(e: &mut Engine, _this: Ptr, array: u32, count: u32) {
    const ARGUMENT: u32 = 0x10;
    const SHIFT: u32 = 4;
    const FIELD_1: u32 = 1;
    let mut index = 0u32;
    while index < count {
        let place = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_6da0,
            crate::pathing::placement_new::placement_new(
                e,
                crate::word_as(ARGUMENT),
                crate::word_as((index << SHIFT).wrapping_add(array))
            )
        );
        if place != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0049_f1c0,
                crate::scene::containers::point_array_new(e, crate::word_as(place))
            );
        }
        index += FIELD_1;
    }
}

// Typed from 004a4500
pub fn initialize(e: &mut Engine, this: Ptr, result: Ptr, cursor: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const FRAME_BYTES: u32 = 4;
    const FIELD_8: u32 = 8;
    let list = this.addr();
    let node = e.mem.u32(cursor.addr());
    if node == e.mem.u32(list) {
        let next = e.mem.u32(node);
        e.mem.set_u32(cursor.addr(), next);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004a_4860,
            crate::forms::file_records::ni_pointer_initialize(
                e,
                crate::word_as(this),
                crate::word_as(result)
            )
        );
        return result;
    }
    if node == e.mem.u32(list + FIELD_4) {
        e.mem.set_u32(cursor.addr(), 0);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0057_cc40,
            crate::forms::fallout_shared::remove_tail(
                e,
                crate::word_as(this),
                crate::word_as(result)
            )
        );
        return result;
    }
    let previous = e.mem.u32(node + FIELD_4);
    let next = e.mem.u32(node);
    e.mem.set_u32(cursor.addr(), next);
    if previous != 0 {
        e.mem.set_u32(previous, next);
    }
    if next != 0 {
        e.mem.set_u32(next + FIELD_4, previous);
    }
    e.with_stack(FRAME_BYTES, |e, copy| {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0055_9a40,
            crate::scene::helpers::pointer_copy(
                e,
                crate::word_as(copy),
                crate::word_as(node + FIELD_8)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004a_4930,
            crate::forms::lifecycle::ni_pointer_invoke_ni_pointer_assign(
                e,
                crate::word_as(this),
                crate::word_as(node)
            )
        );
        let count = e.mem.u32(list + FIELD_8);
        e.mem.set_u32(list + FIELD_8, count.wrapping_sub(1));
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0055_9a40,
            crate::scene::helpers::pointer_copy(e, crate::word_as(result), crate::word_as(copy))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(copy))
        );
    });
    result
}

// Typed from 004a4810
pub fn destruct(e: &mut Engine, this: Ptr) {
    let allocator = e.with_stack(1, |e, local| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004a_4840,
            crate::forms::lifecycle::query_thread_memory_router(
                e,
                crate::word_as(local),
                this.addr()
            )
        )
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_4990,
        crate::forms::operations::clear(e, crate::word_as(this), crate::word_as(allocator))
    );
}

// Typed from 004a4860
pub fn ni_pointer_initialize(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    const M_PK_TAIL: u32 = 4;
    const M_PK_PREV: u32 = 4;
    const FRAME_BYTES: u32 = 4;
    const FIELD_8: u32 = 8;
    const M_UI_COUNT: u32 = 8;
    let node = e.mem.u32(this.addr());
    let next = e.mem.u32(node);
    e.mem.set_u32(this.addr(), next);
    if next == 0 {
        e.mem.set_u32(this.byte_add(M_PK_TAIL).addr(), 0);
    } else {
        e.mem
            .set_u32(((Ptr::<()>::new(next)).byte_add(M_PK_PREV)).addr(), 0);
    }
    e.with_stack(FRAME_BYTES, |e, temporary| {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0055_9a40,
            crate::scene::helpers::pointer_copy(
                e,
                crate::word_as(temporary),
                crate::word_as(node + FIELD_8)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004a_4930,
            crate::forms::lifecycle::ni_pointer_invoke_ni_pointer_assign(
                e,
                crate::word_as(this),
                crate::word_as(node)
            )
        );
        let count = e.mem.u32(this.byte_add(M_UI_COUNT).addr());
        e.mem
            .set_u32(this.byte_add(M_UI_COUNT).addr(), count.wrapping_sub(1));
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0055_9a40,
            crate::scene::helpers::pointer_copy(
                e,
                crate::word_as(result),
                crate::word_as(temporary)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(temporary))
        );
    });
    result
}

// Typed from 004a4c50
pub fn ni_pointer_invoke_ni_pointer_assign(e: &mut Engine, this: Ptr) {
    const POINTER_24: u32 = 0x24;
    const POINTER_28: u32 = 0x28;
    const POINTER_2C: u32 = 0x2c;
    let base = this.addr();
    for member in [POINTER_24, POINTER_28, POINTER_2C] {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base + member),
                engine_core::Ptr::new(0)
            )
        );
    }
}

// Typed from 004a9ab0
pub fn bgssceneinfo_construct(e: &mut Engine, _this: Ptr, first: u32, count: u32) {
    const SCENE_DATA_SIZE: u32 = 0x40;
    for index in 0..count {
        let address = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_6da0,
            crate::pathing::placement_new::placement_new(
                e,
                crate::word_as(SCENE_DATA_SIZE),
                crate::word_as(first.wrapping_add(index.wrapping_mul(SCENE_DATA_SIZE)))
            )
        );
        if address != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004a_7c80,
                crate::forms::lifecycle::scene_info_data_struct_query_memset(
                    e,
                    crate::word_as(address)
                )
            );
        }
    }
}

// Typed from 004b07e0
pub fn ni_t_array_get_m_us_size(e: &mut Engine, this: Ptr) -> u32 {
    const M_US_SIZE: u32 = 0xa;
    const M_P_BASE: u32 = 4;
    const STRIDE: u32 = 4;
    const M_US_E_SIZE: u32 = 0xc;
    let size = e.mem.u16(this.byte_add(M_US_SIZE).addr());
    if size == 0 {
        return 0;
    }
    let size = size.wrapping_sub(1);
    e.mem.set_u16(this.byte_add(M_US_SIZE).addr(), size);
    let slot = e
        .mem
        .u32(this.byte_add(M_P_BASE).addr())
        .wrapping_add(u32::from(size) * STRIDE);
    let element = e.mem.u32(slot);
    e.mem.set_u32(slot, 0);
    if element != 0 {
        let used = e.mem.u16(this.byte_add(M_US_E_SIZE).addr()).wrapping_sub(1);
        e.mem.set_u16(this.byte_add(M_US_E_SIZE).addr(), used);
    }
    element
}

// Typed from 004b0cf0
pub fn destruct_2(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 4;
    const FRAME_BYTES: u32 = 4;
    e.mem.set_u32(this.addr(), 0);
    let list = this.addr().wrapping_add(STEP);
    loop {
        if engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004a_4460,
            crate::scene::frame::list_is_empty(e, crate::word_as(list))
        ) {
            break;
        }
        e.with_stack(FRAME_BYTES, |e, temp| {
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(temp),
                    engine_core::Ptr::new(0)
                )
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_0f70,
                crate::forms::methods::invoke_handle_test(
                    e,
                    crate::word_as(list),
                    crate::word_as(temp)
                )
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(temp))
            );
        });
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004e_e8a0,
            crate::dispatch::decal_node::remove_head(e, crate::word_as(list))
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_e840,
        crate::dispatch::decal_node::destroy_list(e, crate::word_as(list))
    );
}

// Typed from 004b4910
pub fn globalfunc_query_point_count(e: &mut Engine, object: Ptr) -> u32 {
    const ARGUMENT: u32 = 0xc;
    const POINT3_EMPTY_CONSTRUCTOR: u32 = 0x0068_15c0;
    if object.is_null()
        || (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0045_6650,
            crate::forms::unplaced_members::member_fatigue(e, crate::word_as(object))
        ) == 0)
    {
        return 0;
    }
    let count = u32::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0045_6650,
        crate::forms::unplaced_members::member_fatigue(e, crate::word_as(object))
    ));
    let points = component_new_array(e, ARGUMENT, count, POINT3_EMPTY_CONSTRUCTOR);
    let transform = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(object))
    );
    let source = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0049_ec60,
        crate::cell_refs::methods::bgsautowater_get_step_3(e, crate::word_as(object))
    );
    let count = u32::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0045_6650,
        crate::forms::unplaced_members::member_fatigue(e, crate::word_as(object))
    ));
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4a10,
        crate::scene::unplaced_a_004::transform_points_dispatch(
            e,
            crate::word_as(count),
            crate::word_as(source),
            crate::word_as(points),
            crate::word_as(transform)
        )
    );
    points
}

// Typed from 004b5820
pub fn get_av_object_for_collidable(e: &mut Engine, collidable: Ptr) -> u32 {
    const FRAME_BYTES: u32 = 4;
    const FRAME_BYTES_2: u32 = 0xc;
    const CELL_FINDER: u32 = 0x011d_ea10;
    if collidable.is_null() {
        return 0;
    }
    let mut result = 0u32;
    let body = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_59f0,
        crate::forms::operations::globalfunc_query_in_order(e, crate::word_as(collidable))
    );
    let phantom = if body == 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_5950,
            crate::forms::operations::globalfunc_query_limit(e, crate::word_as(collidable))
        )
    } else {
        0u32
    };
    if body != 0 {
        let from_body = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_5a20,
            crate::forms::operations::cast_collision_property(
                e,
                crate::word_as(Ptr::<()>::new(body))
            )
        );
        if from_body != 0 {
            return engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_ddc0,
                engine_core::typed::leaf::word_at_8(e, from_body)
            );
        }
        let word = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b540,
            crate::dispatch::scene::handle_3d(e, crate::word_as(collidable))
        );
        let half = e.with_stack(FRAME_BYTES, |e, value| {
            let value = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x008c_71b0,
                crate::dispatch::refs::store_word(e, crate::word_as(value), crate::word_as(word))
            )
            .addr();
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3a20,
                crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(value))
            )
        });
        if half == 1 {
            e.with_stack(FRAME_BYTES_2, |e, position| {
                engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0068_15c0,
                    engine_core::typed::leaf::same_word(e, position)
                );
                let source = engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x004b_4ec0,
                    crate::scene::unplaced_a_004::motion_position_from_part(
                        e,
                        crate::word_as(body)
                    )
                )
                .addr();
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_8620,
                    crate::cell_refs::tes_p2::fn_00458620(
                        e,
                        crate::word_as(position),
                        crate::word_as(source)
                    )
                );
                let finder = e.mem.u32(CELL_FINDER);
                let cell = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_7620,
                    crate::cell_refs::tes::fn_00457620(
                        e,
                        crate::word_as(finder),
                        crate::word_as(position)
                    )
                );
                if (cell != 0)
                    && (engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0096_11e0,
                        crate::ai::actor_frame::word_at_18(e, crate::word_as(cell))
                    ) != 0)
                {
                    result = engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0096_11e0,
                        crate::ai::actor_frame::word_at_18(e, crate::word_as(cell))
                    );
                }
            });
        }
        return result;
    }
    let candidate = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_5ad0,
        crate::forms::operations::cast_alternate_collision_property(
            e,
            crate::word_as(Ptr::<()>::new(phantom))
        )
    );
    if candidate != 0 {
        result = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, candidate)
        );
    }
    if result == 0 {
        let world_object = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_5a80,
            crate::forms::operations::globalfunc_query_3(
                e,
                crate::word_as(Ptr::<()>::new(phantom))
            )
        );
        if world_object != 0 {
            result = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_5c80,
                crate::havok::world_object::get_av_object(e, crate::word_as(world_object), 0u32)
            );
        }
    }
    result
}

// Typed from 004b5a50
pub fn globalfunc_query_world_object_get_property(e: &mut Engine, object: Ptr) -> u32 {
    const FRAME_BYTES: u32 = 8;
    const WORLD_OBJECT_PROPERTY_KEY: u32 = 0x0126_7b70;
    e.with_stack(FRAME_BYTES, |e, out| {
        let property = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5ef0,
            crate::havok::bodies::world_object_property(
                e,
                out,
                object.addr(),
                WORLD_OBJECT_PROPERTY_KEY
            )
        );
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, property)
        )
    })
}

// Typed from 004b66d0
pub fn get_collision_object_count_in_scene_graph(
    e: &mut Engine,
    root: Ptr,
    first_flag: bool,
    second_flag: bool,
    third_flag: bool,
) -> u32 {
    const FRAME_BYTES: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const VALUE: u32 = 0x12;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const COUNT_CALLBACK: u32 = 0x004b_6740;
    e.with_stack(FRAME_BYTES, |e, context| {
        e.mem.set_u8(context.addr() + FIELD_4, 1);
        e.mem.set_u32(context.addr() + FIELD_8, VALUE);
        e.mem.set_u32(context.addr() + FIELD_C, 0);
        e.mem.set_u32(
            context.addr() + FIELD_18,
            component_walk_flags(first_flag, second_flag, third_flag),
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_8900,
            crate::havok::display_streams::visit_request_targets(
                e,
                crate::word_as(root),
                crate::word_as(context),
                crate::word_as(COUNT_CALLBACK)
            )
        );
        e.mem.u32(context.addr() + FIELD_C)
    })
}

// Typed from 004b6810
pub fn globalfunc_update_walk_scene_graph(
    e: &mut Engine,
    root: Ptr,
    value: u32,
    first_flag: bool,
    second_flag: bool,
    third_flag: bool,
) -> i32 {
    const FRAME_BYTES: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const VALUE: u32 = 0x12;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIND_CALLBACK: u32 = 0x004b_68a0;
    e.with_stack(FRAME_BYTES, |e, context| {
        e.mem.set_u8(context.addr() + FIELD_4, 1);
        e.mem.set_u32(context.addr() + FIELD_8, VALUE);
        e.mem.set_u32(context.addr() + FIELD_C, 0);
        e.mem.set_u32(context.addr() + FIELD_10, value);
        e.mem.set_u32(context.addr() + FIELD_14, u32::MAX);
        e.mem.set_u32(
            context.addr() + FIELD_18,
            component_walk_flags(first_flag, second_flag, third_flag),
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_8900,
            crate::havok::display_streams::visit_request_targets(
                e,
                crate::word_as(root),
                crate::word_as(context),
                crate::word_as(FIND_CALLBACK)
            )
        );
        e.mem.i32(context.addr() + FIELD_14)
    })
}

// Typed from 004b6980
pub fn globalfunc_update_walk_scene_graph_2(
    e: &mut Engine,
    root: Ptr,
    index: u32,
    first_flag: bool,
    second_flag: bool,
    third_flag: bool,
) -> u32 {
    const FRAME_BYTES: u32 = 0x1c;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const SELECT_CALLBACK: u32 = 0x004b_6a00;
    e.with_stack(FRAME_BYTES, |e, context| {
        component_start_walk_context(e, context);
        e.mem.set_u32(context.addr() + FIELD_C, 0);
        e.mem.set_u32(context.addr() + FIELD_10, 0);
        e.mem.set_u32(context.addr() + FIELD_14, index);
        e.mem.set_u32(
            context.addr() + FIELD_18,
            component_walk_flags(first_flag, second_flag, third_flag),
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_8900,
            crate::havok::display_streams::visit_request_targets(
                e,
                crate::word_as(root),
                crate::word_as(context),
                crate::word_as(SELECT_CALLBACK)
            )
        );
        e.mem.u32(context.addr() + FIELD_10)
    })
}

// Typed from 004b6ae0
pub fn get_havok_world_object_count_in_scene_graph(e: &mut Engine, root: Ptr) -> u32 {
    const FRAME_BYTES: u32 = 0x1c;
    const FIELD_C: u32 = 0xc;
    const HAVOK_COUNT_CALLBACK: u32 = 0x004b_6b20;
    e.with_stack(FRAME_BYTES, |e, context| {
        component_start_walk_context(e, context);
        e.mem.set_u32(context.addr() + FIELD_C, 0);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_8900,
            crate::havok::display_streams::visit_request_targets(
                e,
                crate::word_as(root),
                crate::word_as(context),
                crate::word_as(HAVOK_COUNT_CALLBACK)
            )
        );
        e.mem.u32(context.addr() + FIELD_C)
    })
}

// Typed from 004b6b60
pub fn globalfunc_update_walk_scene_graph_3(e: &mut Engine, root: Ptr, value: u32) -> i32 {
    const FRAME_BYTES: u32 = 0x1c;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const HAVOK_FIND_CALLBACK: u32 = 0x004b_6bc0;
    e.with_stack(FRAME_BYTES, |e, context| {
        component_start_walk_context(e, context);
        e.mem.set_u32(context.addr() + FIELD_C, 0);
        e.mem.set_u32(context.addr() + FIELD_10, value);
        e.mem.set_u32(context.addr() + FIELD_14, u32::MAX);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_8900,
            crate::havok::display_streams::visit_request_targets(
                e,
                crate::word_as(root),
                crate::word_as(context),
                crate::word_as(HAVOK_FIND_CALLBACK)
            )
        );
        e.mem.i32(context.addr() + FIELD_14)
    })
}

// Typed from 004b6c20
pub fn globalfunc_update_walk_scene_graph_4(e: &mut Engine, root: Ptr, index: u32) -> u32 {
    const FRAME_BYTES: u32 = 0x1c;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const HAVOK_INDEX_CALLBACK: u32 = 0x004b_6c70;
    e.with_stack(FRAME_BYTES, |e, context| {
        component_start_walk_context(e, context);
        e.mem.set_u32(context.addr() + FIELD_C, 0);
        e.mem.set_u32(context.addr() + FIELD_10, 0);
        e.mem.set_u32(context.addr() + FIELD_14, index);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_8900,
            crate::havok::display_streams::visit_request_targets(
                e,
                crate::word_as(root),
                crate::word_as(context),
                crate::word_as(HAVOK_INDEX_CALLBACK)
            )
        );
        e.mem.u32(context.addr() + FIELD_10)
    })
}

// Typed from 004bfb70
pub fn inventorychanges_update_hot_key_table_set(
    e: &mut Engine,
    this: u32,
    index: i32,
    value: u32,
) {
    const FRAME_BYTES: u32 = 4;
    const HOT_KEY_TABLE: u32 = 0xe3c;
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a110,
            crate::forms::components::object_set(
                e,
                crate::word_as(this + HOT_KEY_TABLE),
                crate::word_as(index),
                crate::word_as(slot)
            )
        );
    });
}

// Typed from 004d6340
pub fn init_common_controls_ex_update_init_common_controls_ex(
    e: &mut Engine,
    this: Ptr,
    left: u32,
    top: u32,
    width: u32,
    height: u32,
) {
    const FRAME_BYTES: u32 = 0x44;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_3C: u32 = 0x3c;
    const VALUE: u32 = 8;
    const FIELD_4: u32 = 4;
    const VALUE_2: u32 = 2;
    const VALUE_3: u32 = 3;
    const VALUE_4: u32 = 0x004d_75b0;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 0x7f00;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const RECORD: u32 = 0x0118_9338;
    const FIELD_24: u32 = 0x24;
    const FIELD_20: u32 = 0x20;
    const FIELD_28: u32 = 0x28;
    const VALUE_5: u32 = 0x00ce_0200;
    const RECORD_2: u32 = 0x5001_0007;
    const RECORD_3: u32 = 0x0102_0e24;
    const RECORD_4: u32 = 0x0101_1584;
    let base = this.addr();
    e.with_stack(FRAME_BYTES, |e, frame| {
        let class = frame.addr();
        let rect = class + FIELD_2C;
        let controls = class + FIELD_3C;
        e.mem.set_u32(controls, VALUE);
        e.mem.set_u32(controls + FIELD_4, VALUE_2);
        e.call(0x00fd_f024, &args![controls]);
        e.mem.set_u32(class, VALUE_3);
        e.mem.set_u32(class + FIELD_4, VALUE_4);
        e.mem.set_u32(class + FIELD_8, 0);
        e.mem.set_u32(class + FIELD_C, 0);
        let module = e.mem.u32(base);
        e.mem.set_u32(class + FIELD_10, module);
        let icon = e.call(0x00fd_f280, &args![0u32, ARGUMENT]).u32();
        e.mem.set_u32(class + FIELD_14, icon);
        let cursor = e.call(0x00fd_f2a0, &args![0u32, ARGUMENT]).u32();
        e.mem.set_u32(class + FIELD_18, cursor);
        let brush = e.call(0x00fd_f03c, &args![0u32]).u32();
        e.mem.set_u32(class + FIELD_1C, brush);
        let class_name = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(RECORD)); words RECORD; unused 0u32);
        e.mem.set_u32(class + FIELD_24, class_name);
        e.mem.set_u32(class + FIELD_20, 0);
        e.call(0x00fd_f2b4, &args![class]);
        e.mem.set_u32(class + FIELD_28, VALUE_5);
        let module = e.mem.u32(base);
        let style = e.mem.u32(class + FIELD_28);
        let title = e.mem.u32(base + FIELD_2C);
        let class_name = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(RECORD)); words RECORD; unused 0u32);
        let frame_window = e
            .call(
                0x00fd_f2b8,
                &args![
                    0u32, class_name, title, style, left, top, width, height, 0u32, 0u32, module,
                    0u32
                ],
            )
            .u32();
        e.mem.set_u32(base + FIELD_8, frame_window);
        e.mem.set_u32(class + FIELD_28, RECORD_2);
        let frame_window = e.mem.u32(base + FIELD_8);
        e.call(0x00fd_f2bc, &args![frame_window, rect]);
        let module = e.mem.u32(base);
        let frame_window = e.mem.u32(base + FIELD_8);
        let height = e
            .mem
            .u32(rect + FIELD_C)
            .wrapping_sub(e.mem.u32(rect + FIELD_4))
            .wrapping_add(1);
        let width = e
            .mem
            .u32(rect + FIELD_8)
            .wrapping_sub(e.mem.u32(rect))
            .wrapping_add(1);
        let style = e.mem.u32(class + FIELD_28);
        let tree = e
            .call(
                0x00fd_f2b8,
                &args![
                    0u32,
                    RECORD_3,
                    RECORD_4,
                    style,
                    0u32,
                    0u32,
                    width,
                    height,
                    frame_window,
                    0u32,
                    module,
                    0u32
                ],
            )
            .u32();
        e.mem.set_u32(base + FIELD_C, tree);
    });
}

// Typed from 004d64c0
pub fn tvm_setimagelist_update_item_text(e: &mut Engine, this: Ptr, root: u32, title: u32) {
    const FIELD_18: u32 = 0x18;
    const FIELD_14: u32 = 0x14;
    const FIELD_C: u32 = 0xc;
    const TVM_SETIMAGELIST: u32 = 0x1109;
    const FRAME_BYTES: u32 = 0x30;
    const FIELD_4: u32 = 4;
    const TVI_LAST: u32 = 0xffff_0002;
    const FIELD_8: u32 = 8;
    const VALUE: u32 = 0x27;
    const TVI_ROOT: u32 = 0xffff_0000;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 0xa;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(base + FIELD_18))
    );
    let images = e.mem.u32(base + FIELD_14);
    let tree = e.mem.u32(base + FIELD_C);
    component_send_message(e, tree, TVM_SETIMAGELIST, 0, images);
    e.with_stack(FRAME_BYTES, |e, item| {
        let item = item.addr();
        e.mem.set_u32(item + FIELD_4, TVI_LAST);
        e.mem.set_u32(item + FIELD_8, VALUE);
        e.mem.set_u32(item, TVI_ROOT);
        let text = if title != 0 {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(title)); words title; unused 0u32)
        } else {
            e.mem.u32(base + FIELD_2C)
        };
        e.mem.set_u32(item + FIELD_18, text);
        e.mem.set_u32(item + FIELD_20, 0);
        let image = e.mem.u32(item + FIELD_20);
        e.mem.set_u32(item + FIELD_24, image);
        e.mem.set_u32(item + FIELD_2C, root);
        let created = component_insert_item(e, base, item);
        e.mem.set_u32(base + FIELD_10, created);
    });
    let root_item = e.mem.u32(base + FIELD_10);
    e.inline_helper()
        .call(0x004d_66d0, &args![this, root_item, Ptr::<()>::new(root)]);
    let frame_window = e.mem.u32(base + FIELD_8);
    e.call(0x00fd_f288, &args![frame_window, ARGUMENT]);
    let frame_window = e.mem.u32(base + FIELD_8);
    e.call(0x00fd_f284, &args![frame_window]);
}

// Typed from 004d8a20
pub fn get_offset(e: &mut Engine, this: Ptr, index: u16) -> u32 {
    const FIELD_38: u32 = 0x38;
    const STRIDE: u32 = 4;
    let array = e.mem.u32(this.addr() + FIELD_38);
    e.mem.u32(array.wrapping_add(u32::from(index) * STRIDE))
}

// Typed from 004dea80
pub fn bs_custom_splatter_extra_data_construct(e: &mut Engine, this: Ptr, data: Ptr) -> Ptr {
    const CUSTOM_SPLATTER_EXTRA_DATA_VTABLE: u32 = 0x0102_28c4;
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    const FIELD_C: u32 = 0xc;
    let tag = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_e890,
        crate::forms::fields::read_splatter_tag(e)
    ))
    .ptr::<()>();
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b440,
        crate::nimain::extra_data::construct_with_name(e, this, tag)
    );
    e.mem
        .set_u32(this.addr(), CUSTOM_SPLATTER_EXTRA_DATA_VTABLE);
    for word in 0..COUNT {
        let value = e.mem.u32(data.addr() + VALUE * word);
        e.mem.set_u32((this.addr() + FIELD_C) + VALUE * word, value);
    }
    this
}

// Typed from 004e0800
pub fn initialize_globals(e: &mut Engine) {
    const SPLATTER_ENABLED: u32 = 0x011c_7834;
    const SPLATTER_OBJECT: u32 = 0x011c_786c;
    const SPLATTER_CAMERA: u32 = 0x011c_7840;
    const COUNT: u32 = 3;
    const SPLATTER_TEXTURES: u32 = 0x011c_7860;
    const VALUE: u32 = 4;
    if e.mem.u8(SPLATTER_ENABLED) != 0 {
        let object = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, SPLATTER_OBJECT)
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004d_ef90,
            crate::scene::unplaced_a_004::node_clear_temp_effects(e, crate::word_as(object))
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(SPLATTER_OBJECT),
                engine_core::Ptr::new(0)
            )
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(SPLATTER_CAMERA),
                engine_core::Ptr::new(0)
            )
        );
    }
    e.mem.set_u8(SPLATTER_ENABLED, 0u8);
    for i in 0..COUNT {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(SPLATTER_TEXTURES + VALUE * i),
                engine_core::Ptr::new(0)
            )
        );
    }
}

// Typed from 004ee9f0
pub fn construct_2(e: &mut Engine, this: Ptr, object: u32, source: u32) -> Ptr {
    const CONSTRUCTED_VTABLE: u32 = 0x0101_de3c;
    const FIELD_74: u32 = 0x74;
    const FIELD_20: u32 = 0x20;
    const FIELD_60: u32 = 0x60;
    const FRAME_BYTES: u32 = 0x10;
    const ARGUMENT: u32 = 0x101;
    let prepared = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a3_2a10,
        crate::animation::controller_sequence::fn_00a32a10(
            e,
            crate::word_as(this),
            crate::word_as(prepared),
            0u32,
            1u32
        )
    );
    e.mem.set_u32(this.addr(), CONSTRUCTED_VTABLE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.addr() + FIELD_74),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr() + FIELD_74),
            crate::word_as(object)
        )
    );
    let first = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_0300,
        crate::interface::interface_ranges::fn_00700300(e, crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr() + FIELD_20),
            crate::word_as(first)
        )
    );
    let second = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_5f80,
        crate::forms::fields::read_u32_at_60_2(e, crate::word_as(source))
    );
    e.mem.set_u32(this.addr() + FIELD_60, second);
    let third = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006c_9900,
        crate::pathing::search::at_5c(e, crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_eae0,
        crate::dispatch::forward::forward_to_member_member_set(
            e,
            crate::word_as(this),
            crate::word_as(third)
        )
    );
    e.with_stack(FRAME_BYTES, |e, scope| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_d0c0,
            crate::cell_refs::methods::bipedanim_initialize(
                e,
                crate::word_as(scope),
                crate::word_as(ARGUMENT)
            )
        );
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a3_43c0,
            crate::animation::controller_sequence::fn_00a343c0(
                e,
                crate::word_as(source),
                crate::word_as(this),
                crate::word_as(scope)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_d1d0,
            crate::cell_refs::methods::bipedanim_set_slot(e, crate::word_as(scope))
        );
    });
    this
}

// Typed from 004fa4b0
pub fn query_string_compare(e: &mut Engine, a: Ptr, b: Ptr) -> i32 {
    const FIELD_4: u32 = 4;
    let pa = e.mem.i8(a.addr());
    let pb = e.mem.i8(b.addr());
    if pa > pb {
        -1
    } else {
        if pa < pb {
            1
        } else {
            let sa = e.mem.u32(a.addr() + FIELD_4);
            let sb = e.mem.u32(b.addr() + FIELD_4);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_8b20,
                crate::dispatch::forward::forward_strcmp(e, crate::word_as(sa), crate::word_as(sb))
            )
        }
    }
}

// Typed from 004faaa0
pub fn casino_data_endian(e: &mut Engine, this: Ptr) {
    const COUNT: u32 = 0xd;
    const VALUE: u32 = 4;
    for index in 0..COUNT {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(
                e,
                crate::word_as(this.addr() + VALUE * index),
                0u32
            )
        );
    }
}

// Typed from 004fc4b0
pub fn bgsplaceablewater_update_form_flag_8(e: &mut Engine, this: Ptr) {
    const FIELD_4C: u32 = 0x4c;
    const FRAME_BYTES: u32 = 4;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_PLACEABLE_WATER_FORM: u32 = 0x0118_4118;
    const DEFAULT_WATER_FORM: u32 = 0x011c_a53c;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    let base = this.addr();
    let id = e.mem.u32(base + FIELD_4C);
    if id != 0 {
        let resolved = e.with_stack(FRAME_BYTES, |e, slot| {
            e.mem.set_u32(slot.addr(), id);
            let file = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(u32::MAX))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(
                    e,
                    crate::word_as(slot),
                    crate::word_as(file)
                )
            );
            let id = e.mem.u32(slot.addr());
            let form = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            );
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    0u32,
                    crate::word_as(TYPE_TES_FORM),
                    crate::word_as(TYPE_PLACEABLE_WATER_FORM),
                    0u32
                )
            )
        });
        e.mem.set_u32(base + FIELD_4C, resolved);
    }
    if e.mem.u32(base + FIELD_4C) == 0 {
        let fallback = e.mem.u32(DEFAULT_WATER_FORM);
        e.mem.set_u32(base + FIELD_4C, fallback);
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 004fc7b0
pub fn bgs_placeable_water_save(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    const CHUNK_MODL: u32 = 0x4c44_4f4d;
    const CHUNK_MODT: u32 = 0x5444_4f4d;
    const FRAME_BYTES: u32 = 8;
    const FIELD_48: u32 = 0x48;
    const ARGUMENT: u32 = 8;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_4: u32 = 4;
    const CHUNK_DNAM: u32 = 0x4d41_4e44;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_91d0,
        crate::forms::components::tes_model_save(
            e,
            crate::word_as(this.addr() + FIELD_30),
            crate::word_as(CHUNK_MODL),
            crate::word_as(CHUNK_MODT)
        )
    );
    e.with_stack(FRAME_BYTES, |e, block| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_19f0,
            crate::forms::unplaced_a_001::stage_data_construct(e, block)
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(
                e,
                crate::word_as(block),
                crate::word_as(this.addr() + FIELD_48),
                crate::word_as(ARGUMENT)
            )
        );
        let water = e.mem.u32(this.addr() + FIELD_4C);
        let water_id = if water == 0 {
            0u32
        } else {
            engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, water)
            )
        };
        e.mem.set_u32(block.addr() + FIELD_4, water_id);
        if (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        ) != 0)
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_2230,
                crate::forms::lifecycle::tesdatahandler_invoke_swap_word(e, crate::word_as(block))
            );
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5990,
            crate::forms::tesform::add_chunk_data(
                e,
                crate::word_as(CHUNK_DNAM),
                crate::word_as(block),
                crate::word_as(ARGUMENT)
            )
        );
        if (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        ) != 0)
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_2230,
                crate::forms::lifecycle::tesdatahandler_invoke_swap_word(e, crate::word_as(block))
            );
        }
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 004fccf0
pub fn bgs_projectile_data_endian(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const FIELD_44: u32 = 0x44;
    const FIELD_48: u32 = 0x48;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_50: u32 = 0x50;
    for offset in [
        FIELD_0, FIELD_4, FIELD_8, FIELD_C, FIELD_18, FIELD_1C, FIELD_20, FIELD_2C, FIELD_30,
        FIELD_34, FIELD_44, FIELD_48, FIELD_4C, FIELD_50,
    ] {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(
                e,
                crate::word_as(this.addr() + offset),
                0u32
            )
        );
    }
}

// Typed from 004fe7c0
pub fn bgs_talking_activator_init_item(e: &mut Engine, this: Ptr) {
    const FIELD_90: u32 = 0x90;
    const FIELD_94: u32 = 0x94;
    const FRAME_BYTES: u32 = 4;
    const CAST_SOURCE_TYPE: u32 = 0x0118_3028;
    const CAST_TARGET_TYPE: u32 = 0x0118_6318;
    const SLOT: u32 = 0x130;
    const VOICE_TYPE_WARNING: u32 = 0x0102_5720;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_0770,
        crate::forms::component_queries::tes_object_acti_init_item(e, crate::word_as(this))
    );
    let base = this.addr();
    e.mem.set_u32(base + FIELD_90, 0);
    let voice_id = e.mem.u32(base + FIELD_94);
    if voice_id != 0 {
        e.with_stack(FRAME_BYTES, |e, id| {
            e.mem.set_u32(id.addr(), voice_id);
            let file = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(u32::MAX))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(
                    e,
                    crate::word_as(id),
                    crate::word_as(file)
                )
            );
            let id_value = e.mem.u32(id.addr());
            let form = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id_value))
            );
            let voice = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    0u32,
                    crate::word_as(CAST_SOURCE_TYPE),
                    crate::word_as(CAST_TARGET_TYPE),
                    0u32
                )
            );
            e.mem.set_u32(base + FIELD_94, voice);
            if e.mem.u32(base + FIELD_94) == 0 {
                let form_id = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0084_e3a0,
                    engine_core::typed::leaf::word_at_c(e, this)
                );
                let name = e.vcall(base, SLOT, &args![]).u32();
                let id_value = e.mem.u32(id.addr());
                e.call(
                    0x005b_5e40,
                    &args![VOICE_TYPE_WARNING, id_value, name, form_id],
                );
            }
        });
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 004ff150
pub fn bgstalkingactivator_update_list_add(e: &mut Engine, reference: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const RADIO_STATION_LIST: u32 = 0x011c_8264;
    if reference.is_null() {
        return;
    }
    let form = Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    ));
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_ede0,
        crate::forms::operations::bgs_talking_activator_is_radio_station(e, crate::word_as(form))
    ) {
        e.with_stack(FRAME_BYTES, |e, item| {
            e.mem.set_u32(item.addr(), reference.addr());
            crate::forms::unplaced_a_005::prepend(e, RADIO_STATION_LIST, item);
        });
    }
}

// Typed from 004ff800
pub fn bgs_save_game_buffer_invoke_change_flags(e: &mut Engine, this: Ptr, buffer: u32) {
    const FRAME_BYTES: u32 = 4;
    const FLAG_FORM: u32 = 0x0080_0000;
    const FIELD_90: u32 = 0x90;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_1860,
        crate::forms::file_records::invoke_buffer(e, crate::word_as(this), crate::word_as(buffer))
    );
    let flagged = e.with_stack(FRAME_BYTES, |e, local| {
        let flags = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(local)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(
                e,
                crate::word_as(flags),
                crate::word_as(FLAG_FORM)
            )
        )
    });
    if flagged {
        let form = e.mem.u32(this.addr() + FIELD_90);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(form), 0u32)
        );
    }
}

// Typed from 004ff850
pub fn bgs_load_game_buffer_invoke_change_flags(e: &mut Engine, this: Ptr, buffer: u32) {
    const FRAME_BYTES: u32 = 4;
    const FLAG_FORM: u32 = 0x0080_0000;
    const FIELD_90: u32 = 0x90;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_18c0,
        crate::forms::file_records::bgs_load_game_buffer_invoke_buffer(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    let flagged = e.with_stack(FRAME_BYTES, |e, local| {
        let flags = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(local)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(
                e,
                crate::word_as(flags),
                crate::word_as(FLAG_FORM)
            )
        )
    });
    if flagged {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_48e0,
            crate::save::load_game_buffer::load_form_id_into(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr() + FIELD_90)
            )
        );
    }
}

// Typed from 004ff8a0
pub fn update_change_flags(e: &mut Engine, this: Ptr, buffer: u32) {
    const FRAME_BYTES: u32 = 4;
    const FLAG_FORM: u32 = 0x0080_0000;
    const FIELD_90: u32 = 0x90;
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_46d4;
    let base = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(buffer))
    );
    let flagged = e.with_stack(FRAME_BYTES, |e, local| {
        let flags = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(local)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(
                e,
                crate::word_as(flags),
                crate::word_as(FLAG_FORM)
            )
        )
    });
    if flagged {
        let resolved = if e.mem.u32(base + FIELD_90) == 0 {
            0u32
        } else {
            let id = e.mem.u32(base + FIELD_90);
            let form = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            );
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    0u32,
                    crate::word_as(RECORD),
                    crate::word_as(RECORD_2),
                    0u32
                )
            )
        };
        e.mem.set_u32(base + FIELD_90, resolved);
    }
}

// Typed from 004ff930
pub fn update_has_flags(e: &mut Engine, this: Ptr, buffer: u32) {
    const FRAME_BYTES: u32 = 4;
    const FLAG_FORM: u32 = 0x0080_0000;
    const FIELD_90: u32 = 0x90;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(buffer))
    );
    let flagged = e.with_stack(FRAME_BYTES, |e, local| {
        let flags = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce30,
            crate::extra_data::classes::buffer_flags_to(
                e,
                crate::word_as(buffer),
                crate::word_as(local)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(
                e,
                crate::word_as(flags),
                crate::word_as(FLAG_FORM)
            )
        )
    });
    if flagged {
        e.mem.set_u32(this.addr() + FIELD_90, 0);
    }
}

// Typed from 0050a120
pub fn invoke_offset(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_7a90,
        crate::magic::effect_setting::swap_half(e, crate::word_as(base + FIELD_4), 0u32)
    );
    for offset in [FIELD_8, FIELD_C, FIELD_10, FIELD_14, FIELD_18] {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(e, crate::word_as(base + offset), 0u32)
        );
    }
}

// Typed from 0050ca00
pub fn tes_object_ligh_init_item(e: &mut Engine, this: Ptr) {
    const FIELD_78: u32 = 0x78;
    const FIELD_94: u32 = 0x94;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_B8: u32 = 0xb8;
    const FRAME_BYTES: u32 = 4;
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_32fc;
    const SLOT: u32 = 0x130;
    const RECORD_3: u32 = 0x0102_9064;
    let base = this.addr();
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cd90,
        crate::forms::inventory_updates::tes_scriptable_form_init_item(
            e,
            crate::word_as(base + FIELD_78),
            crate::word_as(this)
        )
    );
    {
        let arg0 = base + FIELD_94;
        let arg1 = this;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_8be0, crate::forms::impact_records::bgs_destructible_object_form_init_item(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_aa80,
        crate::forms::texture_swaps::resolve(
            e,
            crate::word_as(base + FIELD_3C),
            crate::word_as(this)
        )
    );
    if e.mem.u32(base + FIELD_B8) != 0 {
        e.with_stack(FRAME_BYTES, |e, id_at| {
            let id = e.mem.u32(base + FIELD_B8);
            e.mem.set_u32(id_at.addr(), id);
            let file = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(u32::MAX))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(
                    e,
                    crate::word_as(id_at),
                    crate::word_as(file)
                )
            );
            let id = e.mem.u32(id_at.addr());
            let form = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            );
            let sound = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    0u32,
                    crate::word_as(RECORD),
                    crate::word_as(RECORD_2),
                    0u32
                )
            );
            e.mem.set_u32(base + FIELD_B8, sound);
            if e.mem.u32(base + FIELD_B8) == 0 {
                let name = e.vcall(base, SLOT, &args![]).u32();
                let id = e.mem.u32(id_at.addr());
                e.call(0x005b_5e40, &args![RECORD_3, id, name]);
            }
        });
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, true);
}

// Typed from 0050dd50
pub fn update_after_change(e: &mut Engine, this: Ptr, color: Ptr) {
    const STEP: u32 = 0xe0;
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    let to = this.addr().wrapping_add(STEP);
    for i in 0..COUNT {
        let word = e.mem.u32(color.addr().wrapping_add(VALUE * i));
        e.mem.set_u32(to.wrapping_add(VALUE * i), word);
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_c2c0,
        crate::game_update::cell_frame::light_bump_revision(e, crate::word_as(this))
    );
}

// Typed from 00510080
pub fn ni_av_object_test_slot(e: &mut Engine, this: Ptr) -> bool {
    const SLOT: u32 = 0x174;
    const FRAME_BYTES: u32 = 0xc;
    let node = e.vcall(this.addr(), SLOT, &args![0u32]).u32();
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(node))
    );
    e.with_stack(FRAME_BYTES, |e, point| {
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(point), crate::word_as(0.0f32.to_bits()), 0u8, 0u8); words point, 0.0f32.to_bits(), 0u32, 0u32);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(node), crate::word_as(point)));
    });
    true
}

// Typed from 005100d0
pub fn clear_offset(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    for offset in [FIELD_0, FIELD_4, FIELD_8, FIELD_C] {
        e.mem.set_u32(this.addr() + offset, 0);
    }
    this
}

// Typed from 005103d0
pub fn query_string_data(
    e: &mut Engine,
    this: Ptr,
    needle: u32,
    position: u32,
    length: u32,
) -> u32 {
    const STRING_SIZE: u32 = 0x14;
    const NOT_FOUND: u32 = 0x0101_73f0;
    let size = e.mem.u32(this.addr() + STRING_SIZE);
    if (length == 0) && (position <= size) {
        return position;
    }
    if position < size {
        let mut left = size.wrapping_sub(position);
        if length <= left {
            left = left.wrapping_sub(length.wrapping_sub(1));
            let mut start = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0044_a970,
                crate::forms::debug_string::string_characters(e, crate::word_as(this))
            )
            .wrapping_add(position);
            loop {
                let found = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0051_04d0,
                    crate::forms::methods::query_memchr(
                        e,
                        crate::word_as(start),
                        crate::word_as(left),
                        crate::word_as(needle)
                    )
                );
                if found == 0 {
                    break;
                }
                if engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0051_04b0,
                    crate::dispatch::forward::forward_memcmp(
                        e,
                        crate::word_as(found),
                        crate::word_as(needle),
                        crate::word_as(length)
                    )
                ) == 0
                {
                    let data = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0044_a970,
                        crate::forms::debug_string::string_characters(e, crate::word_as(this))
                    );
                    return found.wrapping_sub(data);
                }
                left = left.wrapping_sub(found.wrapping_sub(start).wrapping_add(1));
                start = found.wrapping_add(1);
            }
        }
    }
    e.mem.u32(NOT_FOUND)
}

// Typed from 00510ea0
pub fn xato_update_frame_bytes(e: &mut Engine, this: Ptr, text_data: u32, text_lengths: u32) {
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_88: u32 = 0x88;
    e.with_stack(FRAME_BYTES, |e, text| {
        e.mem.set_u32(text.addr(), text_data);
        e.mem.set_u32(text.addr() + FIELD_4, text_lengths);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0043_8470,
            crate::extra_data::object_templates::bs_string_t_set(
                e,
                crate::word_as(this.addr() + FIELD_88),
                crate::word_as(text)
            )
        );
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(text))
        );
    });
}

// Typed from 00511120
pub fn tes_object_acti_invoke_form(e: &mut Engine, this: Ptr, source: u32) {
    const SLOT: u32 = 0x140;
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    let other = component_cast_to_activator(e, source);
    if other == 0 {
        return;
    }
    let value = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_d3a0,
        crate::forms::fields::read_u32_at_74(e, crate::word_as(other))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_ebb0,
        crate::forms::fields::bgstalkingactivator_write_u32_at_74(
            e,
            crate::word_as(this),
            crate::word_as(value)
        )
    );
    let value = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_7840,
        crate::magic::effect_setting::enchant_effect(e, crate::word_as(other))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_ebd0,
        crate::forms::fields::bgstalkingactivator_write_u32_at_7c(
            e,
            crate::word_as(this),
            crate::word_as(value)
        )
    );
    let value = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_7820,
        crate::magic::effect_setting::effect_shader(e, crate::word_as(other))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_2a80,
        crate::cell_refs::fields::modelloader_write_u32_at_78(
            e,
            crate::word_as(this),
            crate::word_as(value)
        )
    );
    let value = e.vcall(other, SLOT, &args![]).u32();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008a_c890,
        crate::ai::actor_life_state::set_word_80(e, crate::word_as(this), crate::word_as(value))
    );
    let value = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_d3c0,
        crate::forms::fields::read_u32_at_84(e, crate::word_as(other))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_b090,
        crate::forms::bgs_explosion::set_word_84(e, crate::word_as(this), crate::word_as(value))
    );
    e.with_stack(FRAME_BYTES, |e, string| {
        let string = string.addr();
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0051_10e0,
            crate::forms::lifecycle::query_string_copy(
                e,
                crate::word_as(Ptr::<()>::new(other)),
                crate::word_as(Ptr::<()>::new(string))
            )
        );
        let first = e.mem.u32(string);
        let second = e.mem.u32(string + FIELD_4);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0051_0ea0,
            crate::forms::file_records::xato_update_frame_bytes(
                e,
                crate::word_as(this),
                crate::word_as(first),
                crate::word_as(second)
            )
        );
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(source))
    );
}

// Typed from 00511370
pub fn invoke_set_form_flags(e: &mut Engine, this: Ptr, set: u8) {
    const MASK: u32 = 0x4000_0000;
    const MASK_2: u32 = 0xbfff_ffff;
    let mut flags = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this)
    );
    if set != 0 {
        flags |= MASK;
    } else {
        flags &= MASK_2;
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_3550,
        crate::cell_refs::extra_list::set_next(e, crate::word_as(this), crate::word_as(flags))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4b60,
        crate::forms::tesform::add_change(e, crate::word_as(this), 1u32)
    );
}

// Typed from 00511860
pub fn invoke_buffer(e: &mut Engine, this: Ptr, buffer: u32) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 4;
    const FIELD_30: u32 = 0x30;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d60,
        crate::forms::tesform::write_flags(e, crate::word_as(this), crate::word_as(buffer))
    );
    e.with_stack(FRAME_BYTES, |e, word| {
        let checker = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(word)
            )
        );
        if engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(
                e,
                crate::word_as(checker),
                crate::word_as(ARGUMENT)
            )
        ) {
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(
                    e,
                    crate::word_as(this.addr() + FIELD_30)
                )
            );
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_5e70,
                crate::save::savegame_buffer::save_string(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(name),
                    0u32
                )
            );
        }
    });
}

// Typed from 005118c0
pub fn bgs_load_game_buffer_invoke_buffer(e: &mut Engine, this: Ptr, buffer: u32) {
    const FRAME_BYTES: u32 = 0x110;
    const ARGUMENT: u32 = 4;
    const FIELD_4: u32 = 4;
    const FIELD_30: u32 = 0x30;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4da0,
        crate::forms::tesform::read_flags(e, crate::word_as(this), crate::word_as(buffer))
    );
    e.with_stack(FRAME_BYTES, |e, block| {
        let block = block.addr();
        let checker = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(block)
            )
        );
        if engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(
                e,
                crate::word_as(checker),
                crate::word_as(ARGUMENT)
            )
        ) {
            let name = block + FIELD_4;
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_49a0,
                crate::save::load_game_buffer::bgs_load_game_buffer_load_string(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(name)
                )
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_9100,
                crate::forms::lifecycle::tessoundfile_set_sound_file(
                    e,
                    crate::word_as(this.addr() + FIELD_30),
                    crate::word_as(name)
                )
            );
        }
    });
}

// Typed from 00511a90
pub fn tes_object_anio_init_item(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const FIELD_38: u32 = 0x38;
    const FRAME_BYTES: u32 = 4;
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_6a18;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_aa80,
        crate::forms::texture_swaps::resolve(
            e,
            crate::word_as(base + FIELD_18),
            crate::word_as(this)
        )
    );
    let loaded = e.mem.u32(base + FIELD_38);
    if loaded != 0 {
        let id = e.with_stack(FRAME_BYTES, |e, slot| {
            e.mem.set_u32(slot.addr(), loaded);
            let file = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(u32::MAX))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(
                    e,
                    crate::word_as(slot),
                    crate::word_as(file)
                )
            );
            e.mem.u32(slot.addr())
        });
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        let idle = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(RECORD),
                crate::word_as(RECORD_2),
                0u32
            )
        );
        e.mem.set_u32(base + FIELD_38, idle);
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 00514410
pub fn query_in_order(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD_70: u32 = 0x70;
    const VALUE: u8 = 2;
    let component = this.addr() + FIELD_70;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004c_0bd0,
        crate::forms::fields::inventorychanges_test_bit_7_at_8(e, crate::word_as(component))
    ) {
        1
    } else {
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0051_4450,
            crate::forms::fields::test_bit_3_at_8(e, crate::word_as(Ptr::<()>::new(component)))
        ) {
            VALUE
        } else {
            0
        }
    }
}

// Typed from 00515340
pub fn invoke_buffer_2(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_84: u32 = 0x84;
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x20;
    const FIELD_C1: u32 = 0xc1;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d60,
        crate::forms::tesform::write_flags(e, crate::word_as(this), crate::word_as(buffer))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ea40,
        crate::forms::component_parts::weight_form_save_game(
            e,
            crate::word_as(this.addr() + FIELD_84),
            crate::word_as(buffer)
        )
    );
    e.with_stack(FRAME_BYTES, |e, word| {
        let checker = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(word)
            )
        );
        if engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(
                e,
                crate::word_as(checker),
                crate::word_as(ARGUMENT)
            )
        ) {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(this.addr() + FIELD_C1),
                    1u32,
                    0u32
                )
            );
        }
    });
}

// Typed from 005153a0
pub fn invoke_buffer_3(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_84: u32 = 0x84;
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x20;
    const FIELD_C1: u32 = 0xc1;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4da0,
        crate::forms::tesform::read_flags(e, crate::word_as(this), crate::word_as(buffer))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ea80,
        crate::forms::component_parts::weight_form_load_game(
            e,
            crate::word_as(this.addr() + FIELD_84),
            crate::word_as(buffer)
        )
    );
    e.with_stack(FRAME_BYTES, |e, word| {
        let checker = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(word)
            )
        );
        if engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(
                e,
                crate::word_as(checker),
                crate::word_as(ARGUMENT)
            )
        ) {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(this.addr() + FIELD_C1),
                    1u32
                )
            );
        }
    });
}

// Typed from 00518cf0
pub fn tesobjectdoor_invoke_audio(e: &mut Engine, reference: Ptr) {
    const PLAYER_REFERENCE: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x1d0;
    const FRAME_BYTES: u32 = 0xc;
    const ARGUMENT: u32 = 0x121;
    const RECORD: u32 = 0x011d_8980;
    const GLOBAL: u32 = 0x011d_e134;
    if !reference.is_null() {
        engine_core::typed_call!(crate::forms::FAMILY,0x0051_9290,crate::forms::door_travel::update_door_followers(e); inline);
        let player = e.mem.u32(PLAYER_REFERENCE);
        if engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        ) != 0
        {
            let player = e.mem.u32(PLAYER_REFERENCE);
            let object = engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
            );
            if engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0042_5fd0,
                crate::game_update::frame::cell_is_interior(e, crate::word_as(object))
            ) {
                let player = e.mem.u32(PLAYER_REFERENCE);
                let object = engine_core::typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
                );
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_af80,
                    crate::cell_refs::components::tesobjectcell_invoke_cell_reference_list_2(
                        e,
                        crate::word_as(object)
                    )
                );
            }
        }
        let door = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, reference)
        );
        if engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_7840,
            crate::magic::effect_setting::enchant_effect(e, crate::word_as(door))
        ) != 0
        {
            let data = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8e50,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                    e,
                    crate::word_as(reference)
                )
            );
            if (engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, data)
            )) != 0
            {
                let data = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_8e50,
                    crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                        e,
                        crate::word_as(reference)
                    )
                );
                let linked = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0055_9450,
                    engine_core::typed::leaf::word_at_0(e, data)
                );
                if e.vcall(linked, SLOT, &args![]).u32() != 0 {
                    let sound = engine_core::typed_call!(
                        crate::magic::FAMILY,
                        0x0040_7840,
                        crate::magic::effect_setting::enchant_effect(e, crate::word_as(door))
                    );
                    let sound_id = engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x0084_e3a0,
                        engine_core::typed::leaf::word_at_c(e, sound)
                    );
                    e.with_stack(FRAME_BYTES, |e, handle| {
                        let audio = engine_core::typed_call!(
                            crate::game_update::FAMILY,
                            0x0045_3a70,
                            crate::game_update::readers::audio(e)
                        );
                        engine_core::typed_call!(
                            crate::audio::FAMILY,
                            0x00ad_73b0,
                            crate::audio::bsaudio::bs_audio_get_sound_handle_by_numeric_id(
                                e,
                                crate::word_as(audio),
                                crate::word_as(handle),
                                crate::word_as(sound_id),
                                crate::word_as(ARGUMENT)
                            )
                        );
                        engine_core::typed_call!(
                            crate::bs_audio::FAMILY,
                            0x00ad_8830,
                            crate::bs_audio::handle::play(
                                e,
                                crate::word_as(handle),
                                crate::word_as(0u32)
                            )
                        );
                        engine_core::typed_call!(
                            crate::dispatch::FAMILY,
                            0x0048_3710,
                            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
                        );
                    });
                }
            }
        }
    }
    let player = e.mem.u32(PLAYER_REFERENCE);
    let object = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
    );
    if (object != 0)
        && (!engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(object))
        ))
    {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_7be0,
            crate::cell_refs::reference_lifecycle::tesobjectcell_invoke_scene_cell_count(
                e,
                crate::word_as(object)
            )
        );
    }
    let flag = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(RECORD))
    );
    if (e.mem.u8(flag) != 0) && (object != 0) {
        let target = e.mem.u32(GLOBAL);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0085_1d30,
            crate::save::manager::fn_00851d30(e, crate::word_as(target))
        );
    }
}

// Typed from 00519500
pub fn test_member(e: &mut Engine, this: Ptr, form: u32) -> bool {
    const FRAME_BYTES: u32 = 4;
    const FIELD_88: u32 = 0x88;
    if form == 0 {
        return false;
    }
    if !e
        .inline_helper()
        .call(0x0051_9570, &engine_core::args![form])
        .bool()
    {
        return false;
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), form);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_65d0,
            crate::forms::record_values::get_offset(
                e,
                crate::word_as(this.byte_add(FIELD_88)),
                crate::word_as(slot)
            )
        )
    })
}

// Typed from 0051a9a0
pub fn tes_object_misc_init_item(e: &mut Engine, this: Ptr) {
    const FIELD_68: u32 = 0x68;
    const FIELD_84: u32 = 0x84;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_A8: u32 = 0xa8;
    const FRAME_BYTES: u32 = 4;
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_32fc;
    const SLOT: u32 = 0x130;
    const RECORD_3: u32 = 0x0102_b038;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cd90,
        crate::forms::inventory_updates::tes_scriptable_form_init_item(
            e,
            crate::word_as(base + FIELD_68),
            crate::word_as(this)
        )
    );
    {
        let arg0 = base + FIELD_84;
        let arg1 = this;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_8be0, crate::forms::impact_records::bgs_destructible_object_form_init_item(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_aa80,
        crate::forms::texture_swaps::resolve(
            e,
            crate::word_as(base + FIELD_3C),
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b6a0,
        crate::forms::bgspickupputdownsounds::bgs_pickup_putdown_sounds_init_item(
            e,
            crate::word_as(base + FIELD_9C),
            crate::word_as(this)
        )
    );
    let loaded = e.mem.u32(base + FIELD_A8);
    if loaded != 0 {
        let id = e.with_stack(FRAME_BYTES, |e, slot| {
            e.mem.set_u32(slot.addr(), loaded);
            let file = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(u32::MAX))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(
                    e,
                    crate::word_as(slot),
                    crate::word_as(file)
                )
            );
            e.mem.u32(slot.addr())
        });
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        let sound = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(RECORD),
                crate::word_as(RECORD_2),
                0u32
            )
        );
        e.mem.set_u32(base + FIELD_A8, sound);
        if e.mem.u32(base + FIELD_A8) == 0 {
            let form_id = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, this)
            );
            let name = e.vcall(base, SLOT, &args![]).u32();
            e.call(0x005b_5e40, &args![RECORD_3, id, name, form_id]);
        }
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 0051b530
pub fn tes_object_stat_init_item(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    const FIELD_54: u32 = 0x54;
    const FRAME_BYTES: u32 = 4;
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_32fc;
    const SLOT: u32 = 0x130;
    const RECORD_3: u32 = 0x0102_bbb0;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_aa80,
        crate::forms::texture_swaps::resolve(
            e,
            crate::word_as(base + FIELD_30),
            crate::word_as(this)
        )
    );
    let loaded = e.mem.u32(base + FIELD_54);
    if loaded != 0 {
        let id = e.with_stack(FRAME_BYTES, |e, slot| {
            e.mem.set_u32(slot.addr(), loaded);
            let file = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(u32::MAX))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(
                    e,
                    crate::word_as(slot),
                    crate::word_as(file)
                )
            );
            e.mem.u32(slot.addr())
        });
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        let sound = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(RECORD),
                crate::word_as(RECORD_2),
                0u32
            )
        );
        e.mem.set_u32(base + FIELD_54, sound);
        if e.mem.u32(base + FIELD_54) == 0 {
            let form_id = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, this)
            );
            let name = e.vcall(base, SLOT, &args![]).u32();
            e.call(0x005b_5e40, &args![RECORD_3, id, name, form_id]);
        }
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 00524c40
pub fn tesobjectweap_query_matrix_multiply_vector(
    e: &mut Engine,
    transform: Ptr,
    result: Ptr,
    point: u32,
) -> Ptr {
    const FIELD_30: u32 = 0x30;
    const FRAME_BYTES: u32 = 0x18;
    const FIELD_C: u32 = 0xc;
    const FIELD_24: u32 = 0x24;
    let scale = e.mem.f32(transform.addr() + FIELD_30);
    e.with_stack(FRAME_BYTES, |e, temps| {
        let rotated = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(e, transform.cast(), temps.cast(), Ptr::new(point))
        );
        let scaled = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(e, rotated, temps.byte_add(FIELD_C).cast(), scale)
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(scaled),
                crate::word_as(result),
                crate::word_as(transform.addr() + FIELD_24)
            )
        );
    });
    result
}

// Typed from 00524d70
pub fn tesobjectweap_clear_offset(e: &mut Engine, this: Ptr) {
    const FIELD_D2C: u32 = 0xd2c;
    const COUNT: u32 = 3;
    const WORDS: u32 = 0x011f_426c;
    const VALUE: u32 = 4;
    const FIELD_D30: u32 = 0xd30;
    e.mem.set_u32(this.addr() + FIELD_D2C, 0);
    for index in 0..COUNT {
        let word = e.mem.u32(WORDS + VALUE * index);
        e.mem
            .set_u32((this.addr() + FIELD_D30) + VALUE * index, word);
    }
}

// Typed from 0052ae80
pub fn tes_climate_save(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    const CHUNK_WLST: u32 = 0x5453_4c57;
    const COUNT: u32 = 2;
    const FIELD_38: u32 = 0x38;
    const STRIDE: u32 = 0xc;
    const CHUNK_FNAM: u32 = 0x4d41_4e46;
    const FIELD_18: u32 = 0x18;
    const CHUNK_MODL: u32 = 0x4c44_4f4d;
    const RECORD: u32 = 0x5444_4f4d;
    const CHUNK_TNAM: u32 = 0x4d41_4e54;
    const FIELD_50: u32 = 0x50;
    const ARGUMENT: u32 = 6;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_2380,
        crate::forms::weather_lists::save_list(e, crate::word_as(base + FIELD_30), CHUNK_WLST)
    );
    for index in 0..COUNT {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_e370,
            crate::forms::methods::tes_texture_save(
                e,
                crate::word_as((base + FIELD_38) + index * STRIDE),
                crate::word_as((CHUNK_FNAM) + index)
            )
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_91d0,
        crate::forms::components::tes_model_save(
            e,
            crate::word_as(base + FIELD_18),
            crate::word_as(CHUNK_MODL),
            crate::word_as(RECORD)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_56f0,
        crate::forms::tesform::add_chunk_array(
            e,
            crate::word_as(CHUNK_TNAM),
            crate::word_as(base + FIELD_50),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 0052ce40
pub fn ni_float_interpolator_replace_keys(
    e: &mut Engine,
    this: Ptr,
    keys: u32,
    count: u32,
    kind: u32,
) {
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 0x18;
    const FIELD_14: u32 = 0x14;
    let holder = this.addr() + FIELD_10;
    if count > 0 {
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, holder)
        )) == 0
        {
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
            );
            let data = if block == 0 {
                0u32
            } else {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0052_cf30,
                    crate::forms::lifecycle::tesimagespacemodifier_construct(
                        e,
                        crate::word_as(Ptr::<()>::new(block))
                    )
                )
                .addr()
            };
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(holder),
                    crate::word_as(data)
                )
            );
        }
        let data = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, holder)
        );
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a3_cdc0,
            crate::animation::float_data::ni_float_data_replace_anim(
                e,
                crate::word_as(data),
                crate::word_as(keys),
                crate::word_as(count),
                crate::word_as(kind)
            )
        );
        e.mem.set_u32(this.addr() + FIELD_14, 0);
    } else {
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, holder)
        )) != 0
        {
            let data = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, holder)
            );
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x00a3_cdc0,
                crate::animation::float_data::ni_float_data_replace_anim(
                    e,
                    crate::word_as(data),
                    0u32,
                    0u32,
                    0u32
                )
            );
        }
    }
}

// Typed from 0052cfc0
pub fn tesimagespacemodifier_initialize_count(e: &mut Engine, this: Ptr, color: Ptr) {
    const COUNT: u32 = 4;
    const STRIDE: u32 = 4;
    const FIELD_4: u32 = 4;
    for word in 0..COUNT {
        let value = e.mem.u32(color.addr() + word * STRIDE);
        e.mem
            .set_u32((this.addr() + FIELD_4) + word * STRIDE, value);
    }
}

// Typed from 0052cff0
pub fn ni_color_interpolator_replace_keys(
    e: &mut Engine,
    this: Ptr,
    keys: u32,
    count: u32,
    kind: u32,
) {
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT: u32 = 0x18;
    const FIELD_20: u32 = 0x20;
    let holder = this.addr() + FIELD_1C;
    if count > 0 {
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, holder)
        )) == 0
        {
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
            );
            let data = if block == 0 {
                0u32
            } else {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0052_d0e0,
                    crate::forms::lifecycle::tesimagespacemodifier_construct_2(
                        e,
                        crate::word_as(Ptr::<()>::new(block))
                    )
                )
                .addr()
            };
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(holder),
                    crate::word_as(data)
                )
            );
        }
        let data = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, holder)
        );
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a3_d210,
            crate::animation::color_data::replace_anim(
                e,
                crate::word_as(data),
                crate::word_as(keys),
                crate::word_as(count),
                crate::word_as(kind)
            )
        );
        e.mem.set_u32(this.addr() + FIELD_20, 0);
    } else {
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, holder)
        )) != 0
        {
            let data = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, holder)
            );
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x00a3_d210,
                crate::animation::color_data::replace_anim(
                    e,
                    crate::word_as(data),
                    0u32,
                    0u32,
                    0u32
                )
            );
        }
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_1350, init_item_update_frame_bytes(Ptr)),
        entry!(0x0043_0000, invoke_placement_new(Ptr, u32, u32)),
        entry!(0x0044_9dc0, query_guard_begin(Ptr, u32) -> u32),
        entry!(0x0046_1820, tes_data_handler_add_addon_node(Ptr, Ptr)),
        entry!(0x0046_2d80, tesdatahandler_update_frame_bytes(Ptr, Ptr, u32) -> u32),
        entry!(0x0046_9500, tesdatahandler_destruct(Ptr, u32) -> u32),
        entry!(
            0x0046_96f0,
            tes_data_handler_remove_id_from_data_handler(Ptr, u32)
        ),
        entry!(0x0046_9800, tes_data_handler_get_next_id(Ptr) -> u32),
        entry!(0x0047_0650, form_endian(Ptr)),
        entry!(0x0047_3180, bs_file_update_bsfile_write(Ptr, u32, u32) -> u32),
        entry!(0x0047_3440, tesfile_update_operator_new(Ptr, Ptr)),
        entry!(0x0047_3830, tes_file_close_all_open_groups(Ptr)),
        entry!(0x0047_39b0, tes_file_get_thread_safe_file(Ptr) -> Ptr),
        entry!(0x0047_8130, bgsdestructibleobjectform_invoke_offset(Ptr)),
        entry!(0x0047_b250, bgs_open_close_form_get_open_state(u32) -> u32),
        entry!(0x0047_b8e0, bgs_repair_item_list_init_item(Ptr, Ptr)),
        entry!(0x0047_ba80, test_form_list(Ptr, u32) -> bool),
        entry!(0x0048_0750, tes_biped_model_form_init_item(Ptr, u32)),
        entry!(0x0048_1390, container_object_init_item(Ptr, Ptr)),
        entry!(0x0048_2cd0, tes_description_save_description_data(Ptr, u32)),
        entry!(
            0x0048_7490,
            tes_image_space_modifiable_form_init_item(Ptr, Ptr)
        ),
        entry!(0x0048_9fa0, tes_model_list_add_nif_file(Ptr, u32)),
        entry!(0x0048_a520, tes_model_texture_swap_save(Ptr, u32, u32, u32)),
        entry!(0x0048_b920, tes_race_form_init_item(Ptr, Ptr)),
        entry!(0x0048_ca90, tes_reaction_form_load_game_ov2(Ptr, Ptr)),
        entry!(0x0048_d290, tes_spell_list_add_spell_ov3(Ptr, u32) -> bool),
        entry!(0x0048_d8d0, tesspelllist_update_spell_list(Ptr, u32)),
        entry!(0x0049_f8b0, initialize_offset(Ptr, u32) -> Ptr),
        entry!(0x0049_f8f0, construct(Ptr, u32, u32)),
        entry!(0x0049_fb50, invoke_placement_new_2(Ptr, u32, u32)),
        entry!(0x004a_4500, initialize(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x004a_4810, destruct(Ptr)),
        entry!(0x004a_4860, ni_pointer_initialize(Ptr, Ptr) -> Ptr),
        entry!(0x004a_4c50, ni_pointer_invoke_ni_pointer_assign(Ptr)),
        entry!(0x004a_9ab0, bgssceneinfo_construct(Ptr, u32, u32)),
        entry!(0x004b_07e0, ni_t_array_get_m_us_size(Ptr) -> u32),
        entry!(0x004b_0cf0, destruct_2(Ptr)),
        entry!(0x004b_4910, globalfunc_query_point_count(Ptr) -> u32),
        entry!(0x004b_5820, get_av_object_for_collidable(Ptr) -> u32),
        entry!(0x004b_5a50, globalfunc_query_world_object_get_property(Ptr) -> u32),
        entry!(0x004b_66d0, get_collision_object_count_in_scene_graph(Ptr, bool, bool, bool) -> u32),
        entry!(0x004b_6810, globalfunc_update_walk_scene_graph(Ptr, u32, bool, bool, bool) -> i32),
        entry!(0x004b_6980, globalfunc_update_walk_scene_graph_2(Ptr, u32, bool, bool, bool) -> u32),
        entry!(0x004b_6ae0, get_havok_world_object_count_in_scene_graph(Ptr) -> u32),
        entry!(0x004b_6b60, globalfunc_update_walk_scene_graph_3(Ptr, u32) -> i32),
        entry!(0x004b_6c20, globalfunc_update_walk_scene_graph_4(Ptr, u32) -> u32),
        entry!(
            0x004b_fb70,
            inventorychanges_update_hot_key_table_set(u32, i32, u32)
        ),
        entry!(
            0x004d_6340,
            init_common_controls_ex_update_init_common_controls_ex(Ptr, u32, u32, u32, u32)
        ),
        entry!(
            0x004d_64c0,
            tvm_setimagelist_update_item_text(Ptr, u32, u32)
        ),
        entry!(0x004d_8a20, get_offset(Ptr, u16) -> u32),
        entry!(0x004d_ea80, bs_custom_splatter_extra_data_construct(Ptr, Ptr) -> Ptr),
        entry!(0x004e_0800, initialize_globals()),
        entry!(0x004e_e9f0, construct_2(Ptr, u32, u32) -> Ptr),
        entry!(0x004f_a4b0, query_string_compare(Ptr, Ptr) -> i32),
        entry!(0x004f_aaa0, casino_data_endian(Ptr)),
        entry!(0x004f_c4b0, bgsplaceablewater_update_form_flag_8(Ptr)),
        entry!(0x004f_c7b0, bgs_placeable_water_save(Ptr)),
        entry!(0x004f_ccf0, bgs_projectile_data_endian(Ptr)),
        entry!(0x004f_e7c0, bgs_talking_activator_init_item(Ptr)),
        entry!(0x004f_f150, bgstalkingactivator_update_list_add(Ptr)),
        entry!(
            0x004f_f800,
            bgs_save_game_buffer_invoke_change_flags(Ptr, u32)
        ),
        entry!(
            0x004f_f850,
            bgs_load_game_buffer_invoke_change_flags(Ptr, u32)
        ),
        entry!(0x004f_f8a0, update_change_flags(Ptr, u32)),
        entry!(0x004f_f930, update_has_flags(Ptr, u32)),
        entry!(0x0050_a120, invoke_offset(Ptr)),
        entry!(0x0050_ca00, tes_object_ligh_init_item(Ptr)),
        entry!(0x0050_dd50, update_after_change(Ptr, Ptr)),
        entry!(0x0051_0080, ni_av_object_test_slot(Ptr) -> bool),
        entry!(0x0051_00d0, clear_offset(Ptr, u32) -> Ptr),
        entry!(0x0051_03d0, query_string_data(Ptr, u32, u32, u32) -> u32),
        entry!(0x0051_0ea0, xato_update_frame_bytes(Ptr, u32, u32)),
        entry!(0x0051_1120, tes_object_acti_invoke_form(Ptr, u32)),
        entry!(0x0051_1370, invoke_set_form_flags(Ptr, u8)),
        entry!(0x0051_1860, invoke_buffer(Ptr, u32)),
        entry!(0x0051_18c0, bgs_load_game_buffer_invoke_buffer(Ptr, u32)),
        entry!(0x0051_1a90, tes_object_anio_init_item(Ptr)),
        entry!(0x0051_4410, query_in_order(Ptr) -> u8),
        entry!(0x0051_5340, invoke_buffer_2(Ptr, u32)),
        entry!(0x0051_53a0, invoke_buffer_3(Ptr, u32)),
        entry!(0x0051_8cf0, tesobjectdoor_invoke_audio(Ptr)),
        entry!(0x0051_9500, test_member(Ptr, u32) -> bool),
        entry!(0x0051_a9a0, tes_object_misc_init_item(Ptr)),
        entry!(0x0051_b530, tes_object_stat_init_item(Ptr)),
        entry!(0x0052_4c40, tesobjectweap_query_matrix_multiply_vector(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0052_4d70, tesobjectweap_clear_offset(Ptr)),
        entry!(0x0052_ae80, tes_climate_save(Ptr)),
        entry!(
            0x0052_ce40,
            ni_float_interpolator_replace_keys(Ptr, u32, u32, u32)
        ),
        entry!(
            0x0052_cfc0,
            tesimagespacemodifier_initialize_count(Ptr, Ptr)
        ),
        entry!(
            0x0052_cff0,
            ni_color_interpolator_replace_keys(Ptr, u32, u32, u32)
        ),
    ]
}
