use super::components::{
    component_list_item, component_list_of_forms, component_setting_pointer,
    component_setting_value, component_talking_actor_extra,
};
use super::file_records::component_reference_3d;
use crate::crt::low_half;
use crate::forms::actor_inventory::container_list_head as component_list_head;
use crate::native::{float_precision, Main24, Real};
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

pub(super) fn component_save_swapped_block(e: &mut Engine, signature: u32, data: u32, size: u32) {
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(data))
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5990,
        crate::forms::tesform::add_chunk_data(
            e,
            crate::word_as(signature),
            crate::word_as(data),
            crate::word_as(size)
        )
    );
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(data))
        );
    }
}

fn component_sequence_named(e: &mut Engine, sequence: u32, text: u32) -> bool {
    let holder = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, crate::word_as(sequence))
    );
    let name = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b1b0,
        crate::dispatch::forward::modelloader_forward(e, crate::word_as(holder))
    );
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6da0,
        crate::crt::string::strcmp(e, crate::word_as(name), crate::word_as(text))
    ))
    .u32()
        == 0
}

fn component_setting_on(e: &mut Engine, setting: u32) -> bool {
    let byte = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(setting))
    );
    e.mem.u8(byte) != 0
}

fn component_node_is_empty(e: &mut Engine, node: u32) -> bool {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0082_56d0,
        engine_core::typed::leaf::both_words_zero(e, node)
    )
}

fn component_as_texture_swap(e: &mut Engine, other: u32) -> u32 {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_TES_MODEL_TEXTURE_SWAP: u32 = 0x0118_31c4;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_BASE_FORM_COMPONENT),
            crate::word_as(TYPE_TES_MODEL_TEXTURE_SWAP),
            0u32
        )
    )
}

fn component_as_reaction_form(e: &mut Engine, other: u32) -> u32 {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_TES_REACTION_FORM: u32 = 0x0118_6b30;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_BASE_FORM_COMPONENT),
            crate::word_as(TYPE_TES_REACTION_FORM),
            0u32
        )
    )
}

fn component_save_entry(e: &mut Engine, entry: u32) {
    const FIELD_4: u32 = 4;
    const STEP: u32 = 3;
    const FIELD_1: u32 = 1;
    const RECORD: u32 = 0x4154_4144;
    const FIELD_8: u32 = 8;
    const RECORD_2: u32 = 0x5444_4f4d;
    let name = e.mem.u32(entry + FIELD_4);
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(name))
    ) != 0
    {
        let name = e.mem.u32(entry + FIELD_4);
        let size = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(name))
        )
        .wrapping_add(STEP);
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(size))
        )
        .addr();
        let priority = e.mem.u8(entry);
        e.mem.set_u8(block, priority);
        let name = e.mem.u32(entry + FIELD_4);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(block.wrapping_add(1)),
                crate::word_as(size),
                crate::word_as(name)
            )
        );
        let name = e.mem.u32(entry + FIELD_4);
        let length = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(name))
        );
        let flag = e.mem.u8(entry + FIELD_1);
        e.mem.set_u8(
            block.wrapping_add(1).wrapping_add(length).wrapping_add(1),
            flag,
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_56f0,
            crate::forms::tesform::add_chunk_array(
                e,
                crate::word_as(RECORD),
                crate::word_as(block),
                crate::word_as(size)
            )
        );
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(block))
        );
        let name = e.mem.u32(entry + FIELD_4);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_0600,
            crate::ai::process_lists::print_lists(
                e,
                crate::word_as(entry + FIELD_8),
                crate::word_as(RECORD_2),
                crate::word_as(name)
            )
        );
    }
}

pub(super) fn component_cast_land_texture(e: &mut Engine, other: Ptr) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_LAND_TEXTURE: u32 = 0x0118_6350;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_LAND_TEXTURE),
            0u32
        )
    )
}

fn component_cast_to_list_form(e: &mut Engine, form: Ptr) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_BGS_LIST_FORM: u32 = 0x0118_63d4;
    engine_core::typed_call!(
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
    )
}

fn component_as_load_screen(e: &mut Engine, other: u32) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_LOAD_SCREEN: u32 = 0x0118_6260;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_LOAD_SCREEN),
            0u32
        )
    )
}

fn component_remove_at(e: &mut Engine, array: u32, index: u32) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0048_6b80,
        crate::scene::containers::words_remove_at(e, crate::word_as(array), crate::word_as(index))
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0061_bdc0, crate::forms::unplaced_a_006::large_array_compact(e, crate::word_as(array)); registers array);
}

fn with_setting_context<R>(e: &mut Engine, line: u32, work: impl FnOnce(&mut Engine) -> R) -> R {
    e.with_stack(4,|e,guard|{
        engine_core::typed_call!(crate::scene::FAMILY,0x0040_4eb0,crate::scene::helpers::scope_enter(e,guard,9,1,0x0101_608c,line); words guard,9u32,1u32,0x0101_608cu32,line);
        let result=work(e);
        engine_core::typed_call!(crate::scene::FAMILY,0x0040_4ee0,crate::scene::helpers::scope_leave(e,guard));
        result
    })
}

// Typed from 0044f770
/// Reject a duplicate key before inserting the pointer at the head of the collection.
pub fn add_setting(e: &mut Engine, this: Ptr, setting: u32) {
    use engine_core::{typed::leaf, typed_call};
    with_setting_context(e, 0x2fd, |e| {
        let head = this.addr().wrapping_add(0x10c);
        if !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, head)) {
            let mut cursor = head;
            while cursor != 0 {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, cursor));
                let item = e.mem.u32(slot);
                let key = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, setting));
                let prior = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                if e.call(0x0040_4dc0, &args![prior, key]).i32() == 0 {
                    let duplicate =
                        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, setting));
                    e.call(0x00c3_35a0, &args![0x0101_7780u32, duplicate]);
                    return;
                }
                cursor = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cursor));
            }
        }
        e.with_stack(4, |e, value| {
            e.mem.set_u32(value.addr(), setting);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(head),
                    crate::word_as(value)
                )
            );
        });
    });
}

// Typed from 0044f890
/// Send the viewer argument to each setting, counting the visited nodes.
pub fn setting_viewer_strings(e: &mut Engine, this: Ptr, argument: u32) -> i32 {
    use engine_core::{typed::leaf, typed_call};
    with_setting_context(e, 0x326, |e| {
        let mut cursor = typed_call!(
            crate::forms::FAMILY,
            0x0044_faa0,
            super::fields::member_address_at_10c(e, this)
        );
        let mut visited = 0;
        while cursor != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, cursor));
            let item = e.mem.u32(slot);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00c3_3280, crate::dispatch::settings::setting_strings(e, crate::word_as(item), crate::word_as(argument)); words item, argument);
            visited += 1;
            cursor = typed_call!(
                crate::forms::FAMILY,
                0x0044_fac0,
                super::methods::object_get(e, this, cursor)
            );
        }
        visited
    })
}

// Typed from 0044f950
pub fn query_object_check(e: &mut Engine, this: Ptr) -> u8 {
    const SLOT: u32 = 0x10;
    let mut result = engine_core::typed_call!(crate::magic::FAMILY, 0x0040_4d30, crate::magic::records::get_setting_collection_map_p_handle(e, crate::word_as(this)); registers this).u8();
    if result != 0 {
        let mut node = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_faa0,
            crate::forms::fields::member_address_at_10c(e, crate::word_as(this))
        );
        while node != 0 {
            let slot = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, node)
            );
            let element = e.mem.u32(slot);
            result &= e.vcall(this.addr(), SLOT, &args![element]).u8();
            node = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0044_fac0,
                crate::forms::methods::object_get(e, crate::word_as(this), crate::word_as(node))
            );
        }
    }
    result
}

// Typed from 0044f9c0
pub fn query_context_guard_enter(e: &mut Engine, this: Ptr) -> u8 {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 9;
    const SOURCE_FILE: u32 = 0x0101_608c;
    const ARGUMENT_2: u32 = 0x357;
    const SLOT: u32 = 0x14;
    e.with_stack(FRAME_BYTES, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(ARGUMENT), 1u8, crate::word_as(SOURCE_FILE), crate::word_as(ARGUMENT_2)); words guard, ARGUMENT, 1u32, SOURCE_FILE, ARGUMENT_2);
        let mut result = engine_core::typed_call!(crate::magic::FAMILY, 0x0040_4d30, crate::magic::records::get_setting_collection_map_p_handle(e, crate::word_as(this)); registers this).u8();
        if result != 0 {
            let mut node = engine_core::typed_call!(crate::forms::FAMILY, 0x0044_faa0, crate::forms::fields::member_address_at_10c(e, crate::word_as(this)));
            while node != 0 {
                let slot = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0068_15c0,
                    engine_core::typed::leaf::same_word(e, node)
                );
                if e.mem.u32(slot) != 0 {
                    let slot = engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x0068_15c0,
                        engine_core::typed::leaf::same_word(e, node)
                    );
                    let element = e.mem.u32(slot);
                    result &= e.vcall(this.addr(), SLOT, &args![element]).u8();
                }
                node = engine_core::typed_call!(crate::forms::FAMILY, 0x0044_fac0, crate::forms::methods::object_get(e, crate::word_as(this), crate::word_as(node)));
            }
        }
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
        result
    })
}

// Typed from 00460360
pub fn tesdatahandler_close_tes(e: &mut Engine, this: Ptr) {
    let mut node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0045_dfc0,
        crate::forms::lifecycle::tesdatahandler_address_of_list_files(e, crate::word_as(this))
    )
    .addr();
    while node != 0 {
        let head_item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if e.mem.u32(head_item) == 0 {
            break;
        }
        let head_item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let file = e.mem.u32(head_item);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_1130, crate::forms::plugin_loading::close_tes(e, crate::word_as(file)); registers file);
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 004614e0
pub fn initialize_npc_values(e: &mut Engine, this: Ptr) {
    const OBJECT_TYPE_DESCRIPTOR: u32 = 0x0118_3128;
    const NPC_TYPE_DESCRIPTOR: u32 = 0x0118_3a1c;
    const FIELD_30: u32 = 0x30;
    let object_list = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this)
    );
    let mut object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, object_list)
    );
    while object != 0 {
        let npc = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(object),
                0u32,
                crate::word_as(OBJECT_TYPE_DESCRIPTOR),
                crate::word_as(NPC_TYPE_DESCRIPTOR),
                0u32
            )
        );
        if (npc != 0)
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_1560,
                crate::forms::operations::tesdatahandler_test_argument(
                    e,
                    crate::word_as(Ptr::<()>::new(npc + FIELD_30))
                )
            )
        {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0060_3be0, crate::forms::actor_inventory::tesnpc_init_values(e, crate::word_as(npc), crate::word_as(0u32)); registers npc, 0u32);
        }
        object = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, object)
        );
    }
}

// Typed from 00461ae0
pub fn tes_data_handler_get_cell_by_editor_id(e: &mut Engine, this: Ptr, name: Ptr) -> Ptr {
    const ARRAY_INTERIOR_CELLS: u32 = 0x1dc;
    const SLOT: u32 = 0x130;
    const LIST_WORLD_SPACES: u32 = 0x10;
    if name.is_null() {
        return Ptr::<()>::NULL;
    }
    let cells = this.byte_add(ARRAY_INTERIOR_CELLS);
    let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(cells)); registers cells).i32();
    for index in 0..count {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0087_7a30,
            engine_core::typed::leaf::array_element(e, cells, index)
        );
        let cell = e.mem.u32(slot);
        let editor_id = e.vcall(cell, SLOT, &args![]).u32();
        if e.call(0x0040_4dc0, &args![editor_id, name]).i32() == 0 {
            return Ptr::<()>::new(cell);
        }
    }
    let mut node = this.byte_add(LIST_WORLD_SPACES).addr();
    while node != 0 {
        let world = component_list_item(e, node);
        if world != 0 {
            let cell = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_8560,
                crate::cell_refs::world_terrain::cell_by_editor_id(
                    e,
                    crate::word_as(world),
                    crate::word_as(name)
                )
            ))
            .u32();
            if cell != 0 {
                return Ptr::<()>::new(cell);
            }
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    Ptr::<()>::NULL
}

// Typed from 00462ee0
pub fn tes_data_handler_create_thread_safe_files(e: &mut Engine, this: Ptr) {
    let mut node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0045_dfc0,
        crate::forms::lifecycle::tesdatahandler_address_of_list_files(e, crate::word_as(this))
    )
    .addr();
    while node != 0 {
        if engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        ) {
            break;
        }
        let file = component_list_item(e, node);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_1cd0,
            crate::forms::operations::tesfile_address_of_flag_bit_4(e, crate::word_as(file))
        ) {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_39b0,
                crate::forms::file_records::tes_file_get_thread_safe_file(e, crate::word_as(file))
            );
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 00462f40
pub fn tes_data_handler_get_list_file(e: &mut Engine, this: Ptr, name: Ptr) -> Ptr {
    let mut node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0045_dfc0,
        crate::forms::lifecycle::tesdatahandler_address_of_list_files(e, crate::word_as(this))
    )
    .addr();
    if name.is_null() {
        return Ptr::<()>::NULL;
    }
    while (node != 0) && (component_list_item(e, node) != 0) {
        let file = component_list_item(e, node);
        let file_name = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0089_1170,
            crate::scene::frame::member_at_20(e, crate::word_as(file))
        );
        if e.call(0x0040_4dc0, &args![name, file_name]).i32() == 0 {
            return Ptr::<()>::new(file);
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    Ptr::<()>::NULL
}

