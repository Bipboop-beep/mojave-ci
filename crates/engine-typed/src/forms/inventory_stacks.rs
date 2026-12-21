use engine_core::args;
use engine_core::prelude::*;
use engine_core::types::NiTMap;

use super::actor_base_data::{node_item, node_next};
use crate::geometry::{low_byte, low_half, word_of};
use crate::native::to_float;
crate::image! {
    pub struct ItemChange / StackImage: 0x0c {
        0x00 extra_lists: Ptr,
        0x04 count: i32,
        0x08 form: Ptr,
    }
    pub struct InventoryChanges / InventoryImage: 0x14 {
        0x00 changes: Ptr,
        0x04 owner: Ptr,
        0x08 weight: f32,
        0x0c previous_weight: f32,
        0x10 count_dirty: bool,
    }
}
const BUFFER_WORD_20_SET: u32 = 0x0050_f9c0;
const BUFFER_WORD_24_SET: u32 = 0x0070_37c0;
const CALC_ARMOR_RATING: u32 = 0x0064_6360;
const CONTAINER_HAS_FORM: u32 = 0x0048_1eb0;
const CONTAINER_OBJECT_LIST: u32 = 0x0071_7e50;
const CONTAINER_SCALE_COUNTS: u32 = 0x0048_2090;
const DEFAULT_ROTATION: u32 = 0x011f_426c;
const DROP_OFFSET_Y: u32 = 0x0101_b268;
const DROP_OFFSET_Z: u32 = 0x0101_8f5c;
const EXTRA_GET_CAN_NOT_WEAR: u32 = 0x0041_8b10;
const EXTRA_GET_CONTAINER_CHANGES: u32 = 0x0041_8520;
const FLAG_BYTE_ADDRESS: u32 = 0x0040_8d60;
const FORMAT_BUFFER: u32 = 0x0040_6d00;
const FORMAT_COUNT_NAME: u32 = 0x0101_c178;
const FORMAT_NAME: u32 = 0x0101_2058;
const FORMAT_PATH: u32 = 0x0101_dcc4;
const FORM_EXCLUDED_SLOT: u32 = 0x94;
const FORM_NAME_SLOT: u32 = 0x130;
const FORM_TYPE_LEVELED_ITEM: u32 = 0x34;
const FORM_TYPE_WEAPON: u32 = 0x28;
const GAME_DATA_MANAGER_GLOBAL: u32 = 0x011c_3f2c;
const HALF_DOUBLE: u32 = 0x0101_1588;
const ICON_DIRECTORY: u32 = 0x0102_07c0;
const INVENTORY_CHANGES_GET_OBJECT_IN_LIST: u32 = 0x004b_fba0;
const LIST_ADD: u32 = 0x005a_e3d0;
const LIST_ADD_TAIL: u32 = 0x0090_5820;
const LIST_COUNT_NONNULL: u32 = 0x005a_e380;
const LIST_REMOVE: u32 = 0x0090_5330;
const MATRIX_TIMES_VECTOR: u32 = 0x004b_4500;
const MESSAGE_DURATION: u32 = 0x0101_62c0;
const MESSAGE_WORD_ONE: u32 = 0x011d_3db4;
const MESSAGE_WORD_TWO: u32 = 0x011d_3114;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const NI_MAP_BASE_VTABLE: u32 = 0x0102_0944;
const ONE_DOUBLE: u32 = 0x0101_2070;
const PICK_UP_SOUND_NAME: u32 = 0x008a_dcf0;
const PLAYER_GLOBAL: u32 = 0x011d_ea3c;
const SAVE_LOAD_GAME_GLOBAL: u32 = 0x011d_e45c;
const SAVE_LOAD_LOG: u32 = 0x005b_5e40;
const SAVE_SIZE_LOG_OBJECT: u32 = 0x011d_e4e8;
const SCRIPT_RUN: u32 = 0x005a_c1e0;
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const SOURCE_FILE_NAME: u32 = 0x0102_0778;
const STOLEN_ITEM_ICON: u32 = 0x0102_08e0;
const STRING_OBJECT_TO_CHARS: u32 = 0x0040_3df0;
const TEMP_REF_GLOBAL: u32 = 0x011c_6444;
const TYPE_ALCHEMY_ITEM: u32 = 0x0118_30cc;
const TYPE_INGREDIENT_ITEM: u32 = 0x0118_39dc;
const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_HEALTH_FORM: u32 = 0x0118_6c3c;
const TYPE_TES_LEV_ITEM: u32 = 0x0118_6f7c;
const WEAPON_MOD_ACTION: u32 = 0x180;
const ZERO_DOUBLE: u32 = 0x0101_2060;

fn announce_removed_item(e: &mut Engine, form: u32, extra: u32) {
    e.with_stack(0x120, |e, frame| {
        let text_object = frame.addr();
        let buffer = frame.addr() + 0x10;
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text_object))
        );
        let count = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8770,
            crate::extra_data::access::count(e, crate::word_as(extra))
        ) as i16 as i32;
        if count > 1 {
            let plural = e
                .call(STRING_OBJECT_TO_CHARS, &args![MESSAGE_WORD_ONE])
                .u32();
            let suffix = e
                .call(STRING_OBJECT_TO_CHARS, &args![MESSAGE_WORD_TWO])
                .u32();
            let name = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_2720,
                crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(form))
            )
            .addr();
            engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text_object, FORMAT_COUNT_NAME, count, name, suffix, plural]); words text_object, FORMAT_COUNT_NAME, count, name, suffix, plural);
        } else {
            let plural = e
                .call(STRING_OBJECT_TO_CHARS, &args![MESSAGE_WORD_ONE])
                .u32();
            let name = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_2720,
                crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(form))
            )
            .addr();
            engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text_object, FORMAT_NAME, name, plural]); words text_object, FORMAT_NAME, name, plural);
        }
        let player = e.global::<u32>(PLAYER_GLOBAL);
        let icon = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_e730,
            crate::forms::component_parts::form_texture_path(
                e,
                crate::word_as(form),
                crate::word_as(player)
            )
        );
        e.call(
            FORMAT_BUFFER,
            &args![buffer, 0x104u32, FORMAT_PATH, ICON_DIRECTORY, icon],
        );
        let duration = e.global::<f32>(MESSAGE_DURATION);
        let sound = e
            .call(PICK_UP_SOUND_NAME, &args![player, form, 0u32, 0u32])
            .u32();
        let text = e.mem.u32(text_object);
        e.call(
            SHOW_MESSAGE,
            &args![text, 0u32, STOLEN_ITEM_ICON, sound, duration, 0u32],
        );
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(text_object))
        );
    });
}

fn append_scripted_lists(e: &mut Engine, entry: u32, count: i32, script: u32) {
    for _ in 0..count {
        let created = new_extra_list(e);
        let head = e.mem.u32(entry);
        list_call_with_item(e, LIST_ADD, head, created);
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(created), crate::word_as(1u32)); words created, 1u32);
        if created != 0
            && engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8800,
                crate::extra_data::access::script(e, crate::word_as(created))
            ) == 0
        {
            give_script_to_list(e, created, script);
        }
    }
}

pub(crate) fn attach_script_events(e: &mut Engine, extra: u32) {
    let script = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8800,
        crate::extra_data::access::script(e, crate::word_as(extra))
    );
    let events = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_bf60,
        crate::scripts::tesscript::fn_005abf60(e, crate::word_as(script))
    )
    .addr();
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_9f80,
        crate::extra_data::access::set_script_locals(
            e,
            crate::word_as(extra),
            crate::word_as(events)
        )
    );
}

fn clone_form_without_script(e: &mut Engine, form: u32) -> u32 {
    let kind = super::record_streams::component_form_type_of(e, form);
    let cloned = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_5110,
        crate::forms::plugin_loading::create_form_of_type(e, crate::word_as(kind))
    ; words kind))
    .u32();
    e.vcall(cloned, 0x108, &args![form]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004c_e300,
        crate::forms::methods::tes_scriptable_form_set_form_script(e, crate::word_as(cloned), 0u32)
    );
    let manager = e.global::<u32>(GAME_DATA_MANAGER_GLOBAL);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_03b0,
        crate::forms::plugin_loading::add_form_to_data_handler(
            e,
            crate::word_as(manager),
            crate::word_as(cloned)
        )
    );
    let save_game = e.global::<u32>(SAVE_LOAD_GAME_GLOBAL);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_1780,
        crate::forms::record_streams::tes_save_load_game_add_created_base_object(
            e,
            crate::word_as(save_game),
            crate::word_as(cloned)
        )
    );
    cloned
}

fn container_object(e: &mut Engine, this: Ptr<ItemChange>) -> u32 {
    e.get(this, ItemChange::form).addr()
}

fn copy_lists_for_duplicate(e: &mut Engine, entry: u32, new_item: u32, keep_script: bool) {
    if entry == 0 || e.mem.u32(entry) == 0 {
        return;
    }
    let head = e.mem.u32(entry);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(head))
    ))
    .u32()
        == 0
    {
        return;
    }
    let mut node = e.mem.u32(entry);
    while node != 0 && node_item(e, node) != 0 {
        let copy = new_extra_list(e);
        let source = node_item(e, node);
        let mut script_data = 0u32;
        if keep_script {
            script_data = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0041_0220, crate::dispatch::extra::get_extra_data(e, crate::word_as(source), crate::word_as(0xdu32)); words source, 0xdu32).addr();
            if script_data != 0 {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0041_0020, crate::cell_refs::extra_list::remove_extra(e, crate::word_as(source), crate::word_as(script_data), false); words source, script_data, 0u32);
            }
        }
        let source = node_item(e, node);
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_21e0, crate::extra_data::copy::copy_list_for_container(e, crate::word_as(copy), crate::word_as(source), true); words copy, source, 1u32);
        let target = e.mem.u32(new_item);
        list_call_with_item(e, LIST_ADD_TAIL, target, copy);
        if keep_script && script_data != 0 {
            let source = node_item(e, node);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_ff60,
                crate::cell_refs::extra_list::add_extra(
                    e,
                    crate::word_as(source),
                    crate::word_as(script_data)
                )
            );
        }
        node = node_next(e, node);
    }
}

pub(crate) fn delete_item_change(e: &mut Engine, item: u32) {
    if item != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_59e0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                e,
                crate::word_as(item),
                1u32
            )
        );
    }
}

pub(crate) fn delete_object(e: &mut Engine, object: u32) {
    if object != 0 {
        e.vcall(object, 0, &args![1u32]);
    }
}

pub(crate) fn ensure_extra_list(e: &mut Engine, item: u32) {
    if e.mem.u32(item) == 0 {
        let node = new_list_node(e);
        e.mem.set_u32(item, node);
    }
}

fn entry_number(e: &mut Engine, entry: u32) -> i32 {
    e.get(Ptr::<ItemChange>::new(entry), ItemChange::count)
}

fn find_object_by_kind(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    count: u32,
    matches: &mut dyn FnMut(&mut Engine, u32) -> bool,
) -> u32 {
    let container = typed_call!(crate::dispatch::FAMILY, 0x004b_ffb0, crate::dispatch::refs::container_of(e,crate::word_as(this)); inline);
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(container))
    );
    let mut found = 0u32;
    while node != 0 && found == 0 && node_item(e, node) != 0 {
        let object = node_item(e, node);
        found = e.mem.u32(object + 4);
        if found != 0 && matches(e, found) {
            let entry = typed_call!(crate::dispatch::FAMILY, 0x004b_fba0, crate::dispatch::refs::entry_for(e,crate::word_as(this),crate::word_as(found),crate::word_as(1),crate::word_as(0)); inline);
            let object_count = {
                let object = node_item(e, node);
                e.mem.u32(object)
            };
            if entry == 0 {
                e.mem.set_u32(count, object_count);
            } else {
                let total = entry_number(e, entry).wrapping_add(object_count as i32);
                if total != 0 {
                    e.mem.set_u32(count, total as u32);
                }
            }
        } else {
            found = 0;
        }
        node = node_next(e, node);
    }
    let mut node = e.get(this, InventoryChanges::changes).addr();
    while node != 0 && found == 0 && node_item(e, node) != 0 {
        let item = node_item(e, node);
        found = e.mem.u32(item + 8);
        if found != 0 && matches(e, found) {
            let container = typed_call!(crate::dispatch::FAMILY, 0x004b_ffb0, crate::dispatch::refs::container_of(e,crate::word_as(this)); inline);
            if !engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_1eb0,
                crate::forms::record_values::tescontainer_test_offset(
                    e,
                    crate::word_as(container),
                    crate::word_as(found)
                )
            ) {
                let item = node_item(e, node);
                let number = entry_number(e, item);
                if number > 0 {
                    e.mem.set_u32(count, number as u32);
                }
            }
        } else {
            found = 0;
        }
        node = node_next(e, node);
    }
    found
}

pub(crate) fn float_to_int(e: &mut Engine, value: f64) -> i32 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    ))
    .i32()
}

fn food_form(e: &mut Engine, form: u32, alchemy_first: bool, alchemy: &mut u32) -> u32 {
    let ingredient = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_BOUND_OBJECT),
            crate::word_as(TYPE_INGREDIENT_ITEM),
            0u32
        )
    );
    if ingredient == 0 {
        *alchemy = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(TYPE_TES_BOUND_OBJECT),
                crate::word_as(TYPE_ALCHEMY_ITEM),
                0u32
            )
        );
    }
    let selected = if ingredient != 0 {
        ingredient
    } else {
        *alchemy
    };
    let (first, second) = if alchemy_first {
        (*alchemy, ingredient)
    } else {
        (ingredient, *alchemy)
    };
    if first != 0 && e.vcall(first + 0x3c, 4, &args![]).bool() {
        return selected;
    }
    if second != 0 && e.vcall(second + 0x3c, 4, &args![]).bool() {
        return selected;
    }
    0
}

fn give_script_to_list(e: &mut Engine, extra: u32, script: u32) {
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_9ed0,
        crate::extra_data::access::set_script(e, crate::word_as(extra), crate::word_as(script))
    );
    attach_script_events(e, extra);
    run_script_on_temporary_reference(e, script, extra);
}

pub(crate) fn list_call_with_item(e: &mut Engine, method: u32, list: u32, item: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        if method == LIST_ADD {
            crate::forms::unplaced_a_005::prepend(e, list, slot);
        } else {
            e.call(method, &args![list, slot]);
        }
    });
}

fn list_head(e: &mut Engine, this: Ptr<ItemChange>) -> u32 {
    e.get(this, ItemChange::extra_lists).addr()
}

pub(crate) fn list_pop_head(e: &mut Engine, list: u32) {
    engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_f7b0,
        crate::sky::runs::pop_first_node(e, crate::word_as(list))
    );
}