// Typed from 00462fb0
pub fn tesdatahandler_call_member_array_size(e: &mut Engine, this: Ptr) {
    const ARRAY_INTERIOR_CELLS: u32 = 0x1dc;
    const LIST_WORLD_SPACES: u32 = 0x10;
    let cells = this.byte_add(ARRAY_INTERIOR_CELLS).addr();
    let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(cells)); registers cells).i32();
    for index in 0..count {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0087_7a30,
            engine_core::typed::leaf::array_element(e, cells, index)
        );
        let cell = e.mem.u32(slot);
        if cell != 0 {
            engine_core::typed_call!(crate::game_update::FAMILY, 0x0054_c740, crate::game_update::scripts::cell_run_scripts(e, crate::word_as(cell), 1u8, 1u32); words cell, 1u32, 1u32);
        }
    }
    let mut node = this.byte_add(LIST_WORLD_SPACES).addr();
    while node != 0 {
        let item = component_list_item(e, node);
        if item != 0 {
            let cell = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x005f_36f0,
                crate::ai::movement::word_at_34(e, crate::word_as(item))
            );
            if cell != 0 {
                engine_core::typed_call!(crate::game_update::FAMILY, 0x0054_c740, crate::game_update::scripts::cell_run_scripts(e, crate::word_as(cell), 1u8, 1u32); words cell, 1u32, 1u32);
            }
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 00465040
pub fn tesdatahandler_invoke_list_getter_6377_e0(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x88;
    let mut node = engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_77e0,
        crate::sky::precipitation::member_at_c8(e, crate::word_as(this))
    )
    .addr();
    while node != 0 {
        let item = component_list_item(e, node);
        if item == 0 {
            break;
        }
        e.vcall(item, SLOT, &args![]);
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_2fb0,
        crate::forms::record_values::tesdatahandler_call_member_array_size(e, crate::word_as(this)); inline);
}

// Typed from 004650a0
pub fn tes_data_handler_set_master_file_large_buffer(e: &mut Engine, this: Ptr, size: u32) {
    let mut node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0045_dfc0,
        crate::forms::lifecycle::tesdatahandler_address_of_list_files(e, crate::word_as(this))
    )
    .addr();
    while (node != 0) && (component_list_item(e, node) != 0) {
        let file = component_list_item(e, node);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_1c20,
            crate::forms::operations::tes_file_get_master(e, crate::word_as(file))
        ) {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_3ce0,
                crate::forms::methods::tesfile_set_default_buffer_size(
                    e,
                    crate::word_as(file),
                    crate::word_as(size)
                )
            );
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 0046fd50
pub fn tesdatahandler_query_anim_objects(e: &mut Engine, this: Ptr, value: u32, skip: u32) -> u32 {
    const ANIM_OBJECTS: u32 = 0x1a0;
    let mut skip = skip;
    let mut node = this.byte_add(ANIM_OBJECTS).addr();
    while node != 0 {
        let item = component_list_item(e, node);
        if item == 0 {
            return 0;
        }
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_fdd0,
            crate::forms::methods::tesdatahandler_get_offset_2(
                e,
                crate::word_as(Ptr::<()>::new(item)),
                crate::word_as(value)
            )
        ) {
            if skip == 0 {
                return item;
            }
            skip = skip.wrapping_sub(1);
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    0
}

// Typed from 0047ab40
pub fn bgsopencloseform_query_use_task_queue(e: &mut Engine, reference: u32, sequence: u32) -> u8 {
    const OPEN_TEXT: u32 = 0x0101_1f30;
    const CLOSE_TEXT: u32 = 0x0101_abac;
    const SETTING: u32 = 0x011c_4c64;
    const SLOT: u32 = 0xd0;
    if (reference == 0) || (sequence == 0) {
        return 0;
    }
    let named = component_sequence_named(e, sequence, OPEN_TEXT)
        || component_sequence_named(e, sequence, CLOSE_TEXT);
    if (component_setting_on(e, SETTING) || (!named)) || component_setting_on(e, SETTING) {
        return u8::from(named);
    }
    let node = component_reference_3d(e, reference);
    if node == 0 {
        return 1;
    }
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_7aa0,
        crate::ai::actor_update::thread_is_special(e)
    ) {
        let queue = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        );
        engine_core::typed_call!(
            crate::task_queue::FAMILY,
            0x0087_b0f0,
            crate::task_queue::interface::fn_0087b0f0(
                e,
                crate::word_as(queue),
                crate::word_as(node)
            )
        );
    } else {
        let owner = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        );
        let object = if owner == 0 {
            0u32
        } else {
            engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_43c0,
                crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(owner))
            )
        };
        if object != 0 {
            e.vcall(object, SLOT, &args![node, 1u32, 1u32, 0u32, 0u32]);
        }
    }
    1
}

// Typed from 00481b40
pub fn tes_container_save(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    let mut node = component_list_head(e, this.addr());
    if component_list_item(e, node) == 0 {
        node = 0;
    }
    while node != 0 {
        let item = component_list_item(e, node);
        let object = e.mem.u32(item + FIELD_4);
        if !(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_0d80,
            engine_core::typed::leaf::form_flag_20(e, object)
        )) {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_1310,
                crate::forms::container_item_extra::save_entry(e, crate::word_as(item))
            );
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 00481c80
pub fn tes_container_copy_component(e: &mut Engine, this: Ptr, other: Ptr) {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_TES_CONTAINER: u32 = 0x0118_6c58;
    let source = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_BASE_FORM_COMPONENT),
            crate::word_as(TYPE_TES_CONTAINER),
            0u32
        )
    );
    if source == 0 {
        return;
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_1700, crate::forms::actor_inventory::tes_container_free_object_list(e, crate::word_as(this)); inline);
    let mut node = component_list_head(e, source);
    while (node != 0) && (!component_node_is_empty(e, node)) {
        let item = component_list_item(e, node);
        e.inline_helper()
            .call(0x0048_1a90, &args![this, Ptr::<()>::new(item)]);
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 00481d10
pub fn tes_container_compare_component(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_TES_CONTAINER: u32 = 0x0118_6c58;
    let theirs = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_BASE_FORM_COMPONENT),
            crate::word_as(TYPE_TES_CONTAINER),
            0u32
        )
    );
    if theirs == 0 {
        return true;
    }
    let mut matched = 0i32;
    let mut node = component_list_head(e, this.addr());
    while node != 0 {
        let item = component_list_item(e, node);
        if item != 0 {
            let mut other_node = component_list_head(e, theirs);
            let mut found = false;
            while other_node != 0 {
                let other_item = component_list_item(e, other_node);
                if (other_item != 0)
                    && (!e
                        .call(
                            0x0048_1470,
                            &args![Ptr::<()>::new(other_item), Ptr::<()>::new(item)],
                        )
                        .bool())
                {
                    found = true;
                    break;
                }
                other_node = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0072_6070,
                    engine_core::typed::leaf::word_at_4(e, other_node)
                );
            }
            if !found {
                return true;
            }
            matched = matched.wrapping_add(1);
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    let head = component_list_head(e, theirs);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(head))
    ) != matched
}

// Typed from 00481e10
pub fn tescontainer_query_absolute_value(e: &mut Engine, this: Ptr, flag: u8) -> f32 {
    const FIELD_4: u32 = 4;
    let mut total = 0.0f32.to_bits();
    let mut node = component_list_head(e, this.addr());
    if component_list_item(e, node) == 0 {
        node = 0;
    }
    while node != 0 {
        let item = component_list_item(e, node);
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
        let object = e.mem.u32(item + FIELD_4);
        if engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_0d80,
            engine_core::typed::leaf::form_flag_20(e, object)
        ) {
            continue;
        }
        let count = e.mem.u32(item);
        let count = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_7d40,
            crate::dispatch::methods::object_get_2(e, crate::word_as(count))
        );
        let object = e.mem.u32(item + FIELD_4);
        let weight = engine_core::typed_call!(
            crate::forms::FAMILY, 0x0048_ebc0,
            crate::forms::record_values::form_weight(e, crate::word_as(object), crate::word_as(u32::from(flag)));
            registers object, u32::from(flag)
        ).f64();
        let count = i32::from_ne_bytes(count.to_ne_bytes());
        total = if float_precision() {
            add_weighted_count::<Main24>(total, weight, count)
        } else {
            add_weighted_count::<f64>(total, weight, count)
        };
    }
    f32::from_bits(total)
}

/// `00481e80`..`00481ea0`: the total plus the weight times the count, which `00ec7d40` answers
/// signed and `FILD` loads as such; the multiply and the add round to the thread's precision.
fn add_weighted_count<R: Real>(total: u32, weight: f64, count: i32) -> u32 {
    (R::narrow(weight) * R::narrow(f64::from(count)) + R::load(total)).store()
}

// Typed from 00481eb0
pub fn tescontainer_test_offset(e: &mut Engine, this: Ptr, object: u32) -> bool {
    const FIELD_4: u32 = 4;
    let mut node = component_list_head(e, this.addr());
    if component_list_item(e, node) == 0 {
        node = 0;
    }
    while node != 0 {
        let item = component_list_item(e, node);
        if e.mem.u32(item + FIELD_4) == object {
            return true;
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    false
}

// Typed from 00481fd0
pub fn tescontainer_invoke_offset(e: &mut Engine, this: Ptr, other: Ptr) {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    if other.is_null() {
        return;
    }
    let mut node = component_list_head(e, other.addr());
    while node != 0 {
        let item = component_list_item(e, node);
        if item != 0 {
            let extra = e.mem.u32(item + FIELD_8);
            let count = e.mem.i32(item);
            let object = e.mem.u32(item + FIELD_4);
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_18e0, crate::forms::actor_inventory::merge_container_item(e, crate::word_as(this), crate::word_as(object), crate::word_as(count), crate::word_as(extra)); inline);
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 00482040
pub fn tescontainer_update(e: &mut Engine, this: Ptr, factor: i32) {
    let mut node = component_list_head(e, this.addr());
    while node != 0 {
        let item = component_list_item(e, node);
        if item != 0 {
            let count = e.mem.i32(item).wrapping_mul(factor);
            e.mem.set_i32(item, count);
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 00482a90
pub fn tes_container_get_object_count(e: &mut Engine, this: Ptr, object: u32) -> i32 {
    const FIELD_4: u32 = 4;
    let mut total = 0i32;
    let mut node = component_list_head(e, this.addr());
    while (node != 0) && (component_list_item(e, node) != 0) {
        let item = component_list_item(e, node);
        if e.mem.u32(item + FIELD_4) == object {
            let item = component_list_item(e, node);
            total = total.wrapping_add(e.mem.i32(item));
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    total
}

// Typed from 00489db0
pub fn tes_model_list_copy_component(e: &mut Engine, this: Ptr, other: u32) {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_TES_MODEL_LIST: u32 = 0x0118_6b14;
    const SLOT: u32 = 4;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    let source = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_BASE_FORM_COMPONENT),
            crate::word_as(TYPE_TES_MODEL_LIST),
            0u32
        )
    );
    if source == 0 {
        return;
    }
    e.vcall(this.addr(), SLOT, &args![]);
    let mut node = source.wrapping_add(FIELD_4);
    while node != 0 {
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let name = e.mem.u32(item);
        if name != 0 {
            e.inline_helper()
                .call(0x0048_9fa0, &engine_core::args![this, name]);
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    let textures = engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_d150,
        crate::animation::transform::rotate_of(e, crate::word_as(source))
    )
    .addr();
    engine_core::typed_call!(crate::forms::FAMILY,0x0048_a2c0,crate::forms::models::copy_texture_array(e,this.byte_add(FIELD_C),textures); inline);
}

// Typed from 00489e40
pub fn tes_model_list_compare_component(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_TES_MODEL_LIST: u32 = 0x0118_6b14;
    const FIELD_4: u32 = 4;
    let source = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_BASE_FORM_COMPONENT),
            crate::word_as(TYPE_TES_MODEL_LIST),
            0u32
        )
    );
    if source == 0 {
        return true;
    }
    let mut mine = this.addr().wrapping_add(FIELD_4);
    let mut theirs = source.wrapping_add(FIELD_4);
    while (mine != 0) && (theirs != 0) {
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, mine)
        );
        let a = e.mem.u32(item);
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, theirs)
        );
        let b = e.mem.u32(item);
        if ((a == 0) && (b != 0)) || ((a != 0) && (b == 0)) {
            return true;
        }
        if ((a != 0) && (b != 0)) && (e.call(0x0040_4dc0, &args![a, b]).u32() != 0) {
            return true;
        }
        mine = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, mine)
        );
        theirs = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, theirs)
        );
    }
    (mine != 0) || (theirs != 0)
}

// Typed from 0048aba0
pub fn tes_model_texture_swap_copy_component(e: &mut Engine, this: Ptr, other: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9430,
        crate::forms::components::tes_model_copy_component(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    );
    let source = component_as_texture_swap(e, other);
    if source == 0 {
        return;
    }
    engine_core::typed_call!(crate::forms::FAMILY,0x0048_ade0,crate::forms::texture_swaps::clear(e,crate::word_as(this)); inline);
    let mut node = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(source))
    );
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let data = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let entry = e.mem.u32(data);
        let texture_set = e.mem.u32(entry);
        let index = e.mem.i32(entry + FIELD_4);
        engine_core::typed_call!(crate::forms::FAMILY,0x0048_ae30,crate::forms::texture_swaps::add(e,crate::word_as(this),crate::word_as(entry + FIELD_8),crate::word_as(index),crate::word_as(texture_set)); inline);
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 0048ac40
pub fn tes_model_texture_swap_compare_component(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9480,
        crate::forms::models::different_model(e, this, other)
    ) {
        return true;
    }
    let source = component_as_texture_swap(e, other);
    if source == 0 {
        return true;
    }
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(source))
    );
    let theirs = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(list))
    ))
    .u32();
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(this))
    );
    let mine = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(list))
    ))
    .u32();
    if theirs != mine {
        return true;
    }
    let mut node = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(source))
    );
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let data = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let entry = e.mem.u32(data);
        let index = e.mem.i32(entry + FIELD_4);
        let own = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_ad70,
            crate::forms::record_values::tes_model_texture_swap_get_tex_swap(
                e,
                crate::word_as(this),
                crate::word_as(index)
            ); inline);
        if own == 0 {
            return true;
        }
        if e.mem.u32(own) != e.mem.u32(entry) {
            return true;
        }
        if ((e.mem.i8(own + FIELD_8) != 0) && (e.mem.i8(entry + FIELD_8) != 0))
            && (e
                .call(0x0040_4dc0, &args![own + FIELD_8, entry + FIELD_8])
                .u32()
                != 0)
        {
            return true;
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    false
}

// Typed from 0048ad70
pub fn tes_model_texture_swap_get_tex_swap(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const FIELD_4: u32 = 4;
    if index == (-1) {
        return 0;
    }
    let mut node = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(this))
    );
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let data = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let entry = e.mem.u32(data);
        if index == e.mem.i32(entry + FIELD_4) {
            let data = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, node)
            );
            return e.mem.u32(data);
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    0
}

// Typed from 0048bd50
pub fn tes_reaction_form_copy_component(e: &mut Engine, this: Ptr, other: u32) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0xc;
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let source = component_as_reaction_form(e, other);
    if source == 0 {
        return;
    }
    e.inline_helper()
        .call(0x0048_bb10, &engine_core::args![this]);
    let mut target = component_list_head(e, this.addr());
    let mut node = component_list_head(e, source);
    e.with_stack(FRAME_BYTES, |e, copy_at| {
        while (node != 0) && (component_list_item(e, node) != 0) {
            let item = component_list_item(e, node);
            let copy = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
            )
            .addr();
            e.mem.set_u32(copy_at.addr(), copy);
            for offset in [FIELD_0, FIELD_4, FIELD_8] {
                let word = e.mem.u32(item + offset);
                e.mem.set_u32(copy + offset, word);
            }
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5820,
                crate::ai::actor_state::list_append(
                    e,
                    crate::word_as(target),
                    crate::word_as(copy_at)
                )
            );
            if (engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, target)
            )) != 0
            {
                target = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0072_6070,
                    engine_core::typed::leaf::word_at_4(e, target)
                );
            }
            node = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, node)
            );
        }
    });
}

// Typed from 0048be40
pub fn tes_reaction_form_compare_component(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let source = component_as_reaction_form(e, other);
    if source == 0 {
        return true;
    }
    let mut mine = component_list_head(e, this.addr());
    let mut theirs = component_list_head(e, source);
    while mine != 0 {
        if theirs == 0 {
            return true;
        }
        let a = component_list_item(e, mine);
        let b = component_list_item(e, theirs);
        if (a != 0) && (b != 0) {
            for offset in [FIELD_0, FIELD_4, FIELD_8] {
                if e.mem.u32(a + offset) != e.mem.u32(b + offset) {
                    return true;
                }
            }
        } else {
            if (a != 0) || (b != 0) {
                return true;
            }
        }
        theirs = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, theirs)
        );
        mine = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, mine)
        );
    }
    (theirs != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, theirs)
        )))
}

// Typed from 0048c9d0
pub fn tesreactionform_invoke_frame_bytes(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 4;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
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
    let mut count = 0u32;
    let start = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    );
    let mut node = this.addr().wrapping_add(FIELD_4);
    while node != 0 {
        let item = component_list_item(e, node);
        if item != 0 {
            let form = e.mem.u32(item);
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_5df0,
                crate::save::refs::save_form_id(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(form),
                    0u32
                )
            );
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(item + FIELD_4),
                    crate::word_as(ARGUMENT),
                    0u32
                )
            );
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(item + FIELD_8),
                    crate::word_as(ARGUMENT),
                    0u32
                )
            );
            count = count.wrapping_add(1);
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count),
            crate::word_as(start)
        )
    );
}

// Typed from 0048d700
pub fn tes_spell_list_compare_component(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_TES_SPELL_LIST: u32 = 0x0118_6ba4;
    let source = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_BASE_FORM_COMPONENT),
            crate::word_as(TYPE_TES_SPELL_LIST),
            0u32
        )
    );
    if source == 0 {
        return true;
    }
    let mut count = 0u32;
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, this)
    );
    while node != 0 {
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let spell = e.mem.u32(item);
        if spell != 0 {
            if !e
                .inline_helper()
                .call(0x0048_d830, &args![Ptr::<()>::new(source), spell])
                .bool()
            {
                return true;
            }
            count = count.wrapping_add(1);
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    let list = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, source)
    );
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(list))
    ))
    .u32()
        != count
    {
        return true;
    }
    let mut count = 0u32;
    let mut node = engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_d150,
        crate::animation::transform::rotate_of(e, crate::word_as(this))
    )
    .addr();
    while node != 0 {
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if e.mem.u32(item) != 0 {
            let item = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, node)
            );
            let spell = e.mem.u32(item);
            if !e
                .inline_helper()
                .call(0x0048_d880, &args![Ptr::<()>::new(source), spell])
                .bool()
            {
                return true;
            }
            count = count.wrapping_add(1);
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    let list = engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_d150,
        crate::animation::transform::rotate_of(e, crate::word_as(source))
    )
    .addr();
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(list))
    ))
    .u32()
        != count
}

// Typed from 004a4650
pub fn update_free_node(e: &mut Engine, this: Ptr) {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    let list = this.addr();
    let mut node = e.mem.u32(list);
    while node != 0 {
        let current = node;
        node = e.mem.u32(node);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004a_4930,
            crate::forms::lifecycle::ni_pointer_invoke_ni_pointer_assign(
                e,
                crate::word_as(this),
                crate::word_as(current)
            )
        );
    }
    e.mem.set_u32(list + FIELD_8, 0);
    e.mem.set_u32(list, 0);
    e.mem.set_u32(list + FIELD_4, 0);
}

// Typed from 004a9050
pub fn tes_read_global(e: &mut Engine) -> i32 {
    const SETTING_LOADED_AREA_NON_ACTOR_BUDGET: u32 = 0x011c_5b20;
    const TES_SINGLETON: u32 = 0x011d_ea10;
    const LIMIT: u32 = 0x3c;
    const SETTING_WASTELAND_LOD_ADJUSTMENT: u32 = 0x011c_5ae0;
    const SETTING_CITY_LOD_ADJUSTMENT: u32 = 0x011c_5c04;
    let mut budget = i32::from_ne_bytes(
        component_setting_value(e, SETTING_LOADED_AREA_NON_ACTOR_BUDGET).to_ne_bytes(),
    );
    let tes = e.mem.u32(TES_SINGLETON);
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(tes))
    ) == 0
    {
        let mut world = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(tes))
        );
        while world != 0 {
            if engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0058_6390,
                crate::game_update::cell_frame::world_parent_for(
                    e,
                    crate::word_as(world),
                    crate::word_as(1u32)
                )
            ) == 0
            {
                break;
            }
            world = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0058_6390,
                crate::game_update::cell_frame::world_parent_for(
                    e,
                    crate::word_as(world),
                    crate::word_as(1u32)
                )
            );
        }
        if world != 0 {
            let adjustment = if (engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, world)
            )) == LIMIT
            {
                component_setting_value(e, SETTING_WASTELAND_LOD_ADJUSTMENT)
            } else {
                component_setting_value(e, SETTING_CITY_LOD_ADJUSTMENT)
            };
            budget = budget.wrapping_sub(i32::from_ne_bytes(adjustment.to_ne_bytes()));
        }
    }
    budget
}

// Typed from 004b10d0
pub fn get_limit(e: &mut Engine, month: i32) -> u32 {
    const LIMIT: i32 = 0xc;
    const DAYS_PER_MONTH: u32 = 0x0118_8ecc;
    const STRIDE: u32 = 2;
    const MASK: u32 = 0xffff_0000;
    if month >= LIMIT {
        return 0;
    }
    let days = e.mem.u16(
        DAYS_PER_MONTH.wrapping_add((u32::from_ne_bytes(month.to_ne_bytes())).wrapping_mul(STRIDE)),
    );
    (u32::from_ne_bytes(month.to_ne_bytes()) & MASK) | u32::from(days)
}

// Typed from 004b7650
pub fn globalfunc_get_language_names(e: &mut Engine, index: i32) -> u32 {
    const LANGUAGE_NAMES: u32 = 0x0118_8f84;
    const STRIDE: u32 = 4;
    e.mem.u32(
        LANGUAGE_NAMES.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)),
    )
}

// Typed from 004bc280
pub fn update_offset(e: &mut Engine, this: Ptr, colour: Ptr) {
    const FIELD_C8: u32 = 0xc8;
    const WORD_COUNT: u32 = 3;
    crate::dispatch::copy_words(e, colour.addr(), this.addr() + FIELD_C8, WORD_COUNT);
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_c2c0,
        crate::game_update::cell_frame::light_bump_revision(e, crate::word_as(this))
    );
}

// Typed from 004d5e10
pub fn misc_stat_manager_mod_val(e: &mut Engine, id: i32, amount: i32) {
    const MISC_STAT_COUNT: u32 = 0x2b;
    const MISC_STAT_TABLE: u32 = 0x011c_6d50;
    const STRIDE: u32 = 4;
    const I_VAL: u32 = 4;
    const ARGUMENT: u32 = 0xb;
    const MOD_VAL_FAILED: u32 = 0x0102_0d68;
    if amount == 0 {
        return;
    }
    if (id < i32::from_ne_bytes(MISC_STAT_COUNT.to_ne_bytes()))
        && (e.mem.u32(
            MISC_STAT_TABLE
                .wrapping_add((u32::from_ne_bytes(id.to_ne_bytes())).wrapping_mul(STRIDE)),
        ) != 0)
    {
        let stat = Ptr::<()>::new(
            e.mem.u32(
                MISC_STAT_TABLE
                    .wrapping_add((u32::from_ne_bytes(id.to_ne_bytes())).wrapping_mul(STRIDE)),
            ),
        );
        let value = e.mem.i32(stat.byte_add(I_VAL).addr()).wrapping_add(amount);
        let stat = Ptr::<()>::new(
            e.mem.u32(
                MISC_STAT_TABLE
                    .wrapping_add((u32::from_ne_bytes(id.to_ne_bytes())).wrapping_mul(STRIDE)),
            ),
        );
        e.mem.set_i32(stat.byte_add(I_VAL).addr(), value);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_5950,
            crate::forms::challenge::count_event(
                e,
                crate::word_as(ARGUMENT),
                crate::word_as(amount),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(u32::from(low_half(id as u32))),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        let class = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004d_5e00,
            crate::forms::fields::miscstats_return_constant(e)
        );
        let tile = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_9030,
            crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(class))
        );
        let menu = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3c90,
            crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
        )
        .addr();
        if menu != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_dad0,
                crate::interface::stats_menu::fn_007ddad0(
                    e,
                    crate::word_as(menu),
                    crate::word_as(id)
                )
            );
        }
    } else {
        e.call(0x005b_5e40, &args![MOD_VAL_FAILED, id, amount]);
    }
}

// Typed from 004fa1a0
pub fn tes_form_start_form(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    let mut node = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9140,
        crate::magic::enchantment_item::plus_1c(e, crate::word_as(this))
    );
    while node != 0 {
        let entry = component_list_item(e, node);
        if (entry != 0) && (e.mem.u32(entry + FIELD_4) != 0) {
            component_save_entry(e, entry);
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 004fa2f0
pub fn tes_form_invoke_first_node(e: &mut Engine, this: Ptr, other: u32) {
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_61f4;
    const SLOT: u32 = 0x18;
    const FIELD_1: u32 = 1;
    const FIELD_4: u32 = 4;
    let cast = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(RECORD),
            crate::word_as(RECORD_2),
            0u32
        )
    );
    if cast == 0 {
        return;
    }
    e.vcall(this.addr(), SLOT, &args![]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(cast))
    );
    let mut node = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9140,
        crate::magic::enchantment_item::plus_1c(e, crate::word_as(cast))
    );
    while node != 0 {
        let entry = component_list_item(e, node);
        if entry != 0 {
            let flag = e.mem.u8(entry + FIELD_1);
            let name = e.mem.u32(entry + FIELD_4);
            let priority = e.mem.u8(entry);
            e.inline_helper()
                .call(0x004f_a500, &args![this, priority, name, flag]);
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 004fa390
pub fn test_first_node(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_61f4;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    const FIELD_1: u32 = 1;
    let cast = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(RECORD),
            crate::word_as(RECORD_2),
            0u32
        )
    );
    if cast == 0 {
        return true;
    }
    let mut theirs = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9140,
        crate::magic::enchantment_item::plus_1c(e, crate::word_as(cast))
    );
    let their_count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(theirs))
    ))
    .u32();
    let list = this.addr() + FIELD_1C;
    if their_count
        != engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(list))
        ))
        .u32()
    {
        return true;
    }
    let mut ours = list;
    while theirs != 0 {
        let their_entry = component_list_item(e, theirs);
        let our_entry = component_list_item(e, ours);
        if ((their_entry == 0) && (our_entry != 0)) || ((their_entry != 0) && (our_entry == 0)) {
            return true;
        }
        if (their_entry != 0) && (our_entry != 0) {
            if i8::from_ne_bytes(e.mem.u8(their_entry).to_ne_bytes())
                != i8::from_ne_bytes(e.mem.u8(our_entry).to_ne_bytes())
            {
                return true;
            }
            let their_name = e.mem.u32(their_entry + FIELD_4);
            let our_name = e.mem.u32(our_entry + FIELD_4);
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_8b20,
                crate::dispatch::forward::forward_strcmp(
                    e,
                    crate::word_as(their_name),
                    crate::word_as(our_name)
                )
            ))
            .u32()
                != 0
            {
                return true;
            }
            if i8::from_ne_bytes(e.mem.u8(their_entry + FIELD_1).to_ne_bytes())
                != i8::from_ne_bytes(e.mem.u8(our_entry + FIELD_1).to_ne_bytes())
            {
                return true;
            }
        }
        ours = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, ours)
        );
        theirs = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, theirs)
        );
    }
    false
}