fn lists_hold_no(e: &mut Engine, changes: u32, entry: u32, extra: u32, unlisted: bool) -> bool {
    let mut unlisted = unlisted;
    if changes != 0 {
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
        let other = typed_call!(crate::dispatch::FAMILY, 0x004b_fba0, crate::dispatch::refs::entry_for(e,crate::word_as(Ptr::<()>::new(changes)),crate::word_as(form),crate::word_as(1),crate::word_as(0)); inline);
        if other != 0 && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, other)) != 0 {
            let mut cursor = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, other));
            while cursor != 0 && node_item(e, cursor) != 0 && unlisted {
                if node_item(e, cursor) == extra {
                    unlisted = false;
                } else {
                    cursor = node_next(e, cursor);
                }
            }
        }
    }
    unlisted
}

fn log_save_size(e: &mut Engine, saved: u32, current: u32, line: u32, formats: (u32, u32)) {
    if current != 0 {
        let form_id = e.mem.u32(current);
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
        );

        let name = e.vcall(form, FORM_NAME_SLOT, &args![]).u32();
        let flags = e.mem.u32(current + 5);
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words formats.0, saved, form_id, name, flags, line, SOURCE_FILE_NAME);
    } else {
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words formats.1, saved, line, SOURCE_FILE_NAME);
    }
}

pub(crate) fn new_default_item_change(e: &mut Engine) -> u32 {
    let item = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0xcu32)
    )
    .addr();
    if item == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0076_b630,
        crate::forms::lifecycle::item_change_item_change_ov3(e, crate::word_as(item))
    )
    .addr()
}

pub(crate) fn new_empty_item_change(e: &mut Engine) -> u32 {
    let item = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0xcu32)
    )
    .addr();
    if item == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0076_b630,
        crate::forms::lifecycle::item_change_item_change_ov3(
            e,
            crate::word_as(Ptr::<()>::new(item))
        )
    )
    .addr()
}

pub(crate) fn new_extra_list(e: &mut Engine) -> u32 {
    let extra = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x20u32)
    )
    .addr();
    if extra == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0041_0360,
        crate::cell_refs::extra_list::data_list_new(e, crate::word_as(extra))
    )
}

pub(crate) fn new_item_change(e: &mut Engine, form: u32, number: u32) -> u32 {
    let item = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0xcu32)
    )
    .addr();
    if item == 0 {
        return 0;
    }
    {
        let parameters = args![Ptr::<()>::new(item), Ptr::<()>::new(form), number as i32];
        e.inline_helper()
            .call(0x004b_c550, &parameters)
            .ptr::<ItemChange>()
    }
    .addr()
}

pub(crate) fn new_list_node(e: &mut Engine) -> u32 {
    let node = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 8u32)
    )
    .addr();
    if node == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(node))
    )
    .addr()
}

pub(crate) fn new_temporary_reference(e: &mut Engine) -> u32 {
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x68u32)
    )
    .addr();
    let reference = if memory == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_a2f0,
            crate::cell_refs::operations::tes_object_refr_tes_object_refr(
                e,
                crate::word_as(memory)
            )
        )
        .addr()
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4490,
        crate::forms::tesform::set_temporary(e, crate::word_as(reference))
    );
    reference
}

pub(crate) fn reference_extra_list(e: &mut Engine, reference: u32) -> u32 {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    )
}

fn reseat_node(e: &mut Engine, this: Ptr<InventoryChanges>, node: u32, saved_next: u32) -> u32 {
    let next = node_next(e, node);
    if saved_next == next {
        saved_next
    } else {
        e.get(this, InventoryChanges::changes).addr()
    }
}

fn run_script_for_lists_of_entry(e: &mut Engine, entry: u32, script: u32) -> i32 {
    let mut ran = 0;
    let mut cursor = e.mem.u32(entry);
    while cursor != 0 && node_item(e, cursor) != 0 {
        let extra = node_item(e, cursor);
        if extra != 0 {
            run_script_on_temporary_reference(e, script, extra);
            ran += 1;
        }
        cursor = node_next(e, cursor);
    }
    ran
}

fn run_script_on_temporary_reference(e: &mut Engine, script: u32, extra: u32) {
    let reference = new_temporary_reference(e);
    let locals = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8830,
        crate::extra_data::access::script_locals(e, crate::word_as(extra))
    );
    e.call(SCRIPT_RUN, &args![script, reference, locals, 0u32, 0u32]);
    if reference != 0 {
        e.vcall(reference, 0x10, &args![1u32]);
    }
}

fn save_load_game(e: &mut Engine) -> u32 {
    e.global::<u32>(SAVE_LOAD_GAME_GLOBAL)
}

fn save_size_logging(e: &mut Engine) -> bool {
    let flag = e
        .call(FLAG_BYTE_ADDRESS, &args![SAVE_SIZE_LOG_OBJECT])
        .u32();
    e.mem.u8(flag) != 0
}

fn script_lists_of_entry(e: &mut Engine, entry: u32, script: u32) -> i32 {
    let mut given = 0;
    if e.mem.u32(entry) == 0 {
        let node = new_list_node(e);
        e.mem.set_u32(entry, node);
    } else {
        let mut cursor = e.mem.u32(entry);
        while cursor != 0 && node_item(e, cursor) != 0 {
            let extra = node_item(e, cursor);
            if extra != 0
                && engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8800,
                    crate::extra_data::access::script(e, crate::word_as(extra))
                ) == 0
            {
                give_script_to_list(e, extra, script);
                given += 1;
            }
            cursor = node_next(e, cursor);
        }
    }
    given
}

fn skipped_by_item_filter(e: &mut Engine, form: u32) -> bool {
    if e.vcall(form, FORM_EXCLUDED_SLOT, &args![]).bool() {
        return true;
    }
    let biped = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_0db0,
        crate::forms::biped::model_of(e, crate::word_as(form))
    )
    .addr();
    if biped != 0
        && !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_0d90,
            crate::forms::fields::tes_biped_model_form_get_playable(e, crate::word_as(biped))
        )
    {
        return true;
    }
    super::record_streams::component_form_type_of(e, form) == FORM_TYPE_WEAPON && engine_core::typed_call!(crate::forms::FAMILY, 0x0046_e8c0, crate::forms::fields::tesdatahandler_test_bit_5_at_100(e, crate::word_as(form)); registers form).u8() != 0
}

fn with_buffer_modes<R>(
    e: &mut Engine,
    buffer: u32,
    loading: bool,
    body: impl FnOnce(&mut Engine) -> R,
) -> R {
    let mode_setter = if loading {
        BUFFER_WORD_24_SET
    } else {
        BUFFER_WORD_20_SET
    };
    let mode_slot = if loading { 4 } else { 0 };
    let mode = e.vcall(buffer, mode_slot, &args![]).u32();
    let (kind, word_2c) = e.with_stack(8, |e, out| {
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(out)
            )
        );
        let kind = e.mem.u32(out.addr());
        let mut word_2c = 0;
        if loading {
            let second = out.addr() + 4;
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_ce30,
                crate::extra_data::classes::buffer_flags_to(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(second)
                )
            );
            word_2c = e.mem.u32(second);
        }
        (kind, word_2c)
    });
    e.call(mode_setter, &args![buffer, 0u32]);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_8130,
        crate::extra_data::classes::set_save_kind(e, crate::word_as(buffer), 0x400u32)
    );
    if loading {
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0086_cf00,
            crate::main_unit::unit::fn_0086cf00(e, crate::word_as(buffer), 0u32)
        );
    }
    let result = body(e);
    e.call(mode_setter, &args![buffer, mode]);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_8130,
        crate::extra_data::classes::set_save_kind(e, crate::word_as(buffer), crate::word_as(kind))
    );
    if loading {
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0086_cf00,
            crate::main_unit::unit::fn_0086cf00(e, crate::word_as(buffer), crate::word_as(word_2c))
        );
    }
    result
}

pub(crate) fn with_scope_guard<R>(
    e: &mut Engine,
    line: u32,
    body: impl FnOnce(&mut Engine) -> R,
) -> R {
    e.with_stack(4, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), 0x36u32, 1u8, crate::word_as(SOURCE_FILE_NAME), crate::word_as(line)); words guard, 0x36u32, 1u32, SOURCE_FILE_NAME, line);
        let result = body(e);
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
        result
    })
}

// Typed from 004bc5f0
pub fn release_extra_list(e: &mut Engine, this: Ptr<ItemChange>) {
    let list = list_head(e, this);
    if list != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
        let list = list_head(e, this);
        if list != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
            );
        }
    }
    e.set(this, ItemChange::extra_lists, Ptr::NULL);
}

// Typed from 004bc650
pub fn copy_item_change(
    e: &mut Engine,
    this: Ptr<ItemChange>,
    other: Ptr<ItemChange>,
) -> Ptr<ItemChange> {
    let form = container_object(e, other);
    e.set(this, ItemChange::form, Ptr::new(form));
    let node = new_list_node(e);
    e.set(this, ItemChange::extra_lists, Ptr::new(node));
    let mut cursor = list_head(e, other);
    while cursor != 0 {
        let source = node_item(e, cursor);
        if source == 0 {
            break;
        }
        let copy = new_extra_list(e);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_2380,
            crate::extra_data::copy::duplicate_for_container(
                e,
                crate::word_as(copy),
                crate::word_as(source)
            )
        );
        let list = list_head(e, this);
        list_call_with_item(e, LIST_ADD_TAIL, list, copy);
        cursor = node_next(e, cursor);
    }
    let number = e.get(other, ItemChange::count);
    e.set(this, ItemChange::count, number);
    this
}

// Typed from 004bc780
pub fn item_change_delete_all_extra(e: &mut Engine, this: Ptr<ItemChange>) {
    let mut cursor = list_head(e, this);
    while cursor != 0 {
        let extra = node_item(e, cursor);
        if extra == 0 {
            break;
        }
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_fae0, crate::cell_refs::extra_list::remove_all(e, crate::word_as(extra), true); words extra, 1u32);
        list_call_with_item(e, LIST_REMOVE, cursor, extra);
        delete_object(e, extra);
        cursor = node_next(e, cursor);
    }
}

// Typed from 004bc810
pub fn share_extra_lists(e: &mut Engine, this: Ptr<ItemChange>, other: Ptr<ItemChange>) {
    if other.is_null() {
        return;
    }
    let form = container_object(e, other);
    e.set(this, ItemChange::form, Ptr::new(form));
    let node = new_list_node(e);
    e.set(this, ItemChange::extra_lists, Ptr::new(node));
    let mut cursor = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, other));
    while cursor != 0 {
        let item = node_item(e, cursor);
        if item == 0 {
            break;
        }
        let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this));
        list_call_with_item(e, LIST_ADD, list, item);
        cursor = node_next(e, cursor);
    }
}

// Typed from 004bc980
pub fn item_change_get_extra_total_default_count(e: &mut Engine, this: Ptr<ItemChange>) -> i32 {
    let mut cursor = list_head(e, this);
    let mut total = 0i32;
    while cursor != 0 {
        let extra = node_item(e, cursor);
        if extra == 0 {
            break;
        }
        if engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_d120, crate::extra_data::packages::is_default_for_container(e, crate::word_as(extra), 0u8); words extra, 0u32)
        {
            let count = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8770,
                crate::extra_data::access::count(e, crate::word_as(extra))
            ) as i16;
            total += count as i32;
        }
        cursor = node_next(e, cursor);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_ca60,
            crate::forms::fields::inventorychanges_read_u32_at_4(
                e,
                crate::word_as(Ptr::<()>::new(extra))
            )
        ) {
            let list = list_head(e, this);
            list_call_with_item(e, LIST_REMOVE, list, extra);
            delete_object(e, extra);
            total = 0;
            cursor = list_head(e, this);
        }
    }
    total
}

// Typed from 004bca80
pub fn item_change_get_amount_non_default_extra(e: &mut Engine, this: Ptr<ItemChange>) -> i32 {
    let mut cursor = list_head(e, this);
    let mut total = 0i32;
    while cursor != 0 {
        let extra = node_item(e, cursor);
        if extra == 0 {
            break;
        }
        let count = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8770,
            crate::extra_data::access::count(e, crate::word_as(extra))
        ) as i16;
        let is_default = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_d120, crate::extra_data::packages::is_default_for_container(e, crate::word_as(extra), 0u8); words extra, 0u32);
        if !is_default && count > 0 {
            total += 1;
        }
        cursor = node_next(e, cursor);
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_fe20,
            crate::cell_refs::extra_list::items_in_list(e, crate::word_as(extra))
        ) == 1
            && count > 1
        {
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_af10,
                crate::extra_data::setters::remove_count(e, crate::word_as(extra))
            );
            let list = list_head(e, this);
            list_call_with_item(e, LIST_REMOVE, list, extra);
            delete_object(e, extra);
            total = 0;
            cursor = list_head(e, this);
        }
    }
    total
}

// Typed from 004bcd10
pub fn item_change_remove_leveled_item_extra(e: &mut Engine, this: Ptr<ItemChange>) -> u32 {
    let mut cursor = list_head(e, this);
    let mut removed = 0u32;
    while cursor != 0 {
        let extra = node_item(e, cursor);
        if extra == 0 {
            break;
        }
        if engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8720,
            crate::extra_data::access::leveled_item(e, crate::word_as(extra))
        ) != 0
        {
            removed = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8720,
                crate::extra_data::access::leveled_item(e, crate::word_as(extra))
            );
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0041_0020, crate::cell_refs::extra_list::remove_extra(e, crate::word_as(extra), crate::word_as(removed), false); words extra, removed, 0u32);
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_ca60,
                crate::forms::fields::inventorychanges_read_u32_at_4(
                    e,
                    crate::word_as(Ptr::<()>::new(extra))
                )
            ) {
                let list = list_head(e, this);
                list_call_with_item(e, LIST_REMOVE, list, extra);
            }
            cursor = list_head(e, this);
        }
        cursor = node_next(e, cursor);
    }
    removed
}