// Typed from 004fa970
pub fn invoke_string_length(e: &mut Engine, this: Ptr, a: u32, b: u32) {
    const STEP: u32 = 0x18;
    const FIELD_4: u32 = 4;
    const GLOBAL: u32 = 0x011c_3b3c;
    const FIELD_8: u32 = 8;
    let mut node = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9140,
        crate::magic::enchantment_item::plus_1c(e, crate::word_as(this.addr().wrapping_sub(STEP)))
    );
    while node != 0 {
        let item_address = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let entry = e.mem.u32(item_address);
        if (entry != 0) && (e.mem.u32(entry + FIELD_4) != 0) {
            let name = e.mem.u32(entry + FIELD_4);
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(name))
            ) != 0
            {
                let target = e.mem.u32(GLOBAL);
                let name = e.mem.u32(entry + FIELD_4);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_42c0, crate::cell_refs::reference_queries::modelloader_invoke_frame_bytes(e, crate::word_as(target), crate::word_as(name), crate::word_as(entry + FIELD_8), crate::word_as(a), crate::word_as(b), crate::word_as(1u32), crate::word_as(1u32), crate::word_as(0u32), crate::word_as(0u32)); words target, name, entry + FIELD_8, a, b, 1u32, 1u32, 0u32, 0u32);
            }
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 004feeb0
pub fn bgs_talking_activator_activate(
    e: &mut Engine,
    this: Ptr,
    reference: Ptr,
    activator: Ptr,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> bool {
    const PLAYER: u32 = 0x011d_ea3c;
    const FIELD_C: u32 = 0xc;
    const OBJECT: u32 = 0x011d_4810;
    const NOTICE_VALUE: u32 = 0x0101_62c0;
    const SLOT: u32 = 0xfc;
    const SLOT_2: u32 = 0x48;
    const RECORD: u32 = 0x8000_0000;
    const SLOT_3: u32 = 0x100;
    const VATS: u32 = 0x011f_2250;
    const FIELD_90: u32 = 0x90;
    const ARGUMENT: u32 = 4;
    const LIMIT: u32 = 0x1c;
    const SLOT_4: u32 = 0x280;
    if activator.addr() == e.mem.u32(PLAYER) {
        let extra = component_talking_actor_extra(e, reference);
        if (extra != 0) && (e.mem.u32(extra + FIELD_C) != 0) {
            let word = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(OBJECT))
            );
            let value = x87_quiet_bits(e.mem.u32(NOTICE_VALUE));
            e.call(0x0070_52f0, &args![word, 0u32, 0u32, 0u32, value, 0u32]);
            return false;
        }
    }
    let talker = if e.vcall(reference.addr(), SLOT, &args![]).bool() {
        reference.addr()
    } else {
        let list = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_e060,
            crate::extra_data::more_setters::set_talking_actor(
                e,
                crate::word_as(list),
                crate::word_as(this),
                crate::word_as(reference)
            )
        );
        e.vcall(reference.addr(), SLOT_2, &args![RECORD]);
        let extra = component_talking_actor_extra(e, reference);
        e.mem.u32(extra + FIELD_C)
    };
    let target = if e.vcall(activator.addr(), SLOT_3, &args![]).bool() {
        activator.addr()
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_8950,
            crate::cell_refs::methods::tes_object_refr_add_talking_activator_mobile_object_refr(
                e,
                crate::word_as(activator)
            )
        )
    };
    if talker == 0 {
        return true;
    }
    if activator.addr() == e.mem.u32(PLAYER) {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009c_8950,
            crate::ai::vats::vats_quit_vats_playback(
                e,
                crate::word_as(VATS),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        let temp_ref = e.mem.u32(this.addr() + FIELD_90);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_9470,
            crate::interface::interface_cpp_p2::interface_queue_menu_create(
                e,
                crate::word_as(ARGUMENT),
                crate::word_as(talker),
                0u32,
                crate::word_as(temp_ref),
                1u32
            );
            words ARGUMENT, talker, 0u32, temp_ref, 1u32; unused 0u32
        );
        return true;
    }
    let mut package = 0u32;
    if engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x0093_44a0,
        crate::ai_queries::queries::current_package(e, crate::word_as(talker))
    ) != 0
    {
        let current = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0093_44a0,
            crate::ai_queries::queries::current_package(e, crate::word_as(talker))
        );
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(current))
        ))
        .u32()
            == LIMIT
        {
            package = engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x0093_44a0,
                crate::ai_queries::queries::current_package(e, crate::word_as(talker))
            );
        }
    }
    if (package != 0)
        && (engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009e_e040,
            crate::ai::operations::dialogue_package_get_actor_started_conversation(
                e,
                crate::word_as(package)
            )
        )
        .addr()
            == target)
    {
        return true;
    }
    e.vcall(
        talker,
        SLOT_4,
        &args![target, 0u32, 0u32, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32],
    );
    true
}

// Typed from 00503510
pub fn tes_ammo_copy_from_form(e: &mut Engine, this: Ptr, other: Ptr) {
    const TES_FORM_TYPE: u32 = 0x0118_3028;
    const TYPE_TES_AMMO: u32 = 0x0118_40c4;
    const FIELD_A8: u32 = 0xa8;
    const ARGUMENT: u32 = 8;
    const FIELD_B0: u32 = 0xb0;
    const ARGUMENT_2: u32 = 0x14;
    const FIELD_C4: u32 = 0xc4;
    const FIELD_CC: u32 = 0xcc;
    const FRAME_BYTES: u32 = 4;
    let base = this.addr();
    let cast = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TES_FORM_TYPE),
            crate::word_as(TYPE_TES_AMMO),
            0u32
        )
    );
    if cast == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(other))
    );
    let source = e
        .call(0x0050_3650, &args![Ptr::<()>::new(cast)])
        .ptr::<()>();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(base + FIELD_A8),
            crate::word_as(source),
            crate::word_as(ARGUMENT)
        )
    );
    let source = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0098_4230,
        crate::ai::fields::run_member_address_at_b0(e, crate::word_as(cast))
    )
    .addr();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(base + FIELD_B0),
            crate::word_as(source),
            crate::word_as(ARGUMENT_2)
        )
    );
    let kind = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(cast)); registers cast).u32();
    e.call(0x004f_15a0, &args![this, kind]);
    for offset in [FIELD_C4, FIELD_CC] {
        let text = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, cast + offset)
        );
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(base + offset),
                crate::word_as(text),
                crate::word_as(0u32)
            )
        );
    }
    loop {
        let list = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0092_3000,
            crate::ai::actor_step::member_at_d4(e, crate::word_as(this))
        );
        if u8::from(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, list)
        )) != 0
        {
            break;
        }
        let list = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0092_3000,
            crate::ai::actor_step::member_at_d4(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
    let mut node = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0092_3000,
        crate::ai::actor_step::member_at_d4(e, crate::word_as(cast))
    );
    while node != 0 {
        if u8::from(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )) != 0
        {
            break;
        }
        let data = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let effect = e.mem.u32(data);
        e.with_stack(FRAME_BYTES, |e, item| {
            e.mem.set_u32(item.addr(), effect);
            let list = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0092_3000,
                crate::ai::actor_step::member_at_d4(e, crate::word_as(this))
            );
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5820,
                crate::ai::actor_state::list_append(e, crate::word_as(list), crate::word_as(item))
            );
        });
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 00503670
pub fn tes_ammo_compare_with_form(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const TES_FORM_TYPE: u32 = 0x0118_3028;
    const TYPE_TES_AMMO: u32 = 0x0118_40c4;
    const FIELD_A8: u32 = 0xa8;
    const ARGUMENT: u32 = 8;
    const FIELD_B0: u32 = 0xb0;
    const ARGUMENT_2: u32 = 0x14;
    const FIELD_CC: u32 = 0xcc;
    const FIELD_C4: u32 = 0xc4;
    const SLOT: u32 = 0x10c;
    let base = this.addr();
    let cast = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TES_FORM_TYPE),
            crate::word_as(TYPE_TES_AMMO),
            0u32
        )
    );
    if cast == 0 {
        return true;
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(cast)
        )
    ) != 0
    {
        return true;
    }
    let theirs = e
        .call(0x0050_3650, &args![Ptr::<()>::new(cast)])
        .ptr::<()>();
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(base + FIELD_A8),
            crate::word_as(theirs),
            crate::word_as(ARGUMENT)
        )
    ))
    .u32()
        != 0
    {
        return true;
    }
    let theirs = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0098_4230,
        crate::ai::fields::run_member_address_at_b0(e, crate::word_as(cast))
    )
    .addr();
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(base + FIELD_B0),
            crate::word_as(theirs),
            crate::word_as(ARGUMENT_2)
        )
    ))
    .u32()
        != 0
    {
        return true;
    }
    for offset in [FIELD_CC, FIELD_C4] {
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0050_1c90, crate::forms::methods::query(e, crate::word_as(base + offset), crate::word_as(cast + offset), 1u8); words base + offset, cast + offset, 1u32))
            .u32()
            != 0
        {
            return true;
        }
    }
    let list = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0092_3000,
        crate::ai::actor_step::member_at_d4(e, crate::word_as(this))
    );
    let mine = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(list))
    ))
    .u32();
    let list = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0092_3000,
        crate::ai::actor_step::member_at_d4(e, crate::word_as(cast))
    );
    if mine
        != engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(list))
        ))
        .u32()
    {
        return true;
    }
    let mut mine = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0092_3000,
        crate::ai::actor_step::member_at_d4(e, crate::word_as(this))
    );
    let mut theirs = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0092_3000,
        crate::ai::actor_step::member_at_d4(e, crate::word_as(cast))
    );
    while theirs != 0 {
        if u8::from(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, theirs)
        )) != 0
        {
            break;
        }
        if (mine == 0)
            || (u8::from(engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0082_56d0,
                engine_core::typed::leaf::both_words_zero(e, mine)
            )) != 0)
        {
            return true;
        }
        let data = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, mine)
        );
        let effect = e.mem.u32(data);
        let data = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, theirs)
        );
        let their_effect = e.mem.u32(data);
        if e.vcall(effect, SLOT, &args![their_effect]).u8() != 0 {
            return true;
        }
        theirs = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, theirs)
        );
        mine = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, mine)
        );
    }
    false
}

// Typed from 00503a70
pub fn tes_ammo_build_menu_string(e: &mut Engine, this: Ptr, out: u32, size: u32) {
    const FRAME_BYTES: u32 = 0x108;
    const ARGUMENT: u32 = 0x100;
    const RECORD: u32 = 0x0101_2648;
    let mut appended = false;
    e.mem.set_u8(out, 0);
    e.with_stack(FRAME_BYTES, |e, text| {
        e.mem.set_u8(text.addr(), 0);
        let mut node = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0092_3000,
            crate::ai::actor_step::member_at_d4(e, crate::word_as(this))
        );
        while node != 0 {
            let data = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, node)
            );
            if e.mem.u32(data) == 0 {
                break;
            }
            let data = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, node)
            );
            let effect = e.mem.u32(data);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0059_a1e0,
                crate::forms::ammunition::effect_text(e, Ptr::new(effect), text.addr(), ARGUMENT)
            );
            let data = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, node)
            );
            let effect = e.mem.u32(data);
            node = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, node)
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0059_a1e0,
                crate::forms::ammunition::effect_text(e, Ptr::new(effect), text.addr(), ARGUMENT)
            );
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(text))
            ) != 0
            {
                if appended {
                    engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            crate::word_as(out),
                            crate::word_as(size),
                            crate::word_as(RECORD)
                        )
                    );
                    engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            crate::word_as(out),
                            crate::word_as(size),
                            crate::word_as(text)
                        )
                    );
                } else {
                    engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            crate::word_as(out),
                            crate::word_as(size),
                            crate::word_as(text)
                        )
                    );
                    appended = true;
                }
            }
        }
    });
}

// Typed from 00509920
pub fn tes_furniture_get_marker_target_offset(
    e: &mut Engine,
    _this: Ptr,
    result: Ptr,
    marker_type: u32,
    scale: f32,
) -> Ptr {
    const DEFAULT_MARKER_OFFSET: u32 = 0x011f_426c;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const LIMIT: u32 = 0x28;
    const MARKER_OFFSET_TABLE: u32 = 0x0118_9fa0;
    const STEP: u32 = 0x10;
    const ONE: u32 = 0x0101_2070;
    let mut x = e.mem.u32(DEFAULT_MARKER_OFFSET);
    let mut y = e.mem.u32(DEFAULT_MARKER_OFFSET + FIELD_4);
    let mut z = e.mem.u32(DEFAULT_MARKER_OFFSET + FIELD_8);
    if (marker_type != 0) && (marker_type <= LIMIT) {
        let entry = MARKER_OFFSET_TABLE + ((marker_type - 1) * STEP);
        let setting_x = e.mem.u32(entry);
        let address_x = component_setting_pointer(e, setting_x);
        x = x87_quiet_bits(e.mem.u32(address_x));
        let setting_y = e.mem.u32(entry + FIELD_4);
        let address_y = component_setting_pointer(e, setting_y);
        y = x87_quiet_bits(e.mem.u32(address_y));
        let setting_z = e.mem.u32(entry + FIELD_8);
        let address_z = component_setting_pointer(e, setting_z);
        let third = e.mem.u32(address_z);
        let one = e.mem.f64(ONE);
        z = if float_precision() {
            scaled_offset::<Main24>(scale.to_bits(), one, third)
        } else {
            scaled_offset::<f64>(scale.to_bits(), one, third)
        };
    }
    e.mem.set_u32(result.addr(), x);
    e.mem.set_u32(result.addr() + FIELD_4, y);
    e.mem.set_u32(result.addr() + FIELD_8, z);
    result
}

/// `00509995`..`005099a0`: the scale less one times the setting's height; the subtract and the
/// multiply round to the thread's precision.
fn scaled_offset<R: Real>(scale: u32, one: f64, height: u32) -> u32 {
    ((R::load(scale) - R::narrow(one)) * R::load(height)).store()
}

// Typed from 005099c0
pub fn query_limit(e: &mut Engine, _this: Ptr, index: u32) -> f32 {
    const LIMIT: u32 = 0x28;
    const RECORD: u32 = 0x0118_9fac;
    const SHIFT: u32 = 4;
    let mut value = 0.0f32;
    if (index > 0) && (index <= LIMIT) {
        let entry = e.mem.u32(RECORD + ((index - 1) << SHIFT));
        let address = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(entry))
        );
        value = engine_core::x87::x87_quiet(f32::from_bits(e.mem.u32(address)));
    }
    value
}

// Typed from 00540de0
pub fn teslandtexture_update_grass_list(e: &mut Engine, this: Ptr, other: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT: u32 = 3;
    const FIELD_1F: u32 = 0x1f;
    const P_TEXTURE_SET: u32 = 0x18;
    const FRAME_BYTES: u32 = 4;
    const FIELD_20: u32 = 0x20;
    let source = component_cast_land_texture(e, other);
    if source == 0 {
        return;
    }
    let at = this.addr();
    let list = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0089_1170,
        crate::scene::frame::member_at_20(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(at + FIELD_1C),
            crate::word_as(source + FIELD_1C),
            crate::word_as(ARGUMENT)
        )
    );
    let exponent = e.mem.u8(source + FIELD_1F);
    e.mem.set_u8(at + FIELD_1F, exponent);
    let set = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(source))
    );
    e.mem.set_u32(this.byte_add(P_TEXTURE_SET).addr(), set);
    let mut node = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0089_1170,
        crate::scene::frame::member_at_20(e, crate::word_as(source))
    );
    while node != 0 {
        if u8::from(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )) != 0
        {
            break;
        }
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let grass = e.mem.u32(item);
        e.with_stack(FRAME_BYTES, |e, slot| {
            e.mem.set_u32(slot.addr(), grass);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5820,
                crate::ai::actor_state::list_append(
                    e,
                    crate::word_as(at + FIELD_20),
                    crate::word_as(slot)
                )
            );
        });
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 00541440
pub fn tes_land_texture_save(e: &mut Engine, this: Ptr) {
    const P_TEXTURE_SET: u32 = 0x18;
    const RECORD: u32 = 0x4d41_4e54;
    const FIELD_1C: u32 = 0x1c;
    const RECORD_2: u32 = 0x4d41_4e48;
    const ARGUMENT: u32 = 3;
    const FIELD_1F: u32 = 0x1f;
    const RECORD_3: u32 = 0x4d41_4e53;
    const RECORD_4: u32 = 0x4d41_4e47;
    let at = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    let set = e.mem.u32(this.byte_add(P_TEXTURE_SET).addr());
    if set != 0 {
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, set)
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5910,
            crate::forms::tesform::add_chunk_word(e, crate::word_as(RECORD), crate::word_as(id))
        );
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0
    {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(at + FIELD_1C))
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5990,
        crate::forms::tesform::add_chunk_data(
            e,
            crate::word_as(RECORD_2),
            crate::word_as(at + FIELD_1C),
            crate::word_as(ARGUMENT)
        )
    );
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0
    {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(at + FIELD_1C))
        );
    }
    let exponent = u32::from(e.mem.u8(at + FIELD_1F));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_58f0,
        crate::forms::tesform::add_chunk_byte(
            e,
            crate::word_as(RECORD_3),
            crate::word_as(exponent)
        )
    );
    let mut node = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0089_1170,
        crate::scene::frame::member_at_20(e, crate::word_as(this))
    );
    while node != 0 {
        if u8::from(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )) != 0
        {
            break;
        }
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let grass = e.mem.u32(item);
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, grass)
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5910,
            crate::forms::tesform::add_chunk_word(e, crate::word_as(RECORD_4), crate::word_as(id))
        );
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 00581f50
pub fn tesweather_invoke_operator_delete(e: &mut Engine, this: Ptr) {
    let mut node = this.addr();
    while node != 0 {
        let item_at = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if e.mem.u32(item_at) == 0 {
            break;
        }
        let item_at = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let item = e.mem.u32(item_at);
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(item))
        );
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(this))
    );
}

// Typed from 00582780
pub fn tesweatherlist_invoke_operator_delete(e: &mut Engine, this: Ptr) {
    let mut node = this.addr();
    while node != 0 {
        let item_at = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let item = e.mem.u32(item_at);
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(item))
        );
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(this))
    );
}

// Typed from 0058fb30
pub fn bgslistform_update_list_add_tail(e: &mut Engine, this: Ptr, source: Ptr) {
    const FRAME_BYTES: u32 = 4;
    let other = component_cast_to_list_form(e, source);
    if other == 0 {
        return;
    }
    let mut node = component_list_of_forms(e, other);
    e.with_stack(FRAME_BYTES, |e, item_at| {
        while (node != 0) && (!component_node_is_empty(e, node)) {
            let item = component_list_item(e, node);
            e.mem.set_u32(item_at.addr(), item);
            let list = component_list_of_forms(e, this.addr());
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5820,
                crate::ai::actor_state::list_append(
                    e,
                    crate::word_as(list),
                    crate::word_as(item_at)
                )
            );
            node = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, node)
            );
        }
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(other))
    );
}

// Typed from 0058fbc0
pub fn bgslistform_test_list_count(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let other = component_cast_to_list_form(e, other);
    if other == 0 {
        return true;
    }
    let list = component_list_of_forms(e, this.addr());
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(list))
    ))
    .u32();
    let other_list = component_list_of_forms(e, other);
    if count
        != engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(other_list))
        ))
        .u32()
    {
        return true;
    }
    let mut node = component_list_of_forms(e, this.addr());
    let mut other_node = component_list_of_forms(e, other);
    while (((node != 0) && (!component_node_is_empty(e, node))) && (other_node != 0))
        && (!component_node_is_empty(e, other_node))
    {
        if component_list_item(e, node) != component_list_item(e, other_node) {
            return true;
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
        other_node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, other_node)
        );
    }
    (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    ) != 0)
}

// Typed from 0058fcc0
pub fn bgslistform_start_form(e: &mut Engine, this: Ptr) {
    const SIG_LNAM: u32 = 0x4d41_4e4c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    let mut node = component_list_of_forms(e, this.addr());
    while (node != 0) && (!component_node_is_empty(e, node)) {
        let item = component_list_item(e, node);
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, item)
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5910,
            crate::forms::tesform::add_chunk_word(e, crate::word_as(SIG_LNAM), crate::word_as(id))
        );
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 0058ff60
pub fn bgs_list_form_get_item_index(e: &mut Engine, this: Ptr, form: u32) -> i32 {
    const FIELD_1: i32 = 1;
    let mut index = 0i32;
    let mut node = component_list_of_forms(e, this.addr());
    while (node != 0) && (!component_node_is_empty(e, node)) {
        if component_list_item(e, node) == form {
            break;
        }
        index += FIELD_1;
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    if node == 0 {
        index = -1;
    }
    index
}

// Typed from 00590080
pub fn invoke_base_save(e: &mut Engine, this: Ptr, buffer: u32) {
    const FRAME_BYTES: u32 = 4;
    const CHANGED_FLAG: u32 = 0x8000_0000;
    const STEP: u32 = 0x18;
    const STEP_2: u32 = 0x20;
    const ARGUMENT: u32 = 4;
    const FIELD_20: u32 = 0x20;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d60,
        crate::forms::tesform::write_flags(e, crate::word_as(this), crate::word_as(buffer))
    );
    let wanted = e.with_stack(FRAME_BYTES, |e, local| {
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
                crate::word_as(CHANGED_FLAG)
            )
        )
    });
    if !wanted {
        return;
    }
    let mut node = this.addr().wrapping_add(STEP);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr().wrapping_add(STEP_2)),
            crate::word_as(ARGUMENT),
            0u32
        )
    );
    let mut index = 0u32;
    while index < (e.mem.u32(this.addr() + FIELD_20)) {
        let item_address = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let item = e.mem.u32(item_address);
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(item), 0u32)
        );
        index = index.wrapping_add(1);
    }
}

// Typed from 00590bc0
pub fn bgs_message_save(e: &mut Engine, this: Ptr) {
    const FIELD_24: u32 = 0x24;
    const FIELD_18: u32 = 0x18;
    const CHUNK_INAM: u32 = 0x4d41_4e49;
    const FIELD_38: u32 = 0x38;
    const CHUNK_DNAM: u32 = 0x4d41_4e44;
    const FIELD_3C: u32 = 0x3c;
    const CHUNK_TNAM: u32 = 0x4d41_4e54;
    const CHUNK_ITXT: u32 = 0x5458_5449;
    const STEP: u32 = 8;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_2cb0,
        crate::forms::operations::tes_description_save(e, crate::word_as(base + FIELD_24))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(e, crate::word_as(base + FIELD_18))
    );
    let icon_id = if engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x0055_b980,
        crate::ai_queries::queries::word_at_2c(e, crate::word_as(this))
    ) != 0
    {
        let icon = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, icon)
        )
    } else {
        0u32
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5910,
        crate::forms::tesform::add_chunk_word(
            e,
            crate::word_as(CHUNK_INAM),
            crate::word_as(icon_id)
        )
    );
    let flags = e.mem.u32(base + FIELD_38);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5910,
        crate::forms::tesform::add_chunk_word(e, crate::word_as(CHUNK_DNAM), crate::word_as(flags))
    );
    if engine_core::typed_call!(crate::forms::FAMILY, 0x0059_0d00, crate::forms::fallout_shared::message_flag_0(e, crate::word_as(this)); registers this).u8() == 0 {
        let display_time = e.mem.u32(base + FIELD_3C);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_5910, crate::forms::tesform::add_chunk_word(e, crate::word_as(CHUNK_TNAM), crate::word_as(display_time)));
    }
    let mut node = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_6aa0,
        crate::dispatch::refs::position(e, crate::word_as(this))
    )
    .addr();
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let button = e.mem.u32(slot);
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, button)
        )) != 0
        {
            let text = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, button)
            );
            let size = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(text))
            )
            .wrapping_add(1);
            let text = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, button)
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_56f0,
                crate::forms::tesform::add_chunk_array(
                    e,
                    crate::word_as(CHUNK_ITXT),
                    crate::word_as(text),
                    crate::word_as(size)
                )
            );
        } else {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5910,
                crate::forms::tesform::add_chunk_word(e, crate::word_as(CHUNK_ITXT), 0u32)
            );
        }
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0068_0910,
            crate::scripts::condition::condition_save(e, crate::word_as(button.wrapping_add(STEP)))
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 0059ba80
pub fn tes_caravan_deck_invoke_offset(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const RECORD: u32 = 0x4452_4143;
    const FIELD_28: u32 = 0x28;
    const ARGUMENT: u32 = 4;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(e, crate::word_as(base + FIELD_18))
    );
    let mut node = crate::forms::unplaced_a_005::read_word_24(e, this);
    while node != 0 {
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if e.mem.u32(item) == 0 {
            break;
        }
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let card = e.mem.u32(item);
        let word = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, card)
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5910,
            crate::forms::tesform::add_chunk_word(e, crate::word_as(RECORD), crate::word_as(word))
        );
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_3210,
            crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(base + FIELD_28))
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5e20,
        crate::forms::tesform::save_data_chunk(
            e,
            crate::word_as(this),
            crate::word_as(base + FIELD_28),
            crate::word_as(ARGUMENT)
        )
    );
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_3210,
            crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(base + FIELD_28))
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 005a6c70
pub fn tesloadscreen_invoke_list_append(e: &mut Engine, this: Ptr, other: u32) {
    const LOCATIONS_OFFSET: u32 = 0x2c;
    let source = component_as_load_screen(e, other);
    if source == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005a_6e50,
        crate::forms::record_values::tesloadscreen_invoke_operator_delete(e, crate::word_as(this)); inline);
    let mut node = source.wrapping_add(LOCATIONS_OFFSET);
    let mut target = this.addr() + LOCATIONS_OFFSET;
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5820,
            crate::ai::actor_state::list_append(e, crate::word_as(target), crate::word_as(item))
        );
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, target)
        )) != 0
        {
            target = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, target)
            );
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    let word = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_7dc0,
        crate::ai::records::low_process_set_item_being_used(
            e,
            crate::word_as(this),
            crate::word_as(word)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(source))
    );
}

// Typed from 005a6d30
pub fn tesloadscreen_test_list_count(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const LOCATIONS_OFFSET: u32 = 0x2c;
    let source = component_as_load_screen(e, other);
    if source == 0 {
        return true;
    }
    let mut node = source.wrapping_add(LOCATIONS_OFFSET);
    let mine = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(
            e,
            crate::word_as(this.addr().wrapping_add(LOCATIONS_OFFSET))
        )
    ))
    .u32();
    if mine
        != engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(node))
        ))
        .u32()
    {
        return true;
    }
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if ((e
            .call(
                0x005f_65d0,
                &args![this.addr().wrapping_add(LOCATIONS_OFFSET), item],
            )
            .u32())
        .to_le_bytes()[0])
            == 0
        {
            return true;
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    if (engine_core::typed_call!(crate::forms::FAMILY, 0x0048_5270, crate::forms::tesform::compare_all_components(e, crate::word_as(this), crate::word_as(source)); registers this, source)
        .u32()
        .to_le_bytes()[0])
        != 0
    {
        return true;
    }
    let mine = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(this))
    );
    mine != engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(source))
    )
}

// Typed from 005a6e50
pub fn tesloadscreen_invoke_operator_delete(e: &mut Engine, this: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    let mut node = this.addr().wrapping_add(FIELD_2C);
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let item_slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let item = e.mem.u32(item_slot);
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(item))
        );
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(this.addr().wrapping_add(FIELD_2C)))
    );
}

// Typed from 005e3570
pub fn tessound_query_sound_list(e: &mut Engine, name: u32) -> u32 {
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    const STEP: u32 = 0x30;
    if name == 0 {
        return 0;
    }
    let handler = e.mem.u32(DATA_HANDLER);
    let mut node = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_c650,
        crate::cell_refs::tes_p2::fn_0045c650(e, crate::word_as(handler))
    )
    .addr();
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let at = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let sound = e.mem.u32(at);
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(
                e,
                crate::word_as(sound.wrapping_add(STEP))
            )
        ) != 0
        {
            let text = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(
                    e,
                    crate::word_as(sound.wrapping_add(STEP))
                )
            );
            if e.call(0x0040_4dc0, &args![text, name]).u32() == 0 {
                return sound;
            }
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    0
}

// Typed from 005e8c00
pub fn bgs_note_copy_from_form(e: &mut Engine, this: Ptr, source: u32) {
    const CAST_SOURCE_TYPE: u32 = 0x0118_3028;
    const TYPE_NOTE: u32 = 0x0118_640c;
    const CASE: i32 = 2;
    const CASE_2: i32 = 3;
    const FIELD_74: u32 = 0x74;
    const B_HAS_BEEN_READ: u32 = 0x7d;
    let cast = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(source),
            0u32,
            crate::word_as(CAST_SOURCE_TYPE),
            crate::word_as(TYPE_NOTE),
            0u32
        )
    );
    if cast == 0 {
        return;
    }
    let other = Ptr::<()>::new(cast);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(source))
    );
    let note_type = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_8d40,
        crate::forms::methods::bgsnote_address_of_c_type(e, crate::word_as(other))
    );
    e.inline_helper().call(
        0x005e_8f90,
        &args![this, u32::from_ne_bytes(note_type.to_ne_bytes())],
    );
    let speaker = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_92a0,
        crate::forms::operations::bgs_note_get_note_speaker(e, crate::word_as(other))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_92d0,
        crate::forms::operations::bgsnote_update_limit_2(
            e,
            crate::word_as(this),
            crate::word_as(speaker)
        )
    );
    match engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_8d40,
        crate::forms::methods::bgsnote_address_of_c_type(e, crate::word_as(this))
    ) {
        0 => {
            let data = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005e_9100,
                crate::forms::components::bgsnote_query(e, crate::word_as(other))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005e_9130,
                crate::forms::operations::bgsnote_update_p_note_data(
                    e,
                    crate::word_as(this),
                    crate::word_as(data)
                )
            );
        }
        1 => {
            let data = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005e_91d0,
                crate::forms::components::bgsnote_query_2(e, crate::word_as(other))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005e_9200,
                crate::forms::operations::bgsnote_invoke_p_note_data(
                    e,
                    crate::word_as(this),
                    crate::word_as(data)
                )
            );
        }
        CASE => {
            let data = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005e_9160,
                crate::forms::components::bgsnote_query_argument(e, crate::word_as(other))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005e_9190,
                crate::forms::operations::bgsnote_invoke_limit(
                    e,
                    crate::word_as(this),
                    crate::word_as(data)
                )
            );
        }
        CASE_2 => {
            let data = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005e_9240,
                crate::forms::components::bgsnote_query_argument_2(e, crate::word_as(other))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005e_9270,
                crate::forms::operations::bgsnote_update_limit(
                    e,
                    crate::word_as(this),
                    crate::word_as(data)
                )
            );
        }
        _ => {}
    };
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(this.addr() + FIELD_74))
    );
    let mut node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_adc0,
        crate::forms::bgs_explosion::data_block(e, crate::word_as(other))
    )
    .addr();
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        crate::forms::unplaced_a_005::prepend(e, this.addr() + FIELD_74, item);
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    let read = e.mem.u8(other.byte_add(B_HAS_BEEN_READ).addr());
    e.mem.set_u8(this.byte_add(B_HAS_BEEN_READ).addr(), read);
}