// Typed from 004bd030
pub fn item_change_set_item_health(
    e: &mut Engine,
    this: Ptr<ItemChange>,
    health: f32,
    inventory_changes: Ptr,
    extra: Ptr,
    remove_empty: bool,
) {
    let form = container_object(e, this);
    let health_form = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_BOUND_OBJECT),
            crate::word_as(TYPE_TES_HEALTH_FORM),
            0u32
        )
    );
    let form_health = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_73d0,
        crate::forms::methods::tes_health_form_get_form_health(e, crate::word_as(form))
    ))
    .i32();
    let current = {
        let parameters = args![this, false];
        e.inline_helper().call(0x004b_cdb0, &parameters).f32()
    };
    let current = float_to_int(e, current as f64);

    let owner = typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, inventory_changes)
    );
    if owner != 0 {
        e.vcall(owner, 0x48, &args![0x20u32]);
    }
    if health_form == 0 {
        return;
    }
    if (health as f64) < form_health as f64 || current > form_health {
        let list = list_head(e, this);
        if list == 0 {
            let new_extra = new_extra_list(e);
            let node = new_list_node(e);
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_9c60,
                crate::extra_data::access::set_charge(
                    e,
                    crate::word_as(new_extra),
                    crate::word_as(health)
                )
            );
            list_call_with_item(e, LIST_ADD, node, new_extra);
            e.set(this, ItemChange::extra_lists, Ptr::new(node));
            return;
        }
        let mut cursor = list;
        while cursor != 0 {
            let item = node_item(e, cursor);
            if item == 0 {
                break;
            }
            if item == extra.addr() {
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_9970,
                    crate::extra_data::access::set_health(
                        e,
                        crate::word_as(item),
                        crate::word_as(health)
                    )
                );
                return;
            }
            cursor = node_next(e, cursor);
        }
        let new_extra = new_extra_list(e);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_9970,
            crate::extra_data::access::set_health(
                e,
                crate::word_as(new_extra),
                crate::word_as(health)
            )
        );
        let list = list_head(e, this);
        list_call_with_item(e, LIST_ADD, list, new_extra);
    } else {
        let mut cursor = list_head(e, this);
        while cursor != 0 {
            let item = node_item(e, cursor);
            if item == 0 {
                break;
            }
            if item == extra.addr() {
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_aef0,
                    crate::extra_data::setters::remove_health(e, crate::word_as(item))
                );
                if engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_ca60,
                    crate::forms::fields::inventorychanges_read_u32_at_4(
                        e,
                        crate::word_as(Ptr::<()>::new(item))
                    )
                ) && remove_empty
                {
                    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
                    let entry = e
                        .call(
                            INVENTORY_CHANGES_GET_OBJECT_IN_LIST,
                            &args![inventory_changes, form, 1u32, 0u32],
                        )
                        .u32();
                    let entry_list =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
                    list_call_with_item(e, LIST_REMOVE, entry_list, item);
                    delete_object(e, item);
                }
                return;
            }
            cursor = node_next(e, cursor);
        }
    }
}

// Typed from 004bd510
pub fn round_to_multiple(e: &mut Engine, value: f32, step: f32) -> f32 {
    let quotient = to_float(value as f64 / step as f64);
    let whole = float_to_int(e, quotient as f64);
    let fraction = quotient as f64 - whole as f64;
    let half: f64 = e.global(HALF_DOUBLE);

    let carry = if fraction < half { 0 } else { 1 };
    let rounded = float_to_int(e, quotient as f64) + carry;
    to_float(rounded as f64 * step as f64)
}

// Typed from 004bd5c0
pub fn set_mod_flag(e: &mut Engine, this: Ptr<ItemChange>, source: Ptr) {
    if !source.is_null() {
        let list = list_head(e, this);
        if list != 0 {
            let first = node_item(e, list);
            if first != 0 {
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_9700,
                    crate::extra_data::access::set_ownership(
                        e,
                        crate::word_as(first),
                        crate::word_as(source)
                    )
                );
                return;
            }
        }
        let new_extra = new_extra_list(e);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_9700,
            crate::extra_data::access::set_ownership(
                e,
                crate::word_as(new_extra),
                crate::word_as(source)
            )
        );
        if list_head(e, this) == 0 {
            let node = new_list_node(e);
            e.set(this, ItemChange::extra_lists, Ptr::new(node));
        }
        let list = list_head(e, this);
        list_call_with_item(e, LIST_ADD, list, new_extra);
    } else {
        let list = list_head(e, this);
        if list != 0 {
            let first = node_item(e, list);
            if first != 0 {
                list_call_with_item(e, LIST_REMOVE, list, first);
                delete_object(e, first);
            }
        }
    }
}

// Typed from 004bd880
pub fn find_mod_object(e: &mut Engine, this: Ptr, slot_bit: u32) -> u32 {
    let index = match slot_bit {
        1 => 0,
        2 => 1,
        4 => 2,
        _ => return 0,
    };
    e.mem.u32(this.addr() + WEAPON_MOD_ACTION + 4 * index)
}

// Typed from 004bdb40
pub fn item_change_set_is_modding(e: &mut Engine, this: Ptr<ItemChange>) {
    let mut list = list_head(e, this);
    if list == 0 {
        list = new_list_node(e);
        e.set(this, ItemChange::extra_lists, Ptr::new(list));
    }
    let first = node_item(e, list);
    if first == 0 {
        let extra = new_extra_list(e);
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_e5a0, crate::extra_data::more_setters::set_is_modding(e, crate::word_as(extra), 1u8); words extra, 1u32);
        let list = list_head(e, this);
        list_call_with_item(e, LIST_ADD, list, extra);
    } else {
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_e5a0, crate::extra_data::more_setters::set_is_modding(e, crate::word_as(first), 1u8); words first, 1u32);
    }
}

// Typed from 004bdf90
pub fn armor_rating(e: &mut Engine, this: Ptr<ItemChange>, _unused_1: u32) -> f32 {
    let mut result = e.global::<f32>(MINUS_ONE_FLOAT);
    let form = container_object(e, this);
    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32() == 0x18 {
        let form_health = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_73d0, crate::forms::methods::tes_health_form_get_form_health(e, crate::word_as(form))) as f32;
        let ratio = if form_health == 0.0 {
            0.0f32
        } else {
            let health = {let parameters=args![this, false]; e.inline_helper().call(0x004b_cdb0,&parameters).f32()};
            to_float(health as f64 / form_health as f64)
        };
        let rating = engine_core::typed_call!(crate::forms::FAMILY, 0x004b_e060, crate::forms::operations::inventorychanges_query(e, crate::word_as(form)));
        let whole = engine_core::x87::fistp_chop(rating as f64);
        result = e
            .call(CALC_ARMOR_RATING, &args![u32::from(low_half(word_of(whole))), ratio])
            .f32();
    }
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_6b20,
        crate::forms::impact_records::round_health_up(e, crate::word_as(result))
    ))
    .f32()
}

// Typed from 004be0b0
pub fn damage_threshold(e: &mut Engine, this: Ptr<ItemChange>, _unused_1: u32) -> f32 {
    let mut result = e.global::<f32>(MINUS_ONE_FLOAT);
    let form = container_object(e, this);
    if super::record_streams::component_form_type_of(e, form) == 0x18 {
        let form_health = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_73d0,
            crate::forms::methods::tes_health_form_get_form_health(e, crate::word_as(form))
        ) as f32;
        let zero: f64 = e.global(ZERO_DOUBLE);
        let ratio = if form_health as f64 == zero {
            0.0f32
        } else {
            let health = {
                let parameters = args![this, false];
                e.inline_helper().call(0x004b_cdb0, &parameters).f32()
            };
            to_float(health as f64 / form_health as f64)
        };
        let threshold = e
            .call(0x004b_e180, &engine_core::args![Ptr::<()>::new(form)])
            .f32();
        let whole = engine_core::x87::fistp_chop(threshold as f64);
        result = e
            .call(
                CALC_ARMOR_RATING,
                &args![u32::from(low_half(word_of(whole))), ratio],
            )
            .f32();
    }
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_6b20,
        crate::forms::impact_records::round_health_up(e, crate::word_as(result))
    ))
    .f32()
}

// Typed from 004be3d0
pub fn item_change_set_worn(
    e: &mut Engine,
    this: Ptr<ItemChange>,
    wear: u8,
    flag: u8,
    delete_list: u8,
) {
    if wear != 0 {
        let extra = new_extra_list(e);
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_aa20, crate::extra_data::setters::set_worn(e, crate::word_as(extra), true, crate::word_as(flag as u32)); words extra, 1u32, flag as u32);
        if list_head(e, this) == 0 {
            let node = new_list_node(e);
            e.set(this, ItemChange::extra_lists, Ptr::new(node));
        }
        let list = list_head(e, this);
        list_call_with_item(e, LIST_ADD, list, extra);
        return;
    }
    if !{
        let parameters = args![this, flag];
        e.inline_helper().call(0x004b_ddd0, &parameters).bool()
    } {
        return;
    }
    let mut cursor = list_head(e, this);
    while cursor != 0 {
        let extra = node_item(e, cursor);
        if extra == 0 {
            return;
        }
        if engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8ab0, crate::extra_data::access::worn(e, crate::word_as(extra), crate::word_as(flag as u32)); words extra, flag as u32)
        {
            list_call_with_item(e, LIST_REMOVE, cursor, extra);
            if delete_list != 0 {
                delete_object(e, extra);
            }
            return;
        }
        cursor = node_next(e, cursor);
    }
}

// Typed from 004be5a0
pub fn stack_save_size(e: &mut Engine, this: Ptr<ItemChange>) -> u16 {
    let save = save_load_game(e);
    let mut size: u16 = 0;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_2110,
        crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
            e,
            crate::word_as(save)
        )
    ) {
        size = size.wrapping_add(4);
        size = size.wrapping_add(2);
    }
    size = size.wrapping_add(8);
    size = size.wrapping_add(4);
    let mut cursor = list_head(e, this);
    while cursor != 0 {
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, cursor)) {
            break;
        }
        let extra = node_item(e, cursor);
        let extra_size = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_2c40,
            crate::extra_data::save_game::save_size(e, crate::word_as(extra), 0u32, 0u32)
        );
        size = size.wrapping_add(extra_size);
        cursor = node_next(e, cursor);
    }
    if save_size_logging(e) {
        let current = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(save))
        );

        log_save_size(e, size as u32, current, 0x622, (0x0101_2cb0, 0x0101_2c78));
    }
    size
}

// Typed from 004be6f0
pub fn write_stack_block(e: &mut Engine, this: Ptr<ItemChange>) {
    let save = save_load_game(e);
    let start = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(save))
    );
    let start = if save_size_logging(e) {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(save))
        )
    } else {
        start
    };

    e.with_stack(0x10, |e, locals| {
        let (tag, form_id_slot, length_slot, count_slot) = (
            locals.addr(),
            locals.addr() + 4,
            locals.addr() + 8,
            locals.addr() + 12,
        );
        let mut block = 0u32;
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0086_2110,
            crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
                e,
                crate::word_as(save)
            )
        ) {
            e.mem.set_u32(tag, 0x424c_4f4b);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79b0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy(
                    e,
                    crate::word_as(save),
                    crate::word_as(tag),
                    4u32
                )
            );
            block = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(save))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79b0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy(
                    e,
                    crate::word_as(save),
                    crate::word_as(length_slot),
                    2u32
                )
            );
        }
        let form = container_object(e, this);
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        e.mem.set_u32(form_id_slot, form_id);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_7a10,
            crate::forms::record_streams::tes_save_load_game_save_numeric_id(
                e,
                crate::word_as(save),
                crate::word_as(form_id_slot),
                crate::word_as(4u32)
            )
        );
        let number = this.addr() + 4;
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(save),
                crate::word_as(number),
                4u32
            )
        );
        e.mem.set_u32(count_slot, 0);
        let count_position = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(save))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(save),
                crate::word_as(count_slot),
                4u32
            )
        );
        let mut cursor = list_head(e, this);
        while cursor != 0 {
            if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, cursor)) {
                break;
            }
            let extra = node_item(e, cursor);
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_35e0,
                crate::extra_data::save_game::save_game(e, crate::word_as(extra), 0u32, 0u32)
            );
            let count = e.mem.u32(count_slot);
            e.mem.set_u32(count_slot, count.wrapping_add(1));
            cursor = node_next(e, cursor);
        }
        let count = e.mem.u32(count_slot);
        e.mem.set_u32(count_position, count);
        if save_size_logging(e) {
            let end = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(save))
            );
            let current = engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x004f_d3e0,
                crate::multibound::getters::world_space(e, crate::word_as(save))
            );

            log_save_size(
                e,
                end.wrapping_sub(start),
                current,
                0x641,
                (0x0101_53a0, 0x0101_536c),
            );
        }
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0086_2110,
            crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
                e,
                crate::word_as(save)
            )
        ) {
            let end = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(save))
            );
            if end > block.wrapping_add(0xffff) {
                e.call(
                    SAVE_LOAD_LOG,
                    &args![0x0101_5318u32, SOURCE_FILE_NAME, 0x641u32],
                );
            }
            e.mem.set_u16(block, low_half(end.wrapping_sub(block)));
        }
    });
}

// Typed from 004bee00
pub fn load_stack_buffer(e: &mut Engine, this: Ptr<ItemChange>, buffer: u32) {
    let form_id = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    );
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
    );
    let cast = engine_core::typed_call!(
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
    e.set(this, ItemChange::form, Ptr::new(cast));
    let number = this.addr() + 4;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(number),
            4u32
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x004b_c780,
        crate::forms::inventory_stacks::item_change_delete_all_extra(e, this)
    );
    let lists = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    if lists != 0 {
        if list_head(e, this) == 0 {
            let node = new_list_node(e);
            e.set(this, ItemChange::extra_lists, Ptr::new(node));
        }
        let mut index = 0u32;
        while index < lists {
            let extra = new_extra_list(e);
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_8150,
                crate::extra_data::buffered::load_game_buffered(
                    e,
                    crate::word_as(extra),
                    crate::word_as(buffer)
                )
            );
            let list = list_head(e, this);
            list_call_with_item(e, LIST_ADD_TAIL, list, extra);
            index += 1;
        }
    }
}

// Typed from 004befb0
pub fn inventory_changes_inventory_changes(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    owner: Ptr,
) -> Ptr<InventoryChanges> {
    with_scope_guard(e, 0x6de, |e| {
        e.set(this, InventoryChanges::owner, owner);
        let node = new_list_node(e);
        e.set(this, InventoryChanges::changes, Ptr::new(node));
        if e.global::<u32>(TEMP_REF_GLOBAL) == 0 {
            let memory = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0x68u32)
            )
            .addr();
            let temp_ref = if memory == 0 {
                0
            } else {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_a2f0,
                    crate::cell_refs::operations::tes_object_refr_tes_object_refr(
                        e,
                        crate::word_as(memory)
                    )
                )
                .addr()
            };
            e.set_global(TEMP_REF_GLOBAL, temp_ref);
            let temp_ref = e.global::<u32>(TEMP_REF_GLOBAL);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4490,
                crate::forms::tesform::set_temporary(e, crate::word_as(temp_ref))
            );
        }
        let none = e.global::<f32>(MINUS_ONE_FLOAT);
        e.set(this, InventoryChanges::weight, none);
        let weight = e.get(this, InventoryChanges::weight);
        e.set(this, InventoryChanges::previous_weight, weight);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_f0e0,
            crate::forms::methods::inventorychanges_initialize_fcontainerweight(
                e,
                crate::word_as(this)
            )
        );
        e.set(this, InventoryChanges::count_dirty, false);
    });
    this
}