// Typed from 005eaca0
pub fn bgsperk_invoke_offset(e: &mut Engine, this: Ptr) {
    const FIELD_48: u32 = 0x48;
    const SLOT: u32 = 0xc;
    const FIELD_40: u32 = 0x40;
    let mut node = this.addr().wrapping_add(FIELD_48);
    while node != 0 {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let entry = e.mem.u32(slot);
        if entry != 0 {
            e.vcall(entry, SLOT, &args![1u32]);
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(this.addr().wrapping_add(FIELD_48)))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0068_0fe0,
        crate::forms::conditions::clear(e, crate::word_as(this.addr() + FIELD_40))
    );
}

// Typed from 005ead20
pub fn bgsperk_invoke_tes_form_mark(e: &mut Engine, this: Ptr) {
    const FIELD_40: u32 = 0x40;
    const FIELD_48: u32 = 0x48;
    const SLOT: u32 = 0x18;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0068_0a20,
        crate::scripts::condition::condition_init_item(
            e,
            crate::word_as(this.addr() + FIELD_40),
            crate::word_as(this)
        )
    );
    let mut node = this.addr().wrapping_add(FIELD_48);
    while node != 0 {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let entry = e.mem.u32(slot);
        if entry != 0 {
            e.vcall(entry, SLOT, &args![this]);
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 005eb0e0
pub fn bgs_perk_save(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const FIELD_24: u32 = 0x24;
    const FIELD_2C: u32 = 0x2c;
    const CHUNK_ICON: u32 = 0x4e4f_4349;
    const FIELD_40: u32 = 0x40;
    const CHUNK_DATA: u32 = 0x4154_4144;
    const FIELD_38: u32 = 0x38;
    const ARGUMENT: u32 = 5;
    const FIELD_48: u32 = 0x48;
    const SLOT: u32 = 0x28;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(e, crate::word_as(base + FIELD_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_2cb0,
        crate::forms::operations::tes_description_save(e, crate::word_as(base + FIELD_24))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e370,
        crate::forms::methods::tes_texture_save(
            e,
            crate::word_as(base + FIELD_2C),
            crate::word_as(CHUNK_ICON)
        )
    );
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0068_0910,
        crate::scripts::condition::condition_save(e, crate::word_as(base + FIELD_40))
    );
    component_save_swapped_block(e, CHUNK_DATA, base + FIELD_38, ARGUMENT);
    let mut node = base.wrapping_add(FIELD_48);
    while node != 0 {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let entry = e.mem.u32(slot);
        if entry != 0 {
            e.vcall(entry, SLOT, &args![]);
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 005eb1b0
pub fn bgsperk_clear(e: &mut Engine, this: Ptr, other: Ptr) {
    const SLOT: u32 = 0x18;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_PERK: u32 = 0x0118_61dc;
    const FIELD_38: u32 = 0x38;
    const ARGUMENT: u32 = 5;
    const FIELD_40: u32 = 0x40;
    const FIELD_48: u32 = 0x48;
    const SLOT_2: u32 = 0x1c;
    const FRAME_BYTES: u32 = 4;
    let base = this.addr();
    e.vcall(base, SLOT, &args![]);
    let source = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_PERK),
            0u32
        )
    );
    if source == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(base + FIELD_38),
            crate::word_as(source + FIELD_38),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(other))
    );
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0068_0a70,
        crate::scripts::condition::condition_list_copy(
            e,
            crate::word_as(base + FIELD_40),
            crate::word_as(source + FIELD_40),
            0u32
        )
    );
    let mut node = source.wrapping_add(FIELD_48);
    while node != 0 {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let entry = e.mem.u32(slot);
        if entry != 0 {
            let copy = e.vcall(entry, SLOT_2, &args![]).u32();
            e.with_stack(FRAME_BYTES, |e, copy_at| {
                e.mem.set_u32(copy_at.addr(), copy);
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5820,
                    crate::ai::actor_state::list_append(
                        e,
                        crate::word_as(base.wrapping_add(FIELD_48)),
                        crate::word_as(copy_at)
                    )
                );
            });
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 005eb800
pub fn bgsperk_invoke_player_count_5_a4910(e: &mut Engine, this: Ptr, actor: u32, flag: u8) {
    const FIELD_48: u32 = 0x48;
    const SLOT: u32 = 0x34;
    const PLAYER: u32 = 0x011d_ea3c;
    const SLOT_2: u32 = 0x10;
    const LIMIT: u32 = 2;
    let mut node = this.addr().wrapping_add(FIELD_48);
    while node != 0 {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let entry = e.mem.u32(slot);
        if entry != 0 {
            if flag == 0 {
                e.vcall(entry, SLOT, &args![actor, u32::from(flag)]);
            } else {
                let player = e.mem.u32(PLAYER);
                if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::scripts::FAMILY,
                    0x005a_4910,
                    crate::scripts::conditions_p2b::fn_005a4910(e, crate::word_as(player))
                ))
                .i32()
                    > 0
                {
                    let player = e.mem.u32(PLAYER);
                    let mut item_node = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x005e_b7e0,
                        crate::forms::fields::bgsperk_member_address_at_5fc(
                            e,
                            crate::word_as(Ptr::<()>::new(player))
                        )
                    );
                    while item_node != 0 {
                        let item_slot = engine_core::typed_call!(
                            engine_core::typed::leaf::FAMILY,
                            0x0068_15c0,
                            engine_core::typed::leaf::same_word(e, item_node)
                        );
                        let item = e.mem.u32(item_slot);
                        if e.vcall(entry, SLOT_2, &args![]).u32() == LIMIT {
                            let player = e.mem.u32(PLAYER);
                            e.vcall(entry, SLOT, &args![player, u32::from(flag)]);
                        } else {
                            e.vcall(entry, SLOT, &args![item, u32::from(flag)]);
                        }
                        item_node = engine_core::typed_call!(
                            engine_core::typed::leaf::FAMILY,
                            0x0072_6070,
                            engine_core::typed::leaf::word_at_4(e, item_node)
                        );
                    }
                }
            }
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 005eb980
pub fn bgsperk_invoke_entry_rank(e: &mut Engine, this: Ptr, actor: u32, rank: u8, flag: u8) {
    const FIELD_48: u32 = 0x48;
    const FIELD_1: u32 = 1;
    const SLOT: u32 = 0x10;
    const LIMIT: u32 = 2;
    const SLOT_2: u32 = 0x30;
    let mut node = this.addr().wrapping_add(FIELD_48);
    while node != 0 {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let entry = e.mem.u32(slot);
        if entry != 0 {
            let entry_rank = u32::from(engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004f_1540,
                crate::dispatch::refs::extra_kind(e, crate::word_as(entry))
            ));
            if ((entry_rank + FIELD_1) == u32::from(rank))
                && (e.vcall(entry, SLOT, &args![]).u32() == LIMIT)
            {
                e.vcall(entry, SLOT_2, &args![actor, u32::from(flag)]);
            }
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 005ec210
pub fn bgsquestobjective_update_target_list(e: &mut Engine, this: Ptr, quest: u32) {
    const B_INITIALIZED: u32 = 0x1c;
    const P_OWNER_QUEST: u32 = 0x10;
    if e.mem.u8(this.byte_add(B_INITIALIZED).addr()) != 0 {
        return;
    }
    e.mem.set_u32(this.byte_add(P_OWNER_QUEST).addr(), quest);
    let mut node = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x007d_6bb0,
        crate::scene::frame::member_at_14(e, crate::word_as(this))
    )
    .addr();
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let target = e.mem.u32(slot);
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0061_0040,
            crate::scripts::quest_records::quest_target_init_item(
                e,
                crate::word_as(target),
                crate::word_as(quest)
            )
        );
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    e.mem.set_u8(this.byte_add(B_INITIALIZED).addr(), 1);
}

// Typed from 005ec280
pub fn bgs_quest_objective_save(e: &mut Engine, this: Ptr) {
    const CHUNK_QOBJ: u32 = 0x4a42_4f51;
    const CHUNK_NNAM: u32 = 0x4d41_4e4e;
    let index = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5910,
        crate::forms::tesform::add_chunk_word(e, crate::word_as(CHUNK_QOBJ), crate::word_as(index))
    );
    let length = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_c310,
        crate::forms::lifecycle::bgsquestobjective_query_string_length(e, crate::word_as(this))
    );
    let text = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_c330,
        crate::forms::methods::bgsquestobjective_get_c_display_text(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_56f0,
        crate::forms::tesform::add_chunk_array(
            e,
            crate::word_as(CHUNK_NNAM),
            crate::word_as(text),
            crate::word_as(length.wrapping_add(1))
        )
    );
    let mut node = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x007d_6bb0,
        crate::scene::frame::member_at_14(e, crate::word_as(this))
    )
    .addr();
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let target = e.mem.u32(slot);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(target))
        );
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 005ec500
pub fn tes_condition_update_frame_bytes(e: &mut Engine, this: Ptr, targets: u32) {
    const FRAME_BYTES: u32 = 4;
    const PLAYER: u32 = 0x011d_ea3c;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, this)
    )) != 1
    {
        return;
    }
    let mut node = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x007d_6bb0,
        crate::scene::frame::member_at_14(e, crate::word_as(this))
    )
    .addr();
    e.with_stack(FRAME_BYTES, |e, target_slot| loop {
        if node == 0 {
            break;
        }
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let target = e.mem.u32(slot);
        e.mem.set_u32(target_slot.addr(), target);
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
        let reference = engine_core::typed_call!(crate::scripts::FAMILY, 0x0061_01b0, crate::scripts::quest_records::quest_target_get_reference(e, crate::word_as(target), 0u8); words target, 0u32).addr();
        let condition = engine_core::typed_call!(engine_core::typed::shared::FAMILY, 0x0071_7e50, engine_core::typed::shared::address_plus_4(e, target));
        if engine_core::typed_call!(crate::scripts::FAMILY, 0x0068_0c30, crate::scripts::condition::condition_is_true(e, crate::word_as(condition), crate::word_as(reference), 0u32))
        {
            let flag = engine_core::typed_call!(crate::scripts::FAMILY, 0x0061_0190, crate::scripts::quest_records::quest_target_flag_bit_0(e, crate::word_as(target)); registers target).u8();
            let second = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0046_0140, crate::dispatch::refs::at_10(e, crate::word_as(target))).addr();
            let reference = engine_core::typed_call!(crate::scripts::FAMILY, 0x0061_01b0, crate::scripts::quest_records::quest_target_get_reference(e, crate::word_as(target), 1u8); words target, 1u32).addr();
            let player = e.mem.u32(PLAYER);
            engine_core::typed_call!(crate::ai::FAMILY, 0x0095_2d60, crate::ai::process_tasks::player_character_build_path_to_target(e, crate::word_as(player), crate::word_as(reference), crate::word_as(second), crate::word_as(u32::from(flag))));
            engine_core::typed_call!(crate::ai::FAMILY, 0x0090_5820, crate::ai::actor_state::list_append(e, crate::word_as(targets), crate::word_as(target_slot)));
        }
    });
}

// Typed from 005f65d0
/// Whether the list `this` holds the word at `wanted`.
pub fn list_contains(e: &mut Engine, this: Ptr, wanted: Ptr) -> bool {
    const FIELD_4: u32 = 4;
    let mut node = this.addr();
    while (node != 0) && e.mem.u32(node) != e.mem.u32(wanted.addr()) {
        node = e.mem.u32(node + FIELD_4);
    }
    node != 0
}

/// Whether `list` holds the word `value`, whose address the game passes (`005f65d0`).
pub(crate) fn list_contains_value(e: &mut Engine, list: u32, value: u32) -> bool {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_65d0,
            list_contains(e, crate::word_as(list), crate::word_as(slot))
        ))
        .bool()
    })
}

// Typed from 005fbdd0
pub fn tescreature_update_offset(e: &mut Engine, this: Ptr, biped: u32) {
    const FIELD_150: u32 = 0x150;
    const FIELD_64: u32 = 0x64;
    const FIELD_4: u32 = 4;
    const LIMIT: u32 = 0x28;
    let base = this.addr();
    if (e.mem.u8(base + FIELD_150) != 0) || (biped == 0) {
        return;
    }
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, base + FIELD_64)
    );
    while node != 0 {
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let entry = e.mem.u32(item);
        let mut removed = false;
        if entry != 0 {
            let form = e.mem.u32(entry + FIELD_4);
            if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32() == LIMIT {
                let weapon = e.mem.u32(entry + FIELD_4);
                if engine_core::typed_call!(crate::forms::FAMILY, 0x0046_e8c0, crate::forms::fields::tesdatahandler_test_bit_5_at_100(e, crate::word_as(weapon))) {
                    let value = engine_core::typed_call!(crate::forms::FAMILY, 0x0052_2c00, crate::forms::unplaced_a_005::weapons::holder_at_35c_if_flagged(e, crate::word_as(weapon)));
                    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x004a_ae30, crate::dispatch::forward::bipedanim_forward_find_object_by_name(e, crate::word_as(biped), crate::word_as(value))).addr() == 0 {
                        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_1790, crate::forms::actor_inventory::remove_item(e, crate::word_as(base + FIELD_64), crate::word_as(entry)); registers base + FIELD_64, entry);
                        node = engine_core::typed_call!(engine_core::typed::shared::FAMILY, 0x0071_7e50, engine_core::typed::shared::address_plus_4(e, base + FIELD_64));
                        removed = true;
                    }
                }
            }
        }
        if !removed {
            node = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, node)
            );
        }
    }
    e.mem.set_u8(base + FIELD_150, 1);
}

// Typed from 005fd460
pub fn tesfaction_update_rank_list(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x1c;
    const FRAME_BYTES: u32 = 4;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let rank = if block != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_cf10,
            crate::forms::lifecycle::construct_15(e, crate::word_as(block))
        )
        .addr()
    } else {
        0u32
    };
    let mut count = 0u32;
    let mut node = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x005a_8080,
        crate::multibound::getters::address_3c(e, crate::word_as(this))
    );
    let mut last = 0u32;
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        count = count.wrapping_add(1);
        last = node;
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    e.with_stack(FRAME_BYTES, |e, rank_at| {
        e.mem.set_u32(rank_at.addr(), rank);
        if last != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5820,
                crate::ai::actor_state::list_append(
                    e,
                    crate::word_as(last),
                    crate::word_as(rank_at)
                )
            );
        } else {
            let list = engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x005a_8080,
                crate::multibound::getters::address_3c(e, crate::word_as(this))
            );
            crate::forms::unplaced_a_005::prepend(e, list, rank_at);
        }
    });
    count
}

// Typed from 005fea50
pub fn anam_update_save_form_start(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const CHUNK_MODL: u32 = 0x4c44_4f4d;
    const CHUNK_MODT: u32 = 0x5444_4f4d;
    const FRAME_BYTES: u32 = 8;
    const ARGUMENT: u32 = 8;
    const FIELD_4: u32 = 4;
    const CHUNK_ANAM: u32 = 0x4d41_4e41;
    const FIELD_38: u32 = 0x38;
    let at = this.addr();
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
            crate::word_as(at + FIELD_18),
            crate::word_as(CHUNK_MODL),
            crate::word_as(CHUNK_MODT)
        )
    );
    let conditions = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_6aa0,
        crate::dispatch::refs::position(e, crate::word_as(this))
    )
    .addr();
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0068_0910,
        crate::scripts::condition::condition_save(e, crate::word_as(conditions))
    );
    e.with_stack(FRAME_BYTES, |e, pair| {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(pair),
                crate::word_as(0u32),
                crate::word_as(ARGUMENT)
            )
        );
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0080_41a0,
            crate::ai::actor_frame::generic_location(e, crate::word_as(this))
        ) != 0
        {
            let parent = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0080_41a0,
                crate::ai::actor_frame::generic_location(e, crate::word_as(this))
            );
            let id = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, parent)
            );
            e.mem.set_u32(pair.addr(), id);
        }
        if u8::from(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_0d80,
            engine_core::typed::leaf::form_flag_20(e, this)
        )) == 0
        {
            let mut previous = engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x0067_33e0,
                crate::multibound::getters::word_at_48(e, crate::word_as(this))
            );
            while (previous != 0)
                && (u8::from(engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0044_0d80,
                    engine_core::typed::leaf::form_flag_20(e, previous)
                )) != 0)
            {
                previous = engine_core::typed_call!(
                    crate::multibound::FAMILY,
                    0x0067_33e0,
                    crate::multibound::getters::word_at_48(e, crate::word_as(previous))
                );
            }
            if previous != 0 {
                let id = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0084_e3a0,
                    engine_core::typed::leaf::word_at_c(e, previous)
                );
                e.mem.set_u32(pair.addr() + FIELD_4, id);
            }
        }
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        ) != 0
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_2230,
                crate::forms::lifecycle::tesdatahandler_invoke_swap_word(e, crate::word_as(pair))
            );
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5990,
            crate::forms::tesform::add_chunk_data(
                e,
                crate::word_as(CHUNK_ANAM),
                crate::word_as(pair),
                crate::word_as(ARGUMENT)
            )
        );
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        ) != 0
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_2230,
                crate::forms::lifecycle::tesdatahandler_invoke_swap_word(e, crate::word_as(pair))
            );
        }
    });
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0
    {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x005f_ea20,
            crate::dispatch::forward::tesidleform_forward_to_member_swap_short(
                e,
                crate::word_as(Ptr::<()>::new(at + FIELD_38))
            )
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5e20,
        crate::forms::tesform::save_data_chunk(
            e,
            crate::word_as(this),
            crate::word_as(at + FIELD_38),
            crate::word_as(ARGUMENT)
        )
    );
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0
    {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x005f_ea20,
            crate::dispatch::forward::tesidleform_forward_to_member_swap_short(
                e,
                crate::word_as(Ptr::<()>::new(at + FIELD_38))
            )
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 005ff610
pub fn ni_form_array_invoke_loose_idle_array(e: &mut Engine, this: Ptr) {
    const IDLE_MANAGER: u32 = 0x011c_b6a0;
    let idle = this.addr();
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_f200,
        crate::forms::records::tes_idle_form_c_anim_data_bit_6_set(e, crate::word_as(idle))
    ) {
        let manager = e.mem.u32(IDLE_MANAGER);
        let array = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_0690,
            crate::forms::idle_manager::loose_idle_array_of_model(
                e,
                crate::word_as(manager),
                crate::word_as(idle)
            )
        );
        let index = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_6100,
            crate::cell_refs::niformarray::ni_form_array_get_index_for_form(
                e,
                crate::word_as(array),
                crate::word_as(idle)
            )
        );
        if index != (-1) {
            component_remove_at(e, array, u32::from_ne_bytes(index.to_ne_bytes()));
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_f220,
            crate::forms::methods::tesidleform_set_c_anim_data(e, crate::word_as(idle), 0u32)
        );
        return;
    }
    let array = if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0080_41a0,
        crate::ai::actor_frame::generic_location(e, crate::word_as(idle))
    ) != 0
    {
        let parent = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0080_41a0,
            crate::ai::actor_frame::generic_location(e, crate::word_as(idle))
        );
        engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(parent))
        )
    } else {
        let manager = e.mem.u32(IDLE_MANAGER);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_05c0,
            crate::forms::idle_manager::root_idle_array_of_model(
                e,
                crate::word_as(manager),
                crate::word_as(idle)
            )
        )
    };
    if array == 0 {
        return;
    }
    let index = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_6100,
        crate::cell_refs::niformarray::ni_form_array_get_index_for_form(
            e,
            crate::word_as(array),
            crate::word_as(idle)
        )
    );
    if index == (-1) {
        return;
    }
    component_remove_at(e, array, u32::from_ne_bytes(index.to_ne_bytes()));
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_8040,
        crate::ai::records::low_process_set_generic_location(
            e,
            crate::word_as(idle),
            engine_core::Ptr::new(0)
        )
    );
    let slot = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0087_7a30,
        engine_core::typed::leaf::array_element(e, array, u32::from_ne_bytes(index.to_ne_bytes()))
    );
    let next = e.mem.u32(slot);
    if next == 0 {
        return;
    }
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(next))
    ) {
        let previous = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0067_33e0,
            crate::multibound::getters::word_at_48(e, crate::word_as(idle))
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0067_3400,
            crate::ai::fields::low_process_set_second_generic_location(
                e,
                crate::word_as(next),
                crate::word_as(previous)
            )
        );
    } else {
        let previous = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0067_33e0,
            crate::multibound::getters::word_at_48(e, crate::word_as(idle))
        );
        let id = if previous != 0 {
            engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, previous)
            )
        } else {
            0u32
        };
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0067_3400,
            crate::ai::fields::low_process_set_second_generic_location(
                e,
                crate::word_as(next),
                crate::word_as(id)
            )
        );
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0067_3400,
        crate::ai::fields::low_process_set_second_generic_location(
            e,
            crate::word_as(idle),
            engine_core::Ptr::new(0)
        )
    );
}

// Typed from 00603790
pub fn tesnpc_update_npc_get_head_parts(e: &mut Engine, this: Ptr, source: Ptr) {
    const P_HAIR: u32 = 0x1b8;
    const F_HAIR_LENGTH: u32 = 0x1bc;
    const P_EYE_COLOR: u32 = 0x1c0;
    const I_HAIR_COLOR: u32 = 0x1d8;
    const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
    let own_parts = engine_core::typed_call!(crate::forms::FAMILY, 0x0060_2170, crate::forms::unplaced_a_006::member_at_1dc(e, crate::word_as(this)); registers this).u32();
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(own_parts))
    );
    let hair = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_3b50,
        crate::forms::components::tesnpc_query_get_sex(e, crate::word_as(source))
    ))
    .ptr::<()>();
    e.mem.set_u32(this.byte_add(P_HAIR).addr(), hair.addr());
    let hair_length = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_2130,
        crate::forms::records::get_tesnpc_f_hair_length(e, crate::word_as(source))
    );
    e.mem
        .set_f32(this.byte_add(F_HAIR_LENGTH).addr(), hair_length);
    let eyes = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0060_2150,
        crate::ai::actor_frame::process_animation(e, crate::word_as(source))
    ))
    .ptr::<()>();
    e.mem
        .set_u32(this.byte_add(P_EYE_COLOR).addr(), eyes.addr());
    let hair_color = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_69d0,
        crate::extra_data::records::word_1d8(e, crate::word_as(source))
    );
    e.mem
        .set_u32(this.byte_add(I_HAIR_COLOR).addr(), hair_color);
    let mut node = engine_core::typed_call!(crate::forms::FAMILY, 0x0060_2170, crate::forms::unplaced_a_006::member_at_1dc(e, crate::word_as(source)); registers source).u32();
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let own_parts = engine_core::typed_call!(crate::forms::FAMILY, 0x0060_2170, crate::forms::unplaced_a_006::member_at_1dc(e, crate::word_as(this)); registers this).u32();
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5820,
            crate::ai::actor_state::list_append(e, crate::word_as(own_parts), crate::word_as(item))
        );
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    let source_coord = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_1800,
        crate::forms::methods::race_face_offset_coord_get_p_alternate_face_offset_coord(
            e,
            crate::word_as(source)
        )
    )
    .addr();
    let own_coord = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_1800,
        crate::forms::methods::race_face_offset_coord_get_p_alternate_face_offset_coord(
            e,
            crate::word_as(this)
        )
    )
    .addr();
    engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_29a0, crate::facegen::coords::copy_coordinates(e, crate::word_as(source_coord), crate::word_as(own_coord), 0u8, 0u8); words source_coord, own_coord, 0u32, 0u32);
    let player = e.mem.u32(PLAYER_SINGLETON);
    if (player == 0)
        || this.addr()
            != (engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x007a_f430,
                engine_core::typed::leaf::word_at_20(e, player)
            ))
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004c_0cd0,
            crate::forms::fields::inventorychanges_write_u32_at_1f0(
                e,
                crate::word_as(this),
                crate::word_as(source)
            )
        );
    }
}

// Typed from 00605d40
pub fn tesnpc_get_record(e: &mut Engine, index: u32) -> u32 {
    const RECORD: u32 = 0x0119_9fc4;
    const STRIDE: u32 = 4;
    e.mem.u32(RECORD.wrapping_add(index.wrapping_mul(STRIDE)))
}

// Typed from 0060be50
pub fn tesnpc_initialize_step(e: &mut Engine, first: u32, last: u32, value: u32) {
    const STEP: u32 = 4;
    let mut pointer = first;
    while pointer != last {
        let bits = x87_quiet_bits(e.mem.u32(value));
        e.mem.set_u32(pointer, bits);
        pointer = pointer.wrapping_add(STEP);
    }
}

// Typed from 0060db40
pub fn query_stage_list(e: &mut Engine, this: Ptr, index: u8) -> u32 {
    let mut node = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    while node != 0 {
        let stage = component_list_item(e, node);
        if (stage != 0)
            && (engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0093_73f0,
                crate::ai::movement::byte_at_0(e, crate::word_as(stage))
            ) == index)
        {
            return stage;
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    0
}

// Typed from 0060f1a0
pub fn query_stage_list_2(e: &mut Engine, this: Ptr, item: u32) -> u8 {
    let mut node = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    while node != 0 {
        if u8::from(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )) != 0
        {
            break;
        }
        let stage = component_list_item(e, node);
        let index = u32::from(engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_c980,
            crate::scripts::fields::tesscriptfunctions_read_u8_at_64(e, crate::word_as(item))
        ));
        if engine_core::typed_call!(crate::scripts::FAMILY, 0x0060_f2c0, crate::scripts::quest_records::stage_find_item(e, crate::word_as(stage), crate::word_as(index)); words stage, index)
            == item
        {
            return engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0093_73f0,
                crate::ai::movement::byte_at_0(e, crate::word_as(stage))
            );
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    0
}

// Typed from 0061a2d0
pub fn tes_topic_get_topic(e: &mut Engine, kind: u32, index: i32) -> Ptr {
    const TOPIC_COUNTS: u32 = 0x0119_a41c;
    const STRIDE: u32 = 4;
    const TOPIC_ARRAYS: u32 = 0x0119_a43c;
    const TOPIC_ENTRY_SIZE: u32 = 0xc;
    if index < 0 {
        return Ptr::<()>::NULL;
    }
    let count = e
        .mem
        .i32(TOPIC_COUNTS.wrapping_add(kind.wrapping_mul(STRIDE)));
    if index >= count {
        return Ptr::<()>::NULL;
    }
    let array = e
        .mem
        .u32(TOPIC_ARRAYS.wrapping_add(kind.wrapping_mul(STRIDE)));
    Ptr::<()>::new(
        e.mem.u32(
            ((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(TOPIC_ENTRY_SIZE))
                .wrapping_add(array),
        ),
    )
}

// Typed from 0061b320
pub fn tes_topic_create_dialogue_item(
    e: &mut Engine,
    this: Ptr,
    speaker: u32,
    target: u32,
    about: u32,
    exclude: u32,
    run_result: u8,
) -> u32 {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x1c;
    let info = e.with_stack(FRAME_BYTES, |e, said| {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0061_a790, crate::forms::components::testopic_get_matching_info(e, crate::word_as(this), crate::word_as(said), crate::word_as(speaker), crate::word_as(target), crate::word_as(1u8), crate::word_as(about), crate::word_as(exclude)); words this, said, speaker, target, 1u8, about, exclude)
    });
    if info == 0 {
        return 0;
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let item = if block != 0 {
        let word = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0067_33e0,
            crate::multibound::getters::word_at_48(e, crate::word_as(info))
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_c520,
            crate::interface::dialogue_item::dialogue_item_constructor(
                e,
                crate::word_as(block),
                crate::word_as(word),
                crate::word_as(this),
                crate::word_as(info),
                crate::word_as(speaker)
            )
        )
        .addr()
    } else {
        0u32
    };
    if ((run_result != 0) && (item != 0))
        && ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, item)
        )) != 0)
    {
        let current = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, item)
        );
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_9200,
            crate::cell_refs::fields::tesobjectrefr_test_bit_3_at_25(e, crate::word_as(current))
        ) {
            let current = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, item)
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0061_f170,
                crate::forms::topic_info::run_result(
                    e,
                    crate::word_as(current),
                    crate::word_as(0u32),
                    crate::word_as(speaker)
                )
            );
            let current = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, item)
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0061_f150,
                crate::forms::lifecycle::tes_topic_info_add_topic_list(e, crate::word_as(current))
            );
        }
    }
    item
}