// Typed from 004bf150
pub fn destroy_inventory(e: &mut Engine, this: Ptr<InventoryChanges>) {
    let mut cursor = e.get(this, InventoryChanges::changes).addr();
    while cursor != 0 {
        let item = node_item(e, cursor);
        if item == 0 {
            break;
        }
        cursor = node_next(e, cursor);
        typed_call!(
            crate::forms::FAMILY,
            0x004b_c780,
            crate::forms::inventory_stacks::item_change_delete_all_extra(e, Ptr::new(item))
        );
        delete_item_change(e, item);
    }
    let list = e.get(this, InventoryChanges::changes).addr();
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
    let owner = e.get(this, InventoryChanges::owner).addr();
    if owner != 0 {
        e.vcall(owner, 0x4c, &args![0x0800_0020u32]);
    }
    let list = e.get(this, InventoryChanges::changes).addr();
    if list != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
        );
    }
}

// Typed from 004bf330
pub fn inventory_changes_remove_hot_key_item(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    item: Ptr<ItemChange>,
    hot_key: i32,
) {
    let form = container_object(e, item);
    let entry = typed_call!(crate::dispatch::FAMILY, 0x004b_fba0, crate::dispatch::refs::entry_for(e,crate::word_as(this),crate::word_as(form),crate::word_as(1),crate::word_as(0)); inline);
    if entry == 0 {
        return;
    }
    let mut cursor = e.mem.u32(entry);
    while cursor != 0 {
        let extra = node_item(e, cursor);
        if extra != 0 {
            let mut matches = false;
            if hot_key != -1 {
                let key = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_de90,
                    crate::extra_data::more_setters::hot_key(e, crate::word_as(extra))
                ) as i8;
                if key as i32 == hot_key {
                    matches = true;
                }
            }
            if !matches && hot_key == -1 {
                let key = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_de90,
                    crate::extra_data::more_setters::hot_key(e, crate::word_as(extra))
                ) as i8;
                if key >= 0 {
                    matches = true;
                }
            }
            if matches {
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_dec0,
                    crate::extra_data::more_setters::remove_hot_key(e, crate::word_as(extra))
                );
                let emptied = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_ca60,
                    crate::forms::fields::inventorychanges_read_u32_at_4(
                        e,
                        crate::word_as(Ptr::<()>::new(extra))
                    )
                );
                let single_kind = !emptied && {
                    let count = engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8770,
                        crate::extra_data::access::count(e, crate::word_as(extra))
                    ) as i16;
                    count > 1
                        && engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0040_fe20,
                            crate::cell_refs::extra_list::items_in_list(e, crate::word_as(extra))
                        ) == 1
                };
                if emptied || single_kind {
                    let list = e.mem.u32(entry);
                    list_call_with_item(e, LIST_REMOVE, list, extra);
                    cursor = e.mem.u32(entry);
                } else {
                    cursor = node_next(e, cursor);
                }
            } else {
                cursor = node_next(e, cursor);
            }
        } else {
            cursor = node_next(e, cursor);
        }
    }
    let list = e.mem.u32(entry);
    if list != 0 && typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        let list = e.mem.u32(entry);
        if list != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
            );
        }
        e.mem.set_u32(entry, 0);
        if e.get(Ptr::<ItemChange>::new(entry), ItemChange::count) == 0 {
            let changes = e.get(this, InventoryChanges::changes).addr();
            list_call_with_item(e, LIST_REMOVE, changes, entry);
            delete_item_change(e, entry);
        }
    }
}

// Typed from 004bf800
pub fn inventory_changes_set_hot_key_item(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    item: Ptr<ItemChange>,
    extra: u32,
    hot_key: i32,
) {
    with_scope_guard(e, 0x7b6, |e| {
        if item.is_null() || !(0..=7).contains(&hot_key) {
            return;
        }
        let player = e.global::<u32>(PLAYER_GLOBAL);
        if {
            let parameters = args![player, hot_key];
            e.inline_helper().call(0x004b_fb30, &parameters).u32()
        } != 0
        {
            {
                let parameters = args![player, hot_key, 0];
                e.inline_helper().call(0x004b_fb70, &parameters);
            };
        }
        typed_call!(
            crate::forms::FAMILY,
            0x004b_f330,
            crate::forms::inventory_stacks::inventory_changes_remove_hot_key_item(
                e, this, item, -1
            )
        );
        let form = container_object(e, item);
        let entry = typed_call!(crate::dispatch::FAMILY, 0x004b_fba0, crate::dispatch::refs::entry_for(e,crate::word_as(this),crate::word_as(form),crate::word_as(1),crate::word_as(0)); inline);
        if entry != 0 {
            let mut chosen = 0u32;
            ensure_extra_list(e, entry);
            let mut cursor = e.mem.u32(entry);
            while cursor != 0 {
                let candidate = node_item(e, cursor);
                if candidate == 0 {
                    break;
                }
                if chosen == 0 {
                    let candidate = node_item(e, cursor);
                    if engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_d120, crate::extra_data::packages::is_default_for_container(e, crate::word_as(candidate), 0u8); words candidate, 0u32)
                    {
                        chosen = node_item(e, cursor);
                    }
                }
                if node_item(e, cursor) == extra {
                    chosen = extra;
                }
                cursor = node_next(e, cursor);
            }
            if chosen == 0 {
                let new_list = new_extra_list(e);
                engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_dde0, crate::extra_data::more_setters::set_hot_key(e, crate::word_as(new_list), crate::word_as(u32::from(low_byte(word_of(hot_key))))); words new_list, u32::from(low_byte(word_of(hot_key))));

                let number = e.get(Ptr::<ItemChange>::new(entry), ItemChange::count);
                let counted = {
                    let parameters = args![Ptr::<()>::new(entry), false];
                    e.inline_helper().call(0x004b_c8f0, &parameters).i32()
                };
                let worn = {
                    let parameters = args![Ptr::<()>::new(entry), 0];
                    e.inline_helper().call(0x004b_ddd0, &parameters).bool()
                };
                let remaining = number.wrapping_sub(counted).wrapping_sub(worn as i32);
                engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(new_list), crate::word_as(remaining)); words new_list, remaining);
                let list = e.mem.u32(entry);
                list_call_with_item(e, LIST_ADD, list, new_list);
            } else {
                engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_dde0, crate::extra_data::more_setters::set_hot_key(e, crate::word_as(chosen), crate::word_as(u32::from(low_byte(word_of(hot_key))))); words chosen, u32::from(low_byte(word_of(hot_key))));
            }
        } else {
            let number = e.get(item, ItemChange::count);
            let change = new_item_change(e, form, number as u32);
            let new_list = new_extra_list(e);

            let node = new_list_node(e);
            e.mem.set_u32(change, node);
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_dde0, crate::extra_data::more_setters::set_hot_key(e, crate::word_as(new_list), crate::word_as(u32::from(low_byte(word_of(hot_key))))); words new_list, u32::from(low_byte(word_of(hot_key))));
            let change_list = e.mem.u32(change);
            list_call_with_item(e, LIST_ADD, change_list, new_list);
            let changes = e.get(this, InventoryChanges::changes).addr();
            list_call_with_item(e, LIST_ADD, changes, change);
        }
    });
}

// Typed from 004bfda0
pub fn inventory_changes_wearing_object(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    form: u32,
    wear_unwearable: u8,
) -> u32 {
    let entry = typed_call!(crate::dispatch::FAMILY, 0x004b_fba0, crate::dispatch::refs::entry_for(e,crate::word_as(this),crate::word_as(form),crate::word_as(1),crate::word_as(0)); inline);
    if entry == 0 {
        return 0;
    }
    let mut cursor = e.mem.u32(entry);
    while cursor != 0 {
        let extra = node_item(e, cursor);
        if extra == 0 {
            break;
        }
        if engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8ab0, crate::extra_data::access::worn(e, crate::word_as(extra), false); words extra, 0u32)
        {
            return extra;
        }
        if e.call(EXTRA_GET_CAN_NOT_WEAR, &args![extra]).bool() && wear_unwearable != 0 {
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_aa20, crate::extra_data::setters::set_worn(e, crate::word_as(extra), true, false); words extra, 1u32, 0u32);
            return extra;
        }
        cursor = node_next(e, cursor);
    }
    0
}

// Typed from 004bfe50
pub fn inventory_changes_remove_all_objects_worn(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    _unused_1: u32,
    reference: u32,
) {
    e.with_stack(4, |e, removed| {
        let mut cursor = e.get(this, InventoryChanges::changes).addr();
        while cursor != 0 {
            let entry = node_item(e, cursor);
            if entry == 0 {
                cursor = node_next(e, cursor);
                continue;
            }
            e.mem.set_u8(removed.addr(), 0);
            if !{let parameters=args![Ptr::<()>::new(entry), 0]; e.inline_helper().call(0x004b_ddd0,&parameters).bool()} {
                cursor = node_next(e, cursor);
                continue;
            }
            let mut count = 1i32;
            let mut worn_extra = 0u32;
            let mut inner = e.mem.u32(entry);
            while inner != 0 {
                let extra = node_item(e, inner);
                if extra == 0 {
                    break;
                }
                if engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8ab0, crate::extra_data::access::worn(e, crate::word_as(extra), false); words extra, 0u32) {
                    count = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8770, crate::extra_data::access::count(e, crate::word_as(extra))) as i16 as i32;
                    worn_extra = node_item(e, inner);
                    break;
                }
                inner = node_next(e, inner);
            }
            let form = container_object(e, Ptr::new(entry));
            if reference != 0 {
                engine_core::typed_call!(crate::magic::FAMILY, 0x0082_48e0, crate::magic::magic_target::dispel_source(e, crate::word_as(reference + 0x94), crate::word_as(form), true); words reference + 0x94, form, 1u32);
            }
            engine_core::typed_call!(crate::forms::FAMILY, 0x004c_0cf0, crate::forms::actor_inventory::unequip_item(e, crate::word_as(this), crate::word_as(removed), crate::word_as(form), crate::word_as(count), crate::word_as(reference), crate::word_as(worn_extra), crate::word_as(0u32), crate::word_as(1u32), crate::word_as(entry), crate::word_as(0u32)); words this, removed, form, count, reference, worn_extra, 0u32, 1u32, entry, 0u32);
            if e.mem.u8(removed.addr()) != 0 {
                cursor = e.get(this, InventoryChanges::changes).addr();
            } else {
                cursor = node_next(e, cursor);
            }
        }
    });
}

// Typed from 004c6ba0
pub fn find_form_type(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    form_type: u32,
    count: u32,
) -> u32 {
    find_object_by_kind(e, this, count, &mut |e, form| {
        super::record_streams::component_form_type_of(e, form) == form_type
    })
}

// Typed from 004c6d40
pub fn remove_form_type(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    form_type: u32,
    owner_flag: u8,
    count: i32,
) {
    let previous = e.get(this, InventoryChanges::weight);
    e.set(this, InventoryChanges::previous_weight, previous);
    let none = e.global::<f32>(MINUS_ONE_FLOAT);
    e.set(this, InventoryChanges::weight, none);
    let mut count = count;
    e.with_stack(8, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        e.mem.set_u32(slot.addr() + 4, 0);
        while count > 0 {
            let form = typed_call!(
                crate::forms::FAMILY,
                0x004c_6ba0,
                crate::forms::inventory_stacks::find_form_type(e, this, form_type, slot.addr() + 4)
            );
            let mut taken = e.mem.u32(slot.addr() + 4) as i32;
            if taken > count {
                taken = count;
            }
            e.mem.set_u32(slot.addr() + 4, taken as u32);
            {
                engine_core::typed_call!(crate::forms::FAMILY, 0x004c_37d0, crate::forms::actor_inventory::remove_items(e, crate::word_as(this), crate::word_as(0), crate::word_as(form), crate::word_as(owner_flag), crate::word_as(taken), crate::word_as(0), crate::word_as(0), crate::word_as(0), crate::word_as(0), crate::word_as(0), crate::word_as(1), crate::word_as(0), crate::word_as(0)); inline)
            };
            count -= taken;
        }
    });
}

// Typed from 004c6dd0
#[allow(clippy::too_many_arguments)] // The exe's signature: `this` and six words on the stack (`RET 0x18`).
pub fn inventory_changes_drop_item_into_world(
    e: &mut Engine,
    _this: Ptr<InventoryChanges>,
    actor: u32,
    form: u32,
    count: i32,
    reference: u32,
    position: u32,
    rotation: u32,
) -> u32 {
    e.with_stack(0x80, |e, frame| {
        let base = frame.addr();


        let pos = base;
        let actor_rotation = base + 0x10;
        let matrix = base + 0x20;
        let vector = base + 0x50;
        let product = base + 0x60;
        let rotation_copy = base + 0x70;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, pos));
        if position != 0 {
            for i in 0..3 {
                let word = e.mem.u32(position + 4 * i);
                e.mem.set_u32(pos + 4 * i, word);
            }
        } else {
            let actor_pos = e.vcall(actor, 0x1f4, &args![]).u32();
            for i in 0..3 {
                let word = e.mem.u32(actor_pos + 4 * i);
                e.mem.set_u32(pos + 4 * i, word);
            }
            let actor_rot = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0043_0830, crate::extra_data::objects::angles_of(e, crate::word_as(actor)));
            for i in 0..3 {
                let word = e.mem.u32(actor_rot + 4 * i);
                e.mem.set_u32(actor_rotation + 4 * i, word);
            }
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
            let x = e.mem.f32(actor_rotation);
            let y = e.mem.f32(actor_rotation + 4);
            let z = e.mem.f32(actor_rotation + 8);
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9540, crate::nimain::matrix3::from_euler_angles_xyz(e, crate::word_as(matrix), crate::word_as(x), crate::word_as(y), crate::word_as(z)); registers matrix, x, y, z);
            let offset_z = e.global::<f32>(DROP_OFFSET_Z);
            let offset_y = e.global::<f32>(DROP_OFFSET_Y);
            typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, vector, 0.0f32, offset_y, offset_z)
            );
            let moved = e
                .call(MATRIX_TIMES_VECTOR, &args![matrix, product, vector])
                .u32();
            engine_core::typed_call!(crate::pathing::FAMILY, 0x0063_c8a0, crate::pathing::point::add_to(e, crate::word_as(pos), crate::word_as(moved)));
        }
        let rotation_source = if rotation != 0 {
            rotation
        } else if actor != 0 {
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0043_0830, crate::extra_data::objects::angles_of(e, crate::word_as(actor)))
        } else {
            DEFAULT_ROTATION
        };
        for i in 0..3 {
            let word = e.mem.u32(rotation_source + 4 * i);
            e.mem.set_u32(rotation_copy + 4 * i, word);
        }


        let placed_in = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(e, crate::word_as(actor)));
        let cell = engine_core::typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(actor)));
        let manager = e.global::<u32>(GAME_DATA_MANAGER_GLOBAL);
        let placed = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_98a0, crate::forms::plugin_loading::place_reference_in_world(e, crate::word_as(manager), crate::word_as(form), crate::word_as(pos), crate::word_as(rotation_copy), crate::word_as(cell), crate::word_as(placed_in), crate::word_as(reference), crate::word_as(0u32), crate::word_as(0u32)))).u32();
        if count > 1 {
            let list = reference_extra_list(e, placed);
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(list), crate::word_as(u32::from(low_half(word_of(count))))); words list, u32::from(low_half(word_of(count))));
        }
        e.vcall(placed, 0x48, &args![0x400u32]);
        placed
    })
}

// Typed from 004c7300
pub fn loaded_ammunition(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    actor: u32,
    found: u32,
) -> u32 {
    e.mem.set_u8(found, 0);
    if actor == 0 {
        return 0;
    }
    let ammo_list = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_4a40,
        crate::forms::component_queries::query_argument_2(e, crate::word_as(actor + 0xa4))
    );
    let mut fallback = 0u32;
    if ammo_list != 0 {
        let mut index = 0u32;
        let first_added = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, ammo_list));
        let mut node = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0050_0940,
            crate::scripts::run::plus_18(e, crate::word_as(ammo_list))
        );
        while node != 0 && node_item(e, node) != 0 {
            let ammo = node_item(e, node);
            e.mem.set_u8(found, 1);
            if typed_call!(crate::dispatch::FAMILY, 0x004c_8f30, crate::dispatch::refs::item_count(e,crate::word_as(this),crate::word_as(ammo)); inline)
                > 0
            {
                if index < first_added {
                    fallback = ammo;
                } else {
                    return ammo;
                }
            }
            node = node_next(e, node);
            index += 1;
        }
    }
    if fallback != 0 {
        return fallback;
    }
    let single = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_4a00,
        crate::forms::component_queries::query_argument(e, crate::word_as(actor + 0xa4))
    );
    if single != 0 {
        e.mem.set_u8(found, 1);
        if typed_call!(crate::dispatch::FAMILY, 0x004c_8f30, crate::dispatch::refs::item_count(e,crate::word_as(this),crate::word_as(single)); inline)
            > 0
        {
            return single;
        }
    }
    0
}

// Typed from 004c8c10
pub fn worn_item_at_slot(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    slot: i32,
    armor_only: u8,
) -> u32 {
    with_scope_guard(e, 0x175a, |e| {
        let mut node = e.get(this, InventoryChanges::changes).addr();
        let result = 0u32;
        while node != 0 && node_item(e, node) != 0 {
            let item = node_item(e, node);
            if item != 0 {
                let mut extra_node = e.mem.u32(item);
                let mut worn_extra = 0u32;
                let mut found = false;
                if {
                    let parameters = args![Ptr::<()>::new(item)];
                    e.inline_helper().call(0x004b_cb70, &parameters).bool()
                } && entry_number(e, item) < 0
                {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004b_e3d0,
                        crate::forms::inventory_stacks::item_change_set_worn(
                            e,
                            Ptr::new(item),
                            0,
                            0,
                            1
                        )
                    );
                }
                while extra_node != 0 && node_item(e, extra_node) != 0 && !found {
                    worn_extra = node_item(e, extra_node);
                    if engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8ab0, crate::extra_data::access::worn(e, crate::word_as(worn_extra), false); words worn_extra, 0u32)
                    {
                        if slot == 5 {
                            let form =
                                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                            if super::record_streams::component_form_type_of(e, form) == 0x28 {
                                found = true;
                            }
                        } else {
                            let form =
                                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                            let biped = engine_core::typed_call!(
                                crate::forms::FAMILY,
                                0x0048_0db0,
                                crate::forms::biped::model_of(e, crate::word_as(form))
                            )
                            .addr();
                            if slot < 0 || (slot > 1 && slot != 10) {
                                if biped != 0
                                    && engine_core::typed_call!(
                                        crate::forms::FAMILY,
                                        0x0048_0af0,
                                        crate::forms::biped::fills_slot(
                                            e,
                                            crate::word_as(biped),
                                            crate::word_as(slot),
                                            crate::word_as(0u32),
                                            crate::word_as(0u32)
                                        )
                                    )
                                {
                                    found = true;
                                }
                            } else {
                                let form = typed_call!(
                                    leaf::FAMILY,
                                    0x0044_ddc0,
                                    leaf::word_at_8(e, item)
                                );
                                let list = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_5020, crate::forms::bgsbipedmodellist::bgs_biped_model_list_get_form_as_biped_model_list(e, crate::word_as(form))).addr();
                                if biped != 0
                                    && engine_core::typed_call!(
                                        crate::forms::FAMILY,
                                        0x0048_0af0,
                                        crate::forms::biped::fills_slot(
                                            e,
                                            crate::word_as(biped),
                                            crate::word_as(slot),
                                            crate::word_as(0u32),
                                            crate::word_as(list)
                                        )
                                    )
                                {
                                    found = true;
                                }
                            }
                        }
                    }
                    extra_node = node_next(e, extra_node);
                }
                if found {
                    if armor_only != 0 {
                        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                        if super::record_streams::component_form_type_of(e, form) != 0x18 {
                            return result;
                        }
                    }
                    let worn_item = new_default_item_change(e);
                    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                    e.mem.set_u32(worn_item + 8, form);
                    ensure_extra_list(e, worn_item);
                    let head = e.mem.u32(worn_item);
                    list_call_with_item(e, LIST_ADD, head, worn_extra);
                    let count = engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8770,
                        crate::extra_data::access::count(e, crate::word_as(worn_extra))
                    ) as i16 as i32;
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x006e_cd40,
                        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                            e,
                            crate::word_as(worn_item),
                            crate::word_as(count)
                        )
                    );
                    return worn_item;
                }
            }
            node = node_next(e, node);
        }
        result
    })
}

// Typed from 004ca1a0
pub fn clear_fast_iterator(e: &mut Engine, this: u32) {
    let list = e.mem.u32(this);
    if list != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
        let list = e.mem.u32(this);
        if list != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
            );
        }
        e.mem.set_u32(this, 0);
    }
}

// Typed from 004cafe0
pub fn inventory_changes_get_best_food(e: &mut Engine, this: Ptr<InventoryChanges>) -> u32 {
    with_scope_guard(e, 0x1afa, |e| {
        let mut alchemy = 0u32;
        let container = typed_call!(crate::dispatch::FAMILY, 0x004b_ffb0, crate::dispatch::refs::container_of(e,crate::word_as(this)); inline);
        let mut node = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(container))
        );
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let object = node_item(e, node);
            let form = e.mem.u32(object + 4);

            let selected = food_form(e, form, true, &mut alchemy);
            if selected != 0 {
                let entry = typed_call!(crate::dispatch::FAMILY, 0x004b_fba0, crate::dispatch::refs::entry_for(e,crate::word_as(this),crate::word_as(selected),crate::word_as(1),crate::word_as(0)); inline);
                let counted = entry == 0 || {
                    let object = node_item(e, node);
                    entry_number(e, entry).wrapping_add(e.mem.u32(object) as i32) != 0
                };
                if counted {
                    if entry == 0 {
                        return new_item_change(e, selected, 0);
                    }
                    return entry;
                }
            }
            node = node_next(e, node);
        }
        let mut node = e.get(this, InventoryChanges::changes).addr();
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let item_slot = node_item(e, node);
            let form = e.mem.u32(item_slot + 8);
            let selected = food_form(e, form, false, &mut alchemy);
            if selected != 0 {
                let container = typed_call!(crate::dispatch::FAMILY, 0x004b_ffb0, crate::dispatch::refs::container_of(e,crate::word_as(this)); inline);
                if !e
                    .call(CONTAINER_HAS_FORM, &args![container, selected])
                    .bool()
                {
                    let item = node_item(e, node);
                    if entry_number(e, item) > 0 {
                        return item;
                    }
                }
            }
            node = node_next(e, node);
        }
        0
    })
}

// Typed from 004cb320
pub fn inventory_changes_get_gold_amount(e: &mut Engine, this: Ptr<InventoryChanges>) -> i32 {
    let mut gold = 0i32;
    let container = typed_call!(crate::dispatch::FAMILY, 0x004b_ffb0, crate::dispatch::refs::container_of(e,crate::word_as(this)); inline);
    let mut node = if container != 0 {
        engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(container))
        )
    } else {
        0
    };
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let object = node_item(e, node);
        let form = e.mem.u32(object + 4);
        if form != 0
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_1f10,
                crate::forms::methods::tes_container_is_gold(e, crate::word_as(form))
            )
        {
            let entry = typed_call!(crate::dispatch::FAMILY, 0x004b_fba0, crate::dispatch::refs::entry_for(e,crate::word_as(this),crate::word_as(form),crate::word_as(1),crate::word_as(0)); inline);
            let object = node_item(e, node);
            let count = e.mem.u32(object) as i32;
            if entry != 0 {
                gold = entry_number(e, entry)
                    .wrapping_add(count)
                    .wrapping_add(gold);
            } else {
                gold = gold.wrapping_add(count);
                if gold < 0 {
                    gold = gold.wrapping_mul(-1);
                }
            }
        }
        node = node_next(e, node);
    }
    let mut node = e.get(this, InventoryChanges::changes).addr();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item_slot = node_item(e, node);
        let form = e.mem.u32(item_slot + 8);
        if form != 0
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_1f10,
                crate::forms::methods::tes_container_is_gold(e, crate::word_as(form))
            )
        {
            let item = node_item(e, node);
            let counts = container == 0 || {
                !engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_1eb0,
                    crate::forms::record_values::tescontainer_test_offset(
                        e,
                        crate::word_as(container),
                        crate::word_as(form)
                    )
                ) && entry_number(e, item) > 0
            };
            if counts {
                gold = entry_number(e, item).wrapping_add(gold);
            }
        }
        node = node_next(e, node);
    }
    gold
}

// Typed from 004cb5f0
pub fn inventory_changes_remove_stolen_items(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    actor: u32,
    target: u32,
    owner_filter: u32,
) {
    let mut owner_filter = owner_filter;
    let mut node = e.get(this, InventoryChanges::changes).addr();
    loop {
        if node == 0 || typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            return;
        }
        let saved_next = node_next(e, node);
        let item = node_item(e, node);
        let mut done = false;
        let skip = item == 0 || entry_number(e, item) <= 0 || {
            let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
            e.vcall(form, 0x94, &args![]).bool()
        };
        if skip {
            node = reseat_node(e, this, node, saved_next);
            continue;
        }
        let mut extra_list = e.mem.u32(item);
        let taken_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
        let mut victim = 0u32;
        if e.vcall(target, 0x100, &args![]).bool() {
            victim = target;
        }
        if extra_list == 0 || node_item(e, extra_list) == 0 {
            node = reseat_node(e, this, node, saved_next);
            continue;
        }
        while extra_list != 0 && node_item(e, extra_list) != 0 && !done {
            let following = node_next(e, extra_list);
            let extra = node_item(e, extra_list);
            let mut merge_all = false;
            let owner = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8660,
                crate::extra_data::access::ownership(e, crate::word_as(extra))
            );
            let mut faction = 0u32;
            let mut actor_base = 0u32;
            if owner != 0 {
                if super::record_streams::component_form_type_of(e, owner) == 8 {
                    actor_base = owner;
                } else {
                    faction = owner;
                }
            }
            if owner_filter == 0
                || owner_filter
                    == engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8660,
                        crate::extra_data::access::ownership(e, crate::word_as(extra))
                    )
            {
                if victim != 0 && owner_filter == 0 {
                    owner_filter =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, victim));
                }
                let owner = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8660,
                    crate::extra_data::access::ownership(e, crate::word_as(extra))
                );
                if owner != 0
                    && owner != actor
                    && (victim == 0
                        || typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, victim))
                            == faction
                        || engine_core::typed_call!(
                            crate::ai::FAMILY,
                            0x008b_8e90,
                            crate::ai::movement::is_in_faction(
                                e,
                                crate::word_as(victim),
                                crate::word_as(actor_base)
                            )
                        ))
                {
                    let list = e.mem.u32(item);
                    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x005a_e380,
                        crate::ai::vats::vats_get_count(e, crate::word_as(list))
                    ))
                    .u32()
                        <= 1
                    {
                        done = true;
                    } else {
                        merge_all = true;
                    }
                    if owner_filter != 0 {
                        announce_removed_item(e, taken_form, extra);
                    }
                    let held = engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8770,
                        crate::extra_data::access::count(e, crate::word_as(extra))
                    ) as i16 as i32;
                    {
                        engine_core::typed_call!(crate::forms::FAMILY, 0x004c_37d0, crate::forms::actor_inventory::remove_items(e, crate::word_as(this), crate::word_as(actor), crate::word_as(taken_form), crate::word_as(0), crate::word_as(held), crate::word_as(extra), crate::word_as(0), crate::word_as(target), crate::word_as(0), crate::word_as(0), crate::word_as(1), crate::word_as(0), crate::word_as(0)); inline)
                    };
                    node = e.get(this, InventoryChanges::changes).addr();
                }
            }
            if done {
                node = e.get(this, InventoryChanges::changes).addr();
                extra_list = 0;
            } else if merge_all {
                extra_list = e.mem.u32(item);
            } else {
                let next = node_next(e, extra_list);
                extra_list = if following == next {
                    following
                } else {
                    e.mem.u32(item)
                };
                if extra_list == 0 {
                    node = reseat_node(e, this, node, saved_next);
                }
            }
        }
    }
}