// Typed from 00857950
pub fn tessaveloadgame_invoke_file_delete(e: &mut Engine, this: Ptr, file: Ptr, name: Ptr) {
    const ARGUMENT_4: u32 = 3;
    const SLOT: u32 = 0x18;
    const ARGUMENT_3: u32 = 3;
    if file.is_null() {
        return;
    }
    let mut stream = engine_core::typed_call!(super::FAMILY,0x0085_7370,super::save_files::open_save(e,this,file,name,ARGUMENT_4);inline);
    if stream.is_null() {
        stream = file;
    }
    let path = e.vcall(stream.addr(), SLOT, &args![]).u32();
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00af_f0b0,
        crate::archives::search_paths::system_file_delete(e, crate::word_as(path))
    );
    e.inline_helper()
        .call(0x0085_78b0, &engine_core::args![this, stream, ARGUMENT_3]);
}

// Typed from 00863a60
pub fn tessaveloadgame_initialize_slot(e: &mut Engine, this: Ptr, key: u8, value: u32) {
    const SLOT: u32 = 4;
    const M_PPK_HASH_TABLE: u32 = 8;
    const STRIDE: u32 = 4;
    const FIELD_4: u32 = 4;
    const SLOT_2: u32 = 8;
    const FIELD_8: u32 = 8;
    const SLOT_3: u32 = 0x14;
    const SLOT_4: u32 = 0xc;
    const M_UI_COUNT: u32 = 0xc;
    let index = e.vcall(this.addr(), SLOT, &args![u32::from(key)]).u32();
    let table = e.mem.u32(this.byte_add(M_PPK_HASH_TABLE).addr());
    let mut item = e.mem.u32(table.wrapping_add(index.wrapping_mul(STRIDE)));
    while item != 0 {
        let item_key = u32::from(e.mem.u8(item + FIELD_4));
        let equal = e
            .vcall(this.addr(), SLOT_2, &args![u32::from(key), item_key])
            .bool();
        if equal {
            e.mem.set_u32(item + FIELD_8, value);
            return;
        }
        item = e.mem.u32(item);
    }
    let item = e.vcall(this.addr(), SLOT_3, &args![]).u32();
    e.vcall(this.addr(), SLOT_4, &args![item, u32::from(key), value]);
    let table = e.mem.u32(this.byte_add(M_PPK_HASH_TABLE).addr());
    let slot = table.wrapping_add(index.wrapping_mul(STRIDE));
    let head = e.mem.u32(slot);
    e.mem.set_u32(item, head);
    e.mem.set_u32(slot, item);
    let count = e.mem.u32(this.byte_add(M_UI_COUNT).addr());
    e.mem
        .set_u32(this.byte_add(M_UI_COUNT).addr(), count.wrapping_add(1));
}

// Typed from 00863b40
pub fn tessaveloadgame_get_slot(e: &mut Engine, this: Ptr, key: u8, value_out: Ptr) -> bool {
    const SLOT: u32 = 4;
    const M_PPK_HASH_TABLE: u32 = 8;
    const STRIDE: u32 = 4;
    const FIELD_4: u32 = 4;
    const SLOT_2: u32 = 8;
    const FIELD_8: u32 = 8;
    let index = e.vcall(this.addr(), SLOT, &args![u32::from(key)]).u32();
    let table = e.mem.u32(this.byte_add(M_PPK_HASH_TABLE).addr());
    let mut item = e.mem.u32(table.wrapping_add(index.wrapping_mul(STRIDE)));
    while item != 0 {
        let item_key = u32::from(e.mem.u8(item + FIELD_4));
        let equal = e
            .vcall(this.addr(), SLOT_2, &args![u32::from(key), item_key])
            .bool();
        if equal {
            let value = e.mem.u32(item + FIELD_8);
            e.mem.set_u32(value_out.addr(), value);
            return true;
        }
        item = e.mem.u32(item);
    }
    false
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0048_ebc0,form_weight(Ptr,u8)->f32),
        entry!(0x0044_f770, add_setting(Ptr, u32)),
        entry!(0x0044_f890, setting_viewer_strings(Ptr,u32)->i32),
        entry!(0x0044_f950, query_object_check(Ptr) -> u8),
        entry!(0x0044_f9c0, query_context_guard_enter(Ptr) -> u8),
        entry!(0x0046_0360, tesdatahandler_close_tes(Ptr)),
        entry!(0x0046_14e0, initialize_npc_values(Ptr)),
        entry!(0x0046_1ae0, tes_data_handler_get_cell_by_editor_id(Ptr, Ptr) -> Ptr),
        entry!(0x0046_2ee0, tes_data_handler_create_thread_safe_files(Ptr)),
        entry!(0x0046_2f40, tes_data_handler_get_list_file(Ptr, Ptr) -> Ptr),
        entry!(0x0046_2fb0, tesdatahandler_call_member_array_size(Ptr)),
        entry!(0x0046_5040, tesdatahandler_invoke_list_getter_6377_e0(Ptr)),
        entry!(
            0x0046_50a0,
            tes_data_handler_set_master_file_large_buffer(Ptr, u32)
        ),
        entry!(0x0046_fd50, tesdatahandler_query_anim_objects(Ptr, u32, u32) -> u32),
        entry!(0x0047_ab40, bgsopencloseform_query_use_task_queue(u32, u32) -> u8),
        entry!(0x0048_1b40, tes_container_save(Ptr)),
        entry!(0x0048_1c80, tes_container_copy_component(Ptr, Ptr)),
        entry!(0x0048_1d10, tes_container_compare_component(Ptr, Ptr) -> bool),
        entry!(0x0048_1e10, tescontainer_query_absolute_value(Ptr, u8) -> f32),
        entry!(0x0048_1eb0, tescontainer_test_offset(Ptr, u32) -> bool),
        entry!(0x0048_1fd0, tescontainer_invoke_offset(Ptr, Ptr)),
        entry!(0x0048_2040, tescontainer_update(Ptr, i32)),
        entry!(0x0048_2a90, tes_container_get_object_count(Ptr, u32) -> i32),
        entry!(0x0048_9db0, tes_model_list_copy_component(Ptr, u32)),
        entry!(0x0048_9e40, tes_model_list_compare_component(Ptr, u32) -> bool),
        entry!(0x0048_aba0, tes_model_texture_swap_copy_component(Ptr, u32)),
        entry!(0x0048_ac40, tes_model_texture_swap_compare_component(Ptr, u32) -> bool),
        entry!(0x0048_ad70, tes_model_texture_swap_get_tex_swap(Ptr, i32) -> u32),
        entry!(0x0048_bd50, tes_reaction_form_copy_component(Ptr, u32)),
        entry!(0x0048_be40, tes_reaction_form_compare_component(Ptr, u32) -> bool),
        entry!(0x0048_c9d0, tesreactionform_invoke_frame_bytes(Ptr, Ptr)),
        entry!(0x0048_d700, tes_spell_list_compare_component(Ptr, u32) -> bool),
        entry!(0x004a_4650, update_free_node(Ptr)),
        entry!(0x004a_9050, tes_read_global() -> i32),
        entry!(0x004b_10d0, get_limit(i32) -> u32),
        entry!(0x004b_7650, globalfunc_get_language_names(i32) -> u32),
        entry!(0x004b_c280, update_offset(Ptr, Ptr)),
        entry!(0x004d_5e10, misc_stat_manager_mod_val(i32, i32)),
        entry!(0x004f_a1a0, tes_form_start_form(Ptr)),
        entry!(0x004f_a2f0, tes_form_invoke_first_node(Ptr, u32)),
        entry!(0x004f_a390, test_first_node(Ptr, u32) -> bool),
        entry!(0x004f_a970, invoke_string_length(Ptr, u32, u32)),
        entry!(0x004f_eeb0, bgs_talking_activator_activate(Ptr, Ptr, Ptr, u32, u32, u32) -> bool),
        entry!(0x0050_3510, tes_ammo_copy_from_form(Ptr, Ptr)),
        entry!(0x0050_3670, tes_ammo_compare_with_form(Ptr, Ptr) -> bool),
        entry!(0x0050_3a70, tes_ammo_build_menu_string(Ptr, u32, u32)),
        entry!(0x0050_9920, tes_furniture_get_marker_target_offset(Ptr, Ptr, u32, f32) -> Ptr),
        entry!(0x0050_99c0, query_limit(Ptr, u32) -> f32),
        entry!(0x0054_0de0, teslandtexture_update_grass_list(Ptr, Ptr)),
        entry!(0x0054_1440, tes_land_texture_save(Ptr)),
        entry!(0x0058_1f50, tesweather_invoke_operator_delete(Ptr)),
        entry!(0x0058_2780, tesweatherlist_invoke_operator_delete(Ptr)),
        entry!(0x0058_fb30, bgslistform_update_list_add_tail(Ptr, Ptr)),
        entry!(0x0058_fbc0, bgslistform_test_list_count(Ptr, Ptr) -> bool),
        entry!(0x0058_fcc0, bgslistform_start_form(Ptr)),
        entry!(0x0058_ff60, bgs_list_form_get_item_index(Ptr, u32) -> i32),
        entry!(0x0059_0080, invoke_base_save(Ptr, u32)),
        entry!(0x0059_0bc0, bgs_message_save(Ptr)),
        entry!(0x0059_ba80, tes_caravan_deck_invoke_offset(Ptr)),
        entry!(0x005a_6c70, tesloadscreen_invoke_list_append(Ptr, u32)),
        entry!(0x005a_6d30, tesloadscreen_test_list_count(Ptr, u32) -> bool),
        entry!(0x005a_6e50, tesloadscreen_invoke_operator_delete(Ptr)),
        entry!(0x005e_3570, tessound_query_sound_list(u32) -> u32),
        entry!(0x005e_8c00, bgs_note_copy_from_form(Ptr, u32)),
        entry!(0x005e_aca0, bgsperk_invoke_offset(Ptr)),
        entry!(0x005e_ad20, bgsperk_invoke_tes_form_mark(Ptr)),
        entry!(0x005e_b0e0, bgs_perk_save(Ptr)),
        entry!(0x005e_b1b0, bgsperk_clear(Ptr, Ptr)),
        entry!(
            0x005e_b800,
            bgsperk_invoke_player_count_5_a4910(Ptr, u32, u8)
        ),
        entry!(0x005e_b980, bgsperk_invoke_entry_rank(Ptr, u32, u8, u8)),
        entry!(0x005e_c210, bgsquestobjective_update_target_list(Ptr, u32)),
        entry!(0x005e_c280, bgs_quest_objective_save(Ptr)),
        entry!(0x005e_c500, tes_condition_update_frame_bytes(Ptr, u32)),
        entry!(0x005f_65d0, list_contains(Ptr, Ptr) -> bool),
        entry!(0x005f_bdd0, tescreature_update_offset(Ptr, u32)),
        entry!(0x005f_d460, tesfaction_update_rank_list(Ptr) -> u32),
        entry!(0x005f_ea50, anam_update_save_form_start(Ptr)),
        entry!(0x005f_f610, ni_form_array_invoke_loose_idle_array(Ptr)),
        entry!(0x0060_3790, tesnpc_update_npc_get_head_parts(Ptr, Ptr)),
        entry!(0x0060_5d40, tesnpc_get_record(u32) -> u32),
        entry!(0x0060_be50, tesnpc_initialize_step(u32, u32, u32)),
        entry!(0x0060_db40, query_stage_list(Ptr, u8) -> u32),
        entry!(0x0060_f1a0, query_stage_list_2(Ptr, u32) -> u8),
        entry!(0x0061_a2d0, tes_topic_get_topic(u32, i32) -> Ptr),
        entry!(0x0061_b320, tes_topic_create_dialogue_item(Ptr, u32, u32, u32, u32, u8) -> u32),
        entry!(
            0x0085_7950,
            tessaveloadgame_invoke_file_delete(Ptr, Ptr, Ptr)
        ),
        entry!(0x0086_3a60, tessaveloadgame_initialize_slot(Ptr, u8, u32)),
        entry!(0x0086_3b40, tessaveloadgame_get_slot(Ptr, u8, Ptr) -> bool),
    ]
}

// Typed from 0048ebc0
/// Weight components occupy different offsets by form type. Ammo has a separate
/// base weight, used only when requested and nonzero.
pub fn form_weight(e: &mut Engine, form: Ptr, use_ammo: u8) -> f32 {
    use engine_core::x87::{x87_load32, x87_quiet, x87_store32};
    let kind = if form.is_null() {
        0
    } else {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, form); registers form)
        .u32()
    };
    let mut base = 0.0f32;
    let field = match kind {
        0x18 | 0x1a => form.byte_add(0x60),
        0x19 | 0x28 => form.byte_add(0x8c),
        0x1b => form.byte_add(0x74),
        0x1d | 0x1e => form.byte_add(0x84),
        0x1f | 0x2e | 0x32 | 0x67 => form.byte_add(0x7c),
        0x2f => form.byte_add(0x94),
        _ => {
            if kind == 0x29 && use_ammo != 0 {
                let value = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_ee50,
                    super::component_parts::float_at_b8(e, form.addr()); registers form.addr());
                base = f32::from_bits(x87_store32(value.f64()));
            }
            Ptr::new(0)
        }
    };
    if x87_load32(base.to_bits()) != e.global::<f64>(0x0101_2060) {
        return x87_quiet(base);
    }
    if field.is_null() {
        return x87_quiet(e.global::<f32>(0x0101_2054));
    }
    engine_core::typed_call!(crate::pathing::FAMILY, 0x006b_9130,
        crate::pathing::search::second_float(e, crate::word_as(field)); registers field)
    .f32()
}