// Typed from 004cba70
pub fn leveled_item_form(e: &mut Engine, this: Ptr<InventoryChanges>, leveled: u32) -> u32 {
    let mut result = 0u32;
    if leveled == 0 {
        return result;
    }
    let container = typed_call!(crate::dispatch::FAMILY, 0x004b_ffb0, crate::dispatch::refs::container_of(e,crate::word_as(this)); inline);
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(container))
    );
    let mut position = 0i32;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let object = node_item(e, node);
        let form = e.mem.u32(object + 4);
        let lev_item = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(TYPE_TES_BOUND_OBJECT),
                crate::word_as(TYPE_TES_LEV_ITEM),
                0u32
            )
        );
        if lev_item != 0 && lev_item == leveled {
            break;
        }
        if lev_item != 0 {
            position += 1;
        }
        node = node_next(e, node);
    }
    let mut node = e.get(this, InventoryChanges::changes).addr();
    while node != 0
        && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
        && node_item(e, node) != 0
    {
        let item = node_item(e, node);
        if item != 0 {
            let mut cursor = e.mem.u32(item);
            while cursor != 0 && node_item(e, cursor) != 0 {
                let extra = node_item(e, cursor);
                if extra != 0
                    && engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_d360,
                        crate::extra_data::packages::leveled_item_index(e, crate::word_as(extra))
                    ) == position
                {
                    result = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                    break;
                }
                cursor = node_next(e, cursor);
            }
        }
        node = node_next(e, node);
    }
    result
}

// Typed from 004cd9c0
pub fn inventory_changes_duplicate_all_items(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    flag: u32,
    reference: u32,
) {
    if reference == 0 || flag == 0 {
        return;
    }
    let destination = {
        let parameters = args![reference];
        e.inline_helper().call(0x004b_f220, &parameters).u32()
    };
    if destination == 0 {
        return;
    }
    let container = typed_call!(crate::dispatch::FAMILY, 0x004b_ffb0, crate::dispatch::refs::container_of(e,crate::word_as(this)); inline);
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(container))
    );
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let object = node_item(e, node);
        let form = e.mem.u32(object + 4);
        let object = node_item(e, node);
        let object_form = e.mem.u32(object + 4);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(object_form),
                0u32,
                crate::word_as(TYPE_TES_BOUND_OBJECT),
                crate::word_as(TYPE_TES_LEV_ITEM),
                0u32
            )
        );
        if form != 0 {
            let container = typed_call!(crate::dispatch::FAMILY, 0x004b_ffb0, crate::dispatch::refs::container_of(e,crate::word_as(this)); inline);
            let in_container = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_2a90,
                crate::forms::record_values::tes_container_get_object_count(
                    e,
                    crate::word_as(container),
                    crate::word_as(form)
                )
            );
            let entry = typed_call!(crate::dispatch::FAMILY, 0x004b_fba0, crate::dispatch::refs::entry_for(e,crate::word_as(this),crate::word_as(form),crate::word_as(1),crate::word_as(0)); inline);
            let magnitude = in_container.wrapping_abs();
            let total = if entry == 0 {
                magnitude
            } else {
                entry_number(e, entry).wrapping_add(magnitude)
            };
            if total > 0 {
                let new_item;
                if engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0048_26d0,
                    crate::cell_refs::script::form_script(e, crate::word_as(form))
                ) == 0
                {
                    new_item = new_item_change(e, form, total as u32);
                    copy_lists_for_duplicate(e, entry, new_item, false);
                } else {
                    let cloned = clone_form_without_script(e, form);
                    let mut count = in_container;
                    if entry != 0 {
                        count = entry_number(e, entry).wrapping_add(count);
                    }
                    new_item = new_item_change(e, cloned, count as u32);
                    copy_lists_for_duplicate(e, entry, new_item, true);
                }
                {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x004c_3380, crate::forms::actor_inventory::merge_changes(e, crate::word_as(Ptr::<()>::new(destination)), crate::word_as(new_item), crate::word_as(1)); inline);
                };
            }
        }
        node = node_next(e, node);
    }
    let mut node = e.mem.u32(this.addr());
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let entry = node_item(e, node);
        if entry != 0 && entry_number(e, entry) > 0 {
            let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
            typed_call!(
                crate::forms::FAMILY,
                0x004b_cd10,
                crate::forms::inventory_stacks::item_change_remove_leveled_item_extra(
                    e,
                    Ptr::new(entry)
                )
            );
            let new_item;
            if {
                let parameters = args![Ptr::<()>::new(entry)];
                e.inline_helper().call(0x004b_de40, &parameters).u32()
            } == 0
            {
                let number = entry_number(e, entry);
                new_item = new_item_change(e, form, number as u32);
                copy_lists_for_duplicate(e, entry, new_item, false);
            } else {
                let entry_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
                let cloned = clone_form_without_script(e, entry_form);
                let number = entry_number(e, entry);
                new_item = new_item_change(e, cloned, number as u32);
                copy_lists_for_duplicate(e, entry, new_item, true);
            }
            {
                engine_core::typed_call!(crate::forms::FAMILY, 0x004c_3380, crate::forms::actor_inventory::merge_changes(e, crate::word_as(Ptr::<()>::new(destination)), crate::word_as(new_item), crate::word_as(1)); inline);
            };
        }
        node = node_next(e, node);
    }
}

// Typed from 004cfe20
pub fn lookup_by_form_id(e: &mut Engine, this: Ptr<InventoryChanges>, form_id: u32) -> bool {
    let mut total = 0i32;
    let container = typed_call!(crate::dispatch::FAMILY, 0x004b_ffb0, crate::dispatch::refs::container_of(e,crate::word_as(this)); inline);
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(container))
    );
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let object = node_item(e, node);
        let form = e.mem.u32(object + 4);
        if form != 0 && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form)) == form_id
        {
            let entry = typed_call!(crate::dispatch::FAMILY, 0x004b_fba0, crate::dispatch::refs::entry_for(e,crate::word_as(this),crate::word_as(form),crate::word_as(1),crate::word_as(0)); inline);
            let object = node_item(e, node);
            let count = e.mem.u32(object) as i32;
            if count < 0 {
                return true;
            }
            if entry != 0 && entry_number(e, entry).wrapping_add(count) != 0 {
                total = entry_number(e, entry)
                    .wrapping_add(count)
                    .wrapping_add(total);
            } else {
                total = total.wrapping_add(count);
            }
            if total > 0 {
                return true;
            }
        }
        node = node_next(e, node);
    }
    let mut node = e.mem.u32(this.addr());
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = node_item(e, node);
        let mut cursor = e.mem.u32(item);
        while cursor != 0 && node_item(e, cursor) != 0 {
            let extra = node_item(e, cursor);
            if extra != 0
                && engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_c8d0,
                    crate::extra_data::cell_data::reference_pointer(e, crate::word_as(extra))
                ) != 0
            {
                let reference = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_c8d0,
                    crate::extra_data::cell_data::reference_pointer(e, crate::word_as(extra))
                );
                if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference)) == form_id
                {
                    return true;
                }
            }
            cursor = node_next(e, cursor);
        }
        node = node_next(e, node);
    }
    false
}

// Typed from 004d0360
pub fn find_script_on_form(e: &mut Engine, this: Ptr<InventoryChanges>) -> bool {
    let mut found = false;
    let container = typed_call!(crate::dispatch::FAMILY, 0x004b_ffb0, crate::dispatch::refs::container_of(e,crate::word_as(this)); inline);
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(container))
    );
    while node != 0 && node_item(e, node) != 0 && !found {
        let object = node_item(e, node);
        let form = e.mem.u32(object + 4);
        if e.vcall(form, 0x94, &args![]).bool() {
            found = true;
            let entry = typed_call!(crate::dispatch::FAMILY, 0x004b_fba0, crate::dispatch::refs::entry_for(e,crate::word_as(this),crate::word_as(form),crate::word_as(1),crate::word_as(0)); inline);
            if entry != 0 && entry_number(e, entry).wrapping_add(e.mem.u32(object) as i32) == 0 {
                found = false;
            }
        }
        node = node_next(e, node);
    }
    if !found {
        let mut node = e.mem.u32(this.addr());
        while node != 0
            && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
            && !found
        {
            let item = node_item(e, node);
            if item != 0 {
                let form = e.mem.u32(item + 8);
                if form != 0 && e.vcall(form, 0x94, &args![]).bool() && entry_number(e, item) > 0 {
                    found = true;
                }
            }
            node = node_next(e, node);
        }
    }
    found
}

// Typed from 004d0490
pub fn find_scripted_item(e: &mut Engine, this: Ptr<InventoryChanges>) -> bool {
    e.with_stack(0x1c, |e, map| {
        engine_core::typed_call!(crate::forms::FAMILY, 0x004d_4de0, crate::forms::operations::inventorychanges_construct(e, crate::word_as(map), 0x25u32));
        let mut found = false;
        let container = typed_call!(crate::dispatch::FAMILY, 0x004b_ffb0, crate::dispatch::refs::container_of(e,crate::word_as(this)); inline);
        let mut node = engine_core::typed_call!(engine_core::typed::shared::FAMILY, 0x0071_7e50, engine_core::typed::shared::address_plus_4(e, crate::word_as(container)));
        while node != 0
            && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
            && !found
        {
            let object = node_item(e, node);
            let form = e.mem.u32(object + 4);
            let seen = e.with_stack(4, |e, flag| {
                e.mem.set_u8(flag.addr(), 0);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_c850, crate::cell_refs::reference_updates::tesobjectrefr_get_slot_2(e, crate::word_as(map), crate::word_as(form), crate::word_as(flag)))
            });
            if !seen {
                engine_core::typed_call!(crate::save::FAMILY, 0x0084_d310, crate::save::global_data::fn_0084d310(e, crate::word_as(map), crate::word_as(form), 1u8); words map, form, 1u32);
                if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0048_26d0, crate::cell_refs::script::form_script(e, crate::word_as(form))) != 0 {
                    found = true;
                    let entry = typed_call!(crate::dispatch::FAMILY, 0x004b_fba0, crate::dispatch::refs::entry_for(e,crate::word_as(this),crate::word_as(form),crate::word_as(1),crate::word_as(0)); inline);
                    if entry != 0
                        && entry_number(e, entry).wrapping_add(e.mem.u32(object) as i32) == 0
                    {
                        found = false;
                    }
                }
            }
            node = node_next(e, node);
        }
        if !found {
            let mut node = e.mem.u32(this.addr());
            while node != 0
                && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
                && !found
            {
                let item = node_item(e, node);
                if entry_number(e, item) != 0 {
                    let form = e.mem.u32(item + 8);
                    let seen = e.with_stack(4, |e, flag| {
                        e.mem.set_u8(flag.addr(), 0);
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_c850, crate::cell_refs::reference_updates::tesobjectrefr_get_slot_2(e, crate::word_as(map), crate::word_as(form), crate::word_as(flag)))
                    });
                    if !seen && engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0048_26d0, crate::cell_refs::script::form_script(e, crate::word_as(form))) != 0 {
                        found = true;
                    }
                }
                node = node_next(e, node);
            }
        }
        engine_core::typed_call!(crate::forms::FAMILY, 0x004d_4eb0, crate::forms::operations::inventorychanges_destruct(e, crate::word_as(map)));
        found
    })
}

// Typed from 004d0650
pub fn inventory_changes_get_inventory_item(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    form: u32,
    reference_id: u32,
) -> u32 {
    let entry = typed_call!(crate::dispatch::FAMILY, 0x004b_fba0, crate::dispatch::refs::entry_for(e,crate::word_as(this),crate::word_as(form),crate::word_as(1),crate::word_as(reference_id)); inline);
    if entry == 0 {
        let container = typed_call!(crate::dispatch::FAMILY, 0x004b_ffb0, crate::dispatch::refs::container_of(e,crate::word_as(this)); inline);
        let mut node = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(container))
        );
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let object = node_item(e, node);
            if e.mem.u32(object + 4) == form {
                let object = node_item(e, node);
                let count = e.mem.u32(object);
                return new_item_change(e, form, count);
            }
            node = node_next(e, node);
        }
        return 0;
    }
    let container = typed_call!(crate::dispatch::FAMILY, 0x004b_ffb0, crate::dispatch::refs::container_of(e,crate::word_as(this)); inline);
    let in_container = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_2a90,
        crate::forms::record_values::tes_container_get_object_count(
            e,
            crate::word_as(container),
            crate::word_as(form)
        )
    );
    let number = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry))
        .into_ret()
        .i32()
        .wrapping_add(in_container);
    let result = new_item_change(e, form, number as u32);
    let entry_lists = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
    if entry_lists != 0 {
        let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(list))
        ))
        .u32()
            != 0
        {
            if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, result)) == 0 {
                let node = new_list_node(e);
                e.mem.set_u32(result, node);
            }
            let source = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
            let first = node_item(e, source);
            if engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_d120, crate::extra_data::packages::is_default_for_container(e, crate::word_as(first), 0u8); words first, 0u32)
            {
                let mut cursor = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
                while cursor != 0 && node_item(e, cursor) != 0 {
                    let item = node_item(e, cursor);
                    let target = e.mem.u32(result);
                    list_call_with_item(e, LIST_ADD_TAIL, target, item);
                    cursor = node_next(e, cursor);
                }
            } else {
                let target = e.mem.u32(result);
                list_call_with_item(e, LIST_ADD, target, first);
            }
            return result;
        }
    }
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, result)) != 0 {
        let list = e.mem.u32(result);
        if list != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
            );
        }
        e.mem.set_u32(result, 0);
    }
    result
}

// Typed from 004d0f40
pub fn sum_inventory_value(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    include_excluded: u8,
    include_caps: u8,
) -> i32 {
    let mut total = 0i32;
    let container = typed_call!(crate::dispatch::FAMILY, 0x004b_ffb0, crate::dispatch::refs::container_of(e,crate::word_as(this)); inline);
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(container))
    );
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let object = node_item(e, node);
        let form = e.mem.u32(object + 4);
        if (include_excluded != 0 || !e.vcall(form, FORM_EXCLUDED_SLOT, &args![]).bool())
            && (include_caps != 0
                || typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form)) != 0xf)
        {
            let mut value = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_e8a0,
                crate::forms::inventory_updates::tes_value_form_get_form_value(
                    e,
                    crate::word_as(form)
                )
            );
            if value == -1 {
                value = 0;
            }
            if value != 0 {
                let entry = typed_call!(crate::dispatch::FAMILY, 0x004b_fba0, crate::dispatch::refs::entry_for(e,crate::word_as(this),crate::word_as(form),crate::word_as(1),crate::word_as(0)); inline);
                let object = node_item(e, node);
                let count = e.mem.u32(object) as i32;
                if entry == 0 {
                    total = value.wrapping_mul(count).wrapping_add(total);
                } else {
                    let number = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry))
                        .into_ret()
                        .i32()
                        .wrapping_add(count);
                    if number != 0 {
                        total = number.wrapping_mul(value).wrapping_add(total);
                    }
                }
            }
        }
        node = node_next(e, node);
    }
    let mut node = e.mem.u32(this.addr());
    while node != 0
        && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
        && node_item(e, node) != 0
    {
        let entry = node_item(e, node);
        let form = e.mem.u32(entry + 8);
        if form != 0 {
            let container = typed_call!(crate::dispatch::FAMILY, 0x004b_ffb0, crate::dispatch::refs::container_of(e,crate::word_as(this)); inline);
            let listed = container != 0
                && engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_1eb0,
                    crate::forms::record_values::tescontainer_test_offset(
                        e,
                        crate::word_as(container),
                        crate::word_as(form)
                    )
                );
            if !listed
                && (include_excluded != 0 || !e.vcall(form, FORM_EXCLUDED_SLOT, &args![]).bool())
                && (include_caps != 0
                    || typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form)) != 0xf)
            {
                let mut value = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_e8a0,
                    crate::forms::inventory_updates::tes_value_form_get_form_value(
                        e,
                        crate::word_as(form)
                    )
                );
                if value == -1 {
                    value = 0;
                }
                if value != 0
                    && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry)) != 0
                {
                    let number = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry))
                        .into_ret()
                        .i32();
                    total = number.wrapping_mul(value).wrapping_add(total);
                }
            }
        }
        node = node_next(e, node);
    }
    total
}

// Typed from 004d1380
pub fn find_leveled_position(e: &mut Engine, this: Ptr<InventoryChanges>, position: i32) -> bool {
    let mut found = false;
    let mut node = e.mem.u32(this.addr());
    while node != 0
        && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
        && node_item(e, node) != 0
        && !found
    {
        let entry = node_item(e, node);
        if entry != 0 {
            let mut cursor = e.mem.u32(entry);
            while cursor != 0 && node_item(e, cursor) != 0 {
                let extra = node_item(e, cursor);
                if extra != 0
                    && engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_d360,
                        crate::extra_data::packages::leveled_item_index(e, crate::word_as(extra))
                    ) == position
                {
                    found = true;
                }
                cursor = node_next(e, cursor);
            }
        }
        node = node_next(e, node);
    }
    found
}

// Typed from 004d1440
pub fn collect_leveled_objects(e: &mut Engine, this: Ptr<InventoryChanges>) {
    let container = typed_call!(crate::dispatch::FAMILY, 0x004b_ffb0, crate::dispatch::refs::container_of(e,crate::word_as(this)); inline);
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(container))
    );
    let mut index = 0i32;
    let owner = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
    let level = if e.vcall(owner, 0x100, &args![]).bool() {
        let owner = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0087_f9f0,
            crate::ai::actor_core_values::base_calculated_level(e, crate::word_as(owner))
        ) & 0xffff
    } else {
        let owner = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_7e10, crate::cell_refs::refr_ownership::calc_level(e, crate::word_as(owner), 1u8); words owner, 1u32)
    };
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let object = node_item(e, node);
        let mut leveled = 0u32;
        let form = e.mem.u32(object + 4);
        if form != 0
            && super::record_streams::component_form_type_of(e, form) == FORM_TYPE_LEVELED_ITEM
        {
            leveled = e.mem.u32(object + 4);
        }
        if leveled != 0 {
            if !typed_call!(
                crate::forms::FAMILY,
                0x004d_1380,
                crate::forms::inventory_stacks::find_leveled_position(e, this, index)
            ) {
                e.with_stack(0xc, |e, temporary| {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_1610, crate::forms::lifecycle::tes_container_tes_container(e, crate::word_as(temporary)));
                    let count = e.mem.u32(object);
                    let magnitude = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ec_7d40, crate::dispatch::methods::object_get_2(e, crate::word_as(count)))).u32();
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_7f70, crate::forms::leveled_list::add_to_container(e, crate::word_as(leveled + 0x30), crate::word_as(level & 0xffff), crate::word_as(magnitude), crate::word_as(temporary), crate::word_as(0u32)); words leveled + 0x30, level & 0xffff, magnitude, temporary, 0u32);
                    let third = e.mem.u32(object + 8);
                    if object != 0 && third != 0 {
                        let chance = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::facegen::FAMILY, 0x0048_8d50, crate::facegen::keyframe::get_time(e, crate::word_as(third)))).f32();
                        if chance as f64 != e.global::<f64>(ONE_DOUBLE) {
                            let chance = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::facegen::FAMILY, 0x0048_8d50, crate::facegen::keyframe::get_time(e, crate::word_as(third)))).f32();
                            e.call(CONTAINER_SCALE_COUNTS, &args![temporary, chance.to_bits()]);
                        }
                    }
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_2770, crate::forms::actor_inventory::add_to_changes(e, crate::word_as(temporary), crate::word_as(index), crate::word_as(this)));
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_1680, crate::forms::operations::tescontainer_destruct(e, crate::word_as(temporary)));
                });
            }
            index += 1;
        }
        node = node_next(e, node);
    }
}

// Typed from 004d1610
pub fn convert_container_objects(e: &mut Engine, this: Ptr<InventoryChanges>) {
    let container = typed_call!(crate::dispatch::FAMILY, 0x004b_ffb0, crate::dispatch::refs::container_of(e,crate::word_as(this)); inline);
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(container))
    );
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let object = node_item(e, node);
        node = node_next(e, node);
        let form = e.mem.u32(object + 4);
        if form != 0
            && super::record_streams::component_form_type_of(e, form) != FORM_TYPE_LEVELED_ITEM
            && e.mem.u32(object + 8) != 0
        {
            let extra = new_extra_list(e);
            let count = e.mem.u16(object) as u32;
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(extra), crate::word_as(count)); words extra, count);
            let health_form = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_72e0,
                crate::forms::record_loaders::health_component(e, crate::word_as(form))
            );
            let third = e.mem.u32(object + 8);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0040_ea20,
                crate::forms::shared_queries::apply_item_extra(e, third, extra, health_form)
            );
            let item = new_item_change(e, form, 0);
            let list = e.mem.u32(item);
            list_call_with_item(e, LIST_ADD, list, extra);
            {
                engine_core::typed_call!(crate::forms::FAMILY, 0x004c_3380, crate::forms::actor_inventory::merge_changes(e, crate::word_as(this), crate::word_as(item), crate::word_as(1)); inline);
            };
        }
    }
}

// Typed from 004d17a0
pub fn collect_leveled_extras(e: &mut Engine, this: Ptr<InventoryChanges>) {
    let owner = e.get(this, InventoryChanges::owner).addr();
    e.vcall(owner, 0x48, &args![0x0800_0000u32]);
    let mut node = e.mem.u32(this.addr());
    while node != 0
        && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
        && node_item(e, node) != 0
    {
        let entry = node_item(e, node);
        let mut inner = e.mem.u32(entry);
        while inner != 0 && node_item(e, inner) != 0 {
            let extra = node_item(e, inner);
            if extra == 0 {
                inner = node_next(e, inner);
            } else if engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8720,
                crate::extra_data::access::leveled_item(e, crate::word_as(extra))
            ) != 0
            {
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_d000,
                    crate::extra_data::packages::remove_leveled_item(e, crate::word_as(extra))
                );
                let number = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry))
                    .into_ret()
                    .i32();
                let held = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8770,
                    crate::extra_data::access::count(e, crate::word_as(extra))
                ) as i16 as i32;
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x006e_cd40,
                    crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                        e,
                        crate::word_as(entry),
                        crate::word_as(number.wrapping_sub(held))
                    )
                );
                list_call_with_item(e, LIST_REMOVE, inner, extra);
                delete_object(e, extra);
                inner = e.mem.u32(entry);
            } else {
                inner = node_next(e, inner);
            }
        }
        let lists = e.mem.u32(entry);
        if entry != 0
            && lists != 0
            && typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, lists))
            && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry)) == 0
        {
            let head = e.mem.u32(this.addr());
            list_call_with_item(e, LIST_REMOVE, head, entry);
            delete_item_change(e, entry);
            node = e.mem.u32(this.addr());
        } else {
            node = node_next(e, node);
        }
    }
}

// Typed from 004d1960
pub fn collect_scripted_stacks(e: &mut Engine, this: Ptr<InventoryChanges>) {
    let container = typed_call!(crate::dispatch::FAMILY, 0x004b_ffb0, crate::dispatch::refs::container_of(e,crate::word_as(this)); inline);
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(container))
    );
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let object = node_item(e, node);
        let form = e.mem.u32(object + 4);
        let script = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0048_26d0,
            crate::cell_refs::script::form_script(e, crate::word_as(form))
        );
        let raw_count = e.mem.u32(object);
        let mut count = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_7d40,
            crate::dispatch::methods::object_get_2(e, crate::word_as(raw_count))
        );
        if script != 0 && count > 0 {
            let mut entry = typed_call!(crate::dispatch::FAMILY, 0x004b_fba0, crate::dispatch::refs::entry_for(e,crate::word_as(this),crate::word_as(form),crate::word_as(1),crate::word_as(0)); inline);
            if entry == 0 || {
                let parameters = args![Ptr::<()>::new(entry)];
                e.inline_helper().call(0x004b_de40, &parameters).u32()
            } == 0
            {
                let mut created = false;
                if entry == 0 {
                    created = true;
                    entry = new_item_change(e, form, 0);
                }
                count -= script_lists_of_entry(e, entry, script);
                if count > 0 {
                    append_scripted_lists(e, entry, count, script);
                }
                if created {
                    {
                        engine_core::typed_call!(crate::forms::FAMILY, 0x004c_3380, crate::forms::actor_inventory::merge_changes(e, crate::word_as(this), crate::word_as(entry), crate::word_as(1)); inline);
                    };
                }
            } else if entry != 0 {
                run_script_for_lists_of_entry(e, entry, script);
            }
        }
        node = node_next(e, node);
    }
    let mut node = e.mem.u32(this.addr());
    while node != 0 && node_item(e, node) != 0 {
        let entry = node_item(e, node);
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
        let script = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0048_26d0,
            crate::cell_refs::script::form_script(e, crate::word_as(form))
        );
        let number = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry));
        let count = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_7d40,
            crate::dispatch::methods::object_get_2(e, crate::word_as(number))
        );
        if script != 0 && count > 0 {
            if entry == 0 || {
                let parameters = args![Ptr::<()>::new(entry)];
                e.inline_helper().call(0x004b_de40, &parameters).u32()
            } != 0
            {
                if entry != 0 {
                    run_script_for_lists_of_entry(e, entry, script);
                }
            } else {
                let remaining = count - script_lists_of_entry(e, entry, script);
                append_scripted_lists(e, entry, remaining, script);
            }
        }
        node = node_next(e, node);
    }
}

// Typed from 004d3660
pub fn inventory_changes_clear_all_change_items(e: &mut Engine, this: Ptr<InventoryChanges>) {
    let mut node = e.mem.u32(this.addr());
    let first_node = e.mem.u32(this.addr());
    while node != 0 && node_item(e, node) != 0 {
        let entry = node_item(e, node);
        loop {
            let lists = e.mem.u32(entry);
            if lists == 0 || node_item(e, lists) == 0 {
                break;
            }
            let extra = node_item(e, lists);
            list_pop_head(e, lists);
            let reference = if extra != 0 {
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8630,
                    crate::extra_data::access::original_reference(e, crate::word_as(extra))
                )
            } else {
                0
            };
            if reference == 0 {
                continue;
            }
            if engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d310,
                crate::cell_refs::script::has_container(e, crate::word_as(reference))
            ) == 0
            {
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8600,
                    crate::extra_data::access::remove_original_reference(e, crate::word_as(extra))
                );
                if engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8800,
                    crate::extra_data::access::script(e, crate::word_as(extra))
                ) == 0
                {
                    delete_object(e, extra);
                }
                continue;
            }
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8600,
                crate::extra_data::access::remove_original_reference(e, crate::word_as(extra))
            );
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_fe20,
                crate::cell_refs::extra_list::items_in_list(e, crate::word_as(extra))
            ))
            .u32()
                < 2
                && engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8770,
                    crate::extra_data::access::count(e, crate::word_as(extra))
                ) as i16
                    != 0
            {
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_af10,
                    crate::extra_data::setters::remove_count(e, crate::word_as(extra))
                );
            }
            let lists = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
            list_call_with_item(e, LIST_REMOVE, lists, extra);
            let mut unlisted = true;
            let reference_extras = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(reference)
                )
            );
            let changes = e
                .call(EXTRA_GET_CONTAINER_CHANGES, &args![reference_extras])
                .u32();
            unlisted = lists_hold_no(e, changes, entry, extra, unlisted);
            let player = e.global::<u32>(PLAYER_GLOBAL);
            let player_extras = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(player)
                )
            );
            let changes = e
                .call(EXTRA_GET_CONTAINER_CHANGES, &args![player_extras])
                .u32();
            unlisted = lists_hold_no(e, changes, entry, extra, unlisted);
            if unlisted {
                delete_object(e, extra);
            }
        }
        list_call_with_item(e, LIST_REMOVE, first_node, entry);
        delete_item_change(e, entry);
        node = first_node;
    }
}

// Typed from 004d3960
pub fn inventory_save_size(e: &mut Engine, this: Ptr<InventoryChanges>) -> u16 {
    let save = save_load_game(e);
    let mut size: u16 = 0;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_2110,
        crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
            e,
            crate::word_as(save)
        )
    ) {
        size = size.wrapping_add(4);
        size = size.wrapping_add(2);
    }
    size = size.wrapping_add(2);
    let mut cursor = e.mem.u32(this.addr());
    while cursor != 0 {
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, cursor)) {
            break;
        }
        let entry = node_item(e, cursor);
        if entry != 0 {
            size = size.wrapping_add(typed_call!(
                crate::forms::FAMILY,
                0x004b_e5a0,
                crate::forms::inventory_stacks::stack_save_size(e, Ptr::new(entry))
            ));
        }
        cursor = node_next(e, cursor);
    }
    if save_size_logging(e) {
        let current = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(save))
        );
        log_save_size(e, size as u32, current, 0x284e, (0x0101_2cb0, 0x0101_2c78));
    }
    size
}

// Typed from 004d3ab0
pub fn save_entries(e: &mut Engine, this: Ptr<InventoryChanges>) {
    let save = save_load_game(e);
    let mut start = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(save))
    );
    if save_size_logging(e) {
        start = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(save))
        );
    }

    e.with_stack(0xc, |e, locals| {
        let (tag, length_slot, count_slot) = (locals.addr(), locals.addr() + 4, locals.addr() + 8);
        e.mem.set_u16(length_slot, 0);
        let mut block = 0u32;
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0086_2110,
            crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
                e,
                crate::word_as(save)
            )
        ) {
            e.mem.set_u32(tag, 0x424c_4f4b);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79b0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy(
                    e,
                    crate::word_as(save),
                    crate::word_as(tag),
                    4u32
                )
            );
            block = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(save))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79b0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy(
                    e,
                    crate::word_as(save),
                    crate::word_as(length_slot),
                    2u32
                )
            );
        }
        e.mem.set_u16(count_slot, 0);
        let count_position = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(save))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(save),
                crate::word_as(count_slot),
                2u32
            )
        );
        let mut cursor = e.mem.u32(this.addr());
        while cursor != 0 {
            if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, cursor)) {
                break;
            }
            let entry = node_item(e, cursor);
            if entry != 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x004b_e6f0,
                    crate::forms::inventory_stacks::write_stack_block(e, Ptr::new(entry))
                );
                let count = e.mem.u16(count_slot);
                e.mem.set_u16(count_slot, count.wrapping_add(1));
            }
            cursor = node_next(e, cursor);
        }
        let count = e.mem.u16(count_slot);
        e.mem.set_u16(count_position, count);
        if save_size_logging(e) {
            let end = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(save))
            );
            let current = engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x004f_d3e0,
                crate::multibound::getters::world_space(e, crate::word_as(save))
            );
            log_save_size(
                e,
                end.wrapping_sub(start),
                current,
                0x286a,
                (0x0101_53a0, 0x0101_536c),
            );
        }
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0086_2110,
            crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
                e,
                crate::word_as(save)
            )
        ) {
            let end = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(save))
            );
            if end > block.wrapping_add(0xffff) {
                e.call(
                    SAVE_LOAD_LOG,
                    &args![0x0101_5318u32, SOURCE_FILE_NAME, 0x286au32],
                );
            }
            e.mem.set_u16(block, low_half(end.wrapping_sub(block)));
        }
    });
}

// Typed from 004d4090
pub fn save_inventory_buffer(e: &mut Engine, this: Ptr<InventoryChanges>, buffer: u32) {
    with_buffer_modes(e, buffer, false, |e| {
        let mut written = 0u32;
        let start = engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5f20,
            crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
        );
        let mut cursor = e.mem.u32(this.addr());
        while cursor != 0 {
            let entry = node_item(e, cursor);
            if entry != 0 {
                {
                    let parameters = args![Ptr::<()>::new(entry), buffer];
                    e.inline_helper().call(0x004b_ed60, &parameters);
                };
                written += 1;
            }
            cursor = node_next(e, cursor);
        }
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5ff0,
            crate::save::savegame_buffer::finish_variable_value(
                e,
                crate::word_as(buffer),
                crate::word_as(written),
                crate::word_as(start)
            )
        );
    });
}

// Typed from 004d4160
pub fn load_inventory_buffer(e: &mut Engine, this: Ptr<InventoryChanges>, buffer: u32) {
    with_buffer_modes(e, buffer, true, |e| {
        let entries = engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4a60,
            crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
        );
        for _ in 0..entries {
            let mut item = new_empty_item_change(e);
            typed_call!(
                crate::forms::FAMILY,
                0x004b_ee00,
                crate::forms::inventory_stacks::load_stack_buffer(e, Ptr::new(item), buffer)
            );
            if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item)) == 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x004b_c780,
                    crate::forms::inventory_stacks::item_change_delete_all_extra(e, Ptr::new(item))
                );
                delete_item_change(e, item);
                item = 0;
            }
            let list = e.mem.u32(this.addr());
            list_call_with_item(e, LIST_ADD, list, item);
        }
    });
}

// Typed from 004d42f0
pub fn after_buffer_load(e: &mut Engine, this: Ptr<InventoryChanges>, buffer: u32) {
    with_buffer_modes(e, buffer, true, |e| {
        let mut cursor = e.mem.u32(this.addr());
        while cursor != 0 {
            let entry = node_item(e, cursor);
            if entry != 0 {
                {
                    let parameters = args![Ptr::<()>::new(entry), buffer];
                    e.inline_helper().call(0x004b_ef60, &parameters);
                };
            }
            cursor = node_next(e, cursor);
        }
    });
}

// Typed from 004d4530
pub fn visit_item_stacks(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    callback: u32,
    user_data: u32,
    flags: u32,
) -> i32 {
    let mut offered = 0i32;
    let container = typed_call!(crate::dispatch::FAMILY, 0x004b_ffb0, crate::dispatch::refs::container_of(e,crate::word_as(this)); inline);
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(container))
    );
    while node != 0 {
        let object = node_item(e, node);
        node = node_next(e, node);
        if object == 0 {
            continue;
        }
        let object_form = e.mem.u32(object + 4);
        if typed_call!(crate::dispatch::FAMILY, 0x004b_fba0, crate::dispatch::refs::entry_for(e,crate::word_as(this),crate::word_as(object_form),crate::word_as(1),crate::word_as(0)); inline)
            != 0
        {
            continue;
        }
        if flags & 1 != 0 && skipped_by_item_filter(e, object_form) {
            continue;
        }
        let stop = e.with_stack(0xc, |e, item| {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0076_b630,
                crate::forms::lifecycle::item_change_item_change_ov3(
                    e,
                    crate::word_as(Ptr::<()>::new(item.addr()))
                )
            );
            let count = e.mem.u32(object);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x006e_cd40,
                crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                    e,
                    crate::word_as(item),
                    crate::word_as(count)
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_3550,
                crate::cell_refs::extra_list::set_next(
                    e,
                    crate::word_as(item),
                    crate::word_as(object_form)
                )
            );
            offered += 1;
            let stop = e.call(callback, &args![item, user_data]).u8() != 0;
            typed_call!(
                crate::forms::FAMILY,
                0x004b_c5f0,
                crate::forms::inventory_stacks::release_extra_list(e, Ptr::new(item.addr()))
            );
            stop
        });
        if stop {
            return offered;
        }
    }
    let mut node = e.mem.u32(this.addr());
    while node != 0 {
        let entry = node_item(e, node);
        node = node_next(e, node);
        if entry == 0 {
            continue;
        }
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
        if flags & 1 != 0 && skipped_by_item_filter(e, form) {
            continue;
        }
        let container = typed_call!(crate::dispatch::FAMILY, 0x004b_ffb0, crate::dispatch::refs::container_of(e,crate::word_as(this)); inline);
        let held = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_2a90,
            crate::forms::record_values::tes_container_get_object_count(
                e,
                crate::word_as(container),
                crate::word_as(form)
            )
        );
        let number = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry))
            .into_ret()
            .i32()
            .wrapping_add(held);
        if number == 0 {
            continue;
        }
        let stop = e.with_stack(0xc, |e, item| {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0076_b630,
                crate::forms::lifecycle::item_change_item_change_ov3(
                    e,
                    crate::word_as(Ptr::<()>::new(item.addr()))
                )
            );
            let lists = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
            e.mem.set_u32(item.addr(), lists);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x006e_cd40,
                crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                    e,
                    crate::word_as(item),
                    crate::word_as(number)
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_3550,
                crate::cell_refs::extra_list::set_next(
                    e,
                    crate::word_as(item),
                    crate::word_as(form)
                )
            );
            offered += 1;
            let stop = e.call(callback, &args![item, user_data]).u8() != 0;

            e.mem.set_u32(item.addr(), 0);
            typed_call!(
                crate::forms::FAMILY,
                0x004b_c5f0,
                crate::forms::inventory_stacks::release_extra_list(e, Ptr::new(item.addr()))
            );
            stop
        });
        if stop {
            return offered;
        }
    }
    offered
}

// Typed from 004d4e40
pub fn build_form_map(e: &mut Engine, this: Ptr<NiTMap>, size: u32) -> Ptr<NiTMap> {
    e.mem.set_u32(this.addr(), NI_MAP_BASE_VTABLE);
    e.set(this, NiTMap::m_uiHashSize, size);
    e.set(this, NiTMap::m_uiCount, 0);
    let bytes = size.wrapping_shl(2);
    let table = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(bytes))
    ))
    .u32();
    e.set(this, NiTMap::m_ppkHashTable, table);
    let table = e.get(this, NiTMap::m_ppkHashTable);
    let bytes = e.get(this, NiTMap::m_uiHashSize).wrapping_shl(2);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(table),
            crate::word_as(0u32),
            crate::word_as(bytes)
        )
    );
    this
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004b_c5f0, release_extra_list(Ptr<ItemChange>)),
        entry!(
            0x004b_c650,
            copy_item_change(Ptr<ItemChange>, Ptr<ItemChange>) -> Ptr<ItemChange>
        ),
        entry!(0x004b_c780, item_change_delete_all_extra(Ptr<ItemChange>)),
        entry!(
            0x004b_c810,
            share_extra_lists(Ptr<ItemChange>, Ptr<ItemChange>)
        ),
        entry!(
            0x004b_c980,
            item_change_get_extra_total_default_count(Ptr<ItemChange>) -> i32
        ),
        entry!(
            0x004b_ca80,
            item_change_get_amount_non_default_extra(Ptr<ItemChange>) -> i32
        ),
        entry!(
            0x004b_cd10,
            item_change_remove_leveled_item_extra(Ptr<ItemChange>) -> u32
        ),
        entry!(
            0x004b_d030,
            item_change_set_item_health(Ptr<ItemChange>, f32, Ptr, Ptr, bool)
        ),
        entry!(0x004b_d510, round_to_multiple(f32, f32) -> f32),
        entry!(0x004b_d5c0, set_mod_flag(Ptr<ItemChange>, Ptr)),
        entry!(0x004b_d880, find_mod_object(Ptr, u32) -> u32),
        entry!(0x004b_db40, item_change_set_is_modding(Ptr<ItemChange>)),
        entry!(0x004b_df90, armor_rating(Ptr<ItemChange>, u32) -> f32),
        entry!(0x004b_e0b0, damage_threshold(Ptr<ItemChange>, u32) -> f32),
        entry!(
            0x004b_e3d0,
            item_change_set_worn(Ptr<ItemChange>, u8, u8, u8)
        ),
        entry!(0x004b_e5a0, stack_save_size(Ptr<ItemChange>) -> u16),
        entry!(0x004b_e6f0, write_stack_block(Ptr<ItemChange>)),
        entry!(0x004b_ee00, load_stack_buffer(Ptr<ItemChange>, u32)),
        entry!(
            0x004b_efb0,
            inventory_changes_inventory_changes(
                Ptr<InventoryChanges>,
                Ptr,
            ) -> Ptr<InventoryChanges>
        ),
        entry!(0x004b_f150, destroy_inventory(Ptr<InventoryChanges>)),
        entry!(
            0x004b_f330,
            inventory_changes_remove_hot_key_item(Ptr<InventoryChanges>, Ptr<ItemChange>, i32)
        ),
        entry!(
            0x004b_f800,
            inventory_changes_set_hot_key_item(Ptr<InventoryChanges>, Ptr<ItemChange>, u32, i32)
        ),
        entry!(
            0x004b_fda0,
            inventory_changes_wearing_object(Ptr<InventoryChanges>, u32, u8) -> u32
        ),
        entry!(
            0x004b_fe50,
            inventory_changes_remove_all_objects_worn(Ptr<InventoryChanges>, u32, u32)
        ),
        entry!(
            0x004c_6ba0,
            find_form_type(Ptr<InventoryChanges>, u32, u32) -> u32
        ),
        entry!(
            0x004c_6d40,
            remove_form_type(Ptr<InventoryChanges>, u32, u8, i32)
        ),
        entry!(
            0x004c_6dd0,
            inventory_changes_drop_item_into_world(
                Ptr<InventoryChanges>,
                u32,
                u32,
                i32,
                u32,
                u32,
                u32,
            ) -> u32
        ),
        entry!(
            0x004c_7300,
            loaded_ammunition(Ptr<InventoryChanges>, u32, u32) -> u32
        ),
        entry!(
            0x004c_8c10,
            worn_item_at_slot(Ptr<InventoryChanges>, i32, u8) -> u32
        ),
        entry!(0x004c_a1a0, clear_fast_iterator(u32)),
        entry!(
            0x004c_afe0,
            inventory_changes_get_best_food(Ptr<InventoryChanges>) -> u32
        ),
        entry!(
            0x004c_b320,
            inventory_changes_get_gold_amount(Ptr<InventoryChanges>) -> i32
        ),
        entry!(
            0x004c_b5f0,
            inventory_changes_remove_stolen_items(Ptr<InventoryChanges>, u32, u32, u32)
        ),
        entry!(
            0x004c_ba70,
            leveled_item_form(Ptr<InventoryChanges>, u32) -> u32
        ),
        entry!(
            0x004c_d9c0,
            inventory_changes_duplicate_all_items(Ptr<InventoryChanges>, u32, u32)
        ),
        entry!(
            0x004c_fe20,
            lookup_by_form_id(Ptr<InventoryChanges>, u32) -> bool
        ),
        entry!(
            0x004d_0360,
            find_script_on_form(Ptr<InventoryChanges>) -> bool
        ),
        entry!(
            0x004d_0490,
            find_scripted_item(Ptr<InventoryChanges>) -> bool
        ),
        entry!(
            0x004d_0650,
            inventory_changes_get_inventory_item(Ptr<InventoryChanges>, u32, u32) -> u32
        ),
        entry!(
            0x004d_0f40,
            sum_inventory_value(Ptr<InventoryChanges>, u8, u8) -> i32
        ),
        entry!(
            0x004d_1380,
            find_leveled_position(Ptr<InventoryChanges>, i32) -> bool
        ),
        entry!(0x004d_1440, collect_leveled_objects(Ptr<InventoryChanges>)),
        entry!(
            0x004d_1610,
            convert_container_objects(Ptr<InventoryChanges>)
        ),
        entry!(0x004d_17a0, collect_leveled_extras(Ptr<InventoryChanges>)),
        entry!(0x004d_1960, collect_scripted_stacks(Ptr<InventoryChanges>)),
        entry!(
            0x004d_3660,
            inventory_changes_clear_all_change_items(Ptr<InventoryChanges>)
        ),
        entry!(
            0x004d_3960,
            inventory_save_size(Ptr<InventoryChanges>) -> u16
        ),
        entry!(0x004d_3ab0, save_entries(Ptr<InventoryChanges>)),
        entry!(
            0x004d_4090,
            save_inventory_buffer(Ptr<InventoryChanges>, u32)
        ),
        entry!(
            0x004d_4160,
            load_inventory_buffer(Ptr<InventoryChanges>, u32)
        ),
        entry!(0x004d_42f0, after_buffer_load(Ptr<InventoryChanges>, u32)),
        entry!(
            0x004d_4530,
            visit_item_stacks(Ptr<InventoryChanges>, u32, u32, u32) -> i32
        ),
        entry!(0x004d_4e40, build_form_map(Ptr<NiTMap>, u32) -> Ptr<NiTMap>),
    ]
}
