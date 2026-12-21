//! Quest stages, objectives, and the player's active targets.
use super::actor_base_data::{node_item as item, node_next as next_node};
use super::{
    fields, methods, operations, record_values, run_005e, schedule, shared_queries, FAMILY,
};
use crate::{ai, interface, scene, scripts};
use engine_core::prelude::*;
use engine_core::typed::leaf;

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0060_dd50, save_legacy_quest(Ptr, u32)),
        entry!(0x0060_e0d0, load_legacy_quest(Ptr, u32, u32)),
        entry!(0x0060_eaf0, load_quest(Ptr, Ptr)),
        entry!(0x0060_e810, save_quest(Ptr, Ptr)),
        entry!(0x0060_dba0,quest_save_size(Ptr,u32)->u16),
        entry!(0x0060_ee40, revert_quest(Ptr, Ptr)),
        entry!(0x0060_d720, reset_quest(Ptr)),
        entry!(0x0060_d8f0, fill_quest_log(Ptr, u32, u8, u8, u8)),
        entry!(0x0060_dab0,set_quest_editor_id(Ptr,Ptr)->bool),
        entry!(0x0060_efd0,targets_match(Ptr,u32,u32)->bool),
        entry!(0x0060_f110, set_quest_targets(Ptr, u32, u32)),
    ]
}

fn objectives(e: &mut Engine, quest: Ptr) -> u32 {
    typed_call!(
        scripts::FAMILY,
        0x005d_43e0,
        scripts::commands::fn_005d43e0(e, quest.addr())
    )
}

fn contains_slot(e: &mut Engine, list: Ptr, slot: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x005f_65d0,
        record_values::get_offset(e, list, slot)
    )
}

fn accepts(e: &mut Engine, other: u32, node: u32) -> bool {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    contains_slot(e, Ptr::new(other), Ptr::new(slot))
}

fn clear_stages(e: &mut Engine, quest: Ptr) {
    let node = typed_call!(
        scripts::FAMILY,
        0x005d_43c0,
        scripts::fields::tesscriptfunctions_member_address_at_44(e, quest.addr())
    );
    clear_stage_list(e, node, false);
}

fn clear_stage_list(e: &mut Engine, mut node: u32, reverting: bool) {
    while node != 0 {
        let stage = item(e, node);
        if stage != 0 {
            typed_call!(
                FAMILY,
                0x0067_fdb0,
                schedule::set_day_of_week(e, stage, 0u8)
            );
            let mut cursor = engine_core::typed_call!(
                engine_core::typed::shared::FAMILY,
                0x0071_7e50,
                engine_core::typed::shared::address_plus_4(e, crate::word_as(stage))
            );
            while cursor != 0 {
                let entry = item(e, cursor);
                if entry != 0 {
                    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, entry));
                    if object != 0 {
                        // Revert re-reads and deletes the object before clearing its slot.
                        if reverting {
                            let object =
                                typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, entry));
                            if object != 0 {
                                delete_stage_object(e, object);
                            }
                        }
                        typed_call!(
                            ai::FAMILY,
                            0x0040_7800,
                            ai::fields::middle_high_process_set_saved_acquire_object(
                                e,
                                Ptr::new(entry),
                                Ptr::new(0)
                            )
                        );
                        if !reverting {
                            delete_stage_object(e, object);
                        }
                    }
                }
                cursor = next_node(e, cursor);
            }
        }
        node = next_node(e, node);
    }
}

// Typed from 0060d720
pub fn reset_quest(e: &mut Engine, quest: Ptr) {
    clear_stages(e, quest);
    e.mem.set_u8(quest.addr() + 0x60, 0);
    let mut node = objectives(e, quest);
    while node != 0 && item(e, node) != 0 {
        let target = item(e, node);
        typed_call!(
            FAMILY,
            0x005e_c5d0,
            operations::player_character_update_quest_test(e, Ptr::new(target), 0u32)
        );
        node = next_node(e, node);
    }
    let field = quest.addr() + 0x5c;
    let locals = e.mem.u32(field);
    if locals != 0 {
        e.call(0x0041_af70, &args![locals, 1u32]);
        let script = next_node(e, quest.addr() + 0x18);
        let fresh = typed_call!(
            scripts::FAMILY,
            0x005a_bf60,
            scripts::tesscript::fn_005abf60(e, Ptr::new(script))
        );
        e.mem.set_u32(field, fresh.addr());
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_9b60,
        crate::forms::unplaced_a_006::reset_all_topics_for_quest(e, crate::word_as(quest))
    );
    let flag = typed_call!(FAMILY, 0x0060_d8d0, methods::test_quest_flags_2(e, quest));
    typed_call!(
        scripts::FAMILY,
        0x0060_c9c0,
        scripts::quest::fn_0060c9c0(e, quest.cast(), u8::from(flag))
    );
    typed_call!(
        scripts::FAMILY,
        0x0060_ca30,
        scripts::quest::fn_0060ca30(e, quest, 0u8)
    );
    typed_call!(
        scripts::FAMILY,
        0x0060_caf0,
        scripts::quest_state::tes_quest_set_failed(e, quest, 0u8)
    );
    typed_call!(FAMILY, 0x005e_c700, methods::clear_2(e, quest, 0u8));
}

fn clear_list(e: &mut Engine, list: Ptr) {
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, list)
    );
}

fn quest_state(e: &mut Engine, quest: Ptr) -> bool {
    typed_call!(
        scripts::FAMILY,
        0x0059_e400,
        scripts::conditions::fn_0059e400(e, quest)
    )
}

// Typed from 0060d8f0
pub fn fill_quest_log(e: &mut Engine, list: Ptr, quest: u32, matched: u8, front: u8, any: u8) {
    if list.is_null() {
        return;
    }
    clear_list(e, list);
    e.with_stack(0x30, |e, frame| {
        let seen = frame.byte_add(0x1c);
        let quest_slot = frame.byte_add(0x14);
        let objective_slot = frame.byte_add(0x10);
        typed_call!(
            ai::FAMILY,
            0x0096_a2d0,
            ai::playercharacter_p4::fn_0096a2d0(e, seen)
        );
        let player = e.global::<u32>(0x011d_ea3c);
        let mut node = typed_call!(
            FAMILY,
            0x0060_da90,
            fields::member_address_at_6b0(e, Ptr::new(player))
        )
        .addr();
        while node != 0 && item(e, node) != 0 {
            let objective = item(e, node);
            e.mem.set_u32(objective_slot.addr(), objective);
            let found = typed_call!(
                FAMILY,
                0x005e_3fa0,
                run_005e::explosion_id(e, Ptr::new(objective))
            );
            e.mem.set_u32(quest_slot.addr(), found);
            node = next_node(e, node);
            if found == 0 || (quest != 0 && found != quest) {
                continue;
            }
            if quest == 0 {
                let state = quest_state(e, Ptr::new(found));
                if (matched != u8::from(state) && any == 0) || contains_slot(e, seen, quest_slot) {
                    continue;
                }
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005a_e3d0,
                    crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                        e,
                        crate::word_as(seen),
                        crate::word_as(quest_slot)
                    )
                );
            }
            if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, objective)) == 0
                || typed_call!(
                    scripts::FAMILY,
                    0x0060_fdb0,
                    scripts::quest_stages::stage_item_get_log_entry(e, Ptr::new(objective), found)
                ) == 0
            {
                continue;
            }
            if front != 0 {
                typed_call!(
                    ai::FAMILY,
                    0x0090_5820,
                    ai::actor_state::highprocess_update_operator_new(e, list, objective_slot)
                );
            } else {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005a_e3d0,
                    crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                        e,
                        crate::word_as(list),
                        crate::word_as(objective_slot)
                    )
                );
            }
        }
        clear_list(e, seen);
        typed_call!(
            scene::FAMILY,
            0x0046_ffb0,
            scene::containers::list_destruct(e, seen)
        );
    });
}

// Typed from 0060dab0
pub fn set_quest_editor_id(e: &mut Engine, quest: Ptr, name: Ptr) -> bool {
    shared_queries::replace_text_buffer(e, quest.byte_add(0x64), name.addr(), false)
}

fn target_enabled(e: &mut Engine, entry: u32) -> bool {
    let reference = typed_call!(
        scripts::FAMILY,
        0x0061_01b0,
        scripts::quest_records::quest_target_get_reference(e, Ptr::new(entry), 0u8)
    );
    let conditions = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(entry))
    ))
    .ptr::<()>();
    typed_call!(
        scripts::FAMILY,
        0x0068_0c30,
        scripts::condition::condition_is_true(e, conditions, reference.addr(), 0u32)
    )
}

// Typed from 0060efd0
pub fn targets_match(e: &mut Engine, quest: Ptr, mut cursor: u32, other: u32) -> bool {
    let mut node = objectives(e, quest);
    if cursor == 0 {
        return true;
    }
    while node != 0 {
        if item(e, node) != 0 {
            let objective = item(e, node);
            if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, objective)) == 1
                && accepts(e, other, node)
            {
                let objective = item(e, node);
                let mut sub = typed_call!(
                    scene::FAMILY,
                    0x007d_6bb0,
                    scene::frame::member_at_14(e, Ptr::new(objective))
                )
                .addr();
                while sub != 0 {
                    let entry = item(e, sub);
                    if entry != 0 && target_enabled(e, entry) {
                        if cursor == 0 || item(e, cursor) == 0 || item(e, cursor) != entry {
                            return false;
                        }
                        cursor = next_node(e, cursor);
                    }
                    sub = next_node(e, sub);
                }
            }
        }
        node = next_node(e, node);
    }
    cursor == 0 || typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, cursor))
}

// Typed from 0060f110
pub fn set_quest_targets(e: &mut Engine, quest: Ptr, target: u32, other: u32) {
    if target == 0 {
        return;
    }
    clear_list(e, Ptr::new(target));
    if quest_state(e, quest) {
        return;
    }
    if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(0x0060_f13a, &[]);
    }
    let mut node = objectives(e, quest);
    while node != 0 && item(e, node) != 0 {
        if accepts(e, other, node) {
            let objective = item(e, node);
            typed_call!(
                FAMILY,
                0x005e_c500,
                record_values::tes_condition_update_frame_bytes(e, Ptr::new(objective), target)
            );
        }
        node = next_node(e, node);
    }
}

fn save_blocks(e: &mut Engine) -> bool {
    let game = e.global::<u32>(0x011d_e45c);
    typed_call!(
        FAMILY,
        0x0086_2110,
        super::record_streams::tes_save_load_game_use_save_game_blocks(e, Ptr::new(game))
    )
}

fn report_sizes(e: &mut Engine) -> bool {
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, 0x011d_e4e8u32)
    );
    e.mem.u8(setting) != 0
}

fn saving_record(e: &mut Engine) -> u32 {
    let game = e.global::<u32>(0x011d_e45c);
    typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, Ptr::new(game))
    )
}

fn record_name(e: &mut Engine, record: u32) -> u32 {
    let id = e.mem.u32(record);
    let form = typed_call!(FAMILY, 0x0048_39c0, super::tesform::form_by_id(e, id));
    e.vcall(form, 0x130, &[]).u32()
}

// Typed from 0060dba0
pub fn quest_save_size(e: &mut Engine, quest: Ptr, flags: u32) -> u16 {
    let base = typed_call!(
        FAMILY,
        0x0048_4bf0,
        super::tesform::flags_save_size(e, quest.addr(), flags)
    );
    let mut size = base;
    if save_blocks(e) {
        size = size.wrapping_add(6);
    }
    if flags & 2 != 0 {
        size = size.wrapping_add(1);
    }
    if flags & 0x8000_0000 != 0 {
        let mut node = typed_call!(
            scripts::FAMILY,
            0x005d_43c0,
            scripts::fields::tesscriptfunctions_member_address_at_44(e, quest.addr())
        );
        size = size.wrapping_add(1);
        while node != 0 {
            let stage = item(e, node);
            if stage != 0 {
                let items = engine_core::typed_call!(
                    engine_core::typed::shared::FAMILY,
                    0x0071_7e50,
                    engine_core::typed::shared::address_plus_4(e, crate::word_as(stage))
                );
                let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x005a_e380,
                    crate::ai::vats::vats_get_count(e, crate::word_as(items))
                ))
                .u16();
                size = size.wrapping_add(3).wrapping_add(count.wrapping_mul(5));
            }
            node = next_node(e, node);
        }
    }
    if flags & 0x4000_0000 != 0 {
        let locals = e.mem.u32(quest.addr() + 0x5c);
        let part = typed_call!(
            scripts::FAMILY,
            0x005a_94f0,
            scripts::tesscript::fn_005a94f0(e, Ptr::new(locals))
        );
        size = size.wrapping_add(part);
    }
    if report_sizes(e) {
        let record = saving_record(e);
        let bytes = u32::from(size).wrapping_sub(u32::from(base));
        if record != 0 {
            let name = record_name(e, record);
            let id = e.mem.u32(record);
            let bits = e.mem.u32(record + 5);
            typed_call!(leaf::FAMILY,0x0040_fbe0,leaf::nothing(e); words 0x0101_2cb0u32,bytes,id,name,bits,0xf50u32,0x0104_ad80u32);
        } else {
            typed_call!(leaf::FAMILY,0x0040_fbe0,leaf::nothing(e); words 0x0101_2c78u32,bytes,0xf50u32,0x0104_ad80u32);
        }
    }
    size
}

fn buffer_has(e: &mut Engine, buffer: Ptr, mask: u32) -> bool {
    e.with_stack(4, |e, temp| {
        let flags = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce30,
            crate::extra_data::classes::buffer_flags_to(e, buffer.addr(), temp.addr())
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(e, flags, mask)
        )
    })
}

// Typed from 0060ee40
pub fn revert_quest(e: &mut Engine, quest: Ptr, buffer: Ptr) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, quest.addr(), buffer.addr())
    );
    if buffer_has(e, buffer, 0x8000_0000) {
        clear_stage_list(e, quest.addr() + 0x44, true);
        e.mem.set_u8(quest.addr() + 0x60, 0);
    }
    if buffer_has(e, buffer, 0x4000_0000) {
        let locals = e.mem.u32(quest.addr() + 0x5c);
        if locals != 0 {
            typed_call!(
                scripts::FAMILY,
                0x005a_a090,
                scripts::tesscript::fn_005aa090(e, Ptr::new(locals), buffer.addr())
            );
        }
    }
    if buffer_has(e, buffer, 0x2000_0000) {
        let mut node = quest.addr() + 0x4c;
        while node != 0 {
            let objective = item(e, node);
            if objective != 0 {
                typed_call!(
                    FAMILY,
                    0x0050_f9c0,
                    super::object::set_word_20(e, objective, 0u32)
                );
            }
            node = next_node(e, node);
        }
    }
}

fn delete_stage_object(e: &mut Engine, object: u32) {
    typed_call!(
        interface::FAMILY,
        0x007b_3fa0,
        interface::methods::racesexmenu_destruct_2(e, object, 1u32)
    );
}

fn changes(e: &mut Engine, buffer: Ptr, mask: u32) -> bool {
    e.with_stack(4, |e, temp| {
        let flags = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(e, buffer.addr(), temp.addr())
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(e, flags, mask)
        )
    })
}

fn write_bytes(e: &mut Engine, buffer: Ptr, data: Ptr, len: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(e, buffer, data, len, 0u32)
    );
}

fn write_local(e: &mut Engine, buffer: Ptr, value: u32, len: u32) {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), value);
        write_bytes(e, buffer, local, len);
    });
}

fn write_list(
    e: &mut Engine,
    buffer: Ptr,
    mut node: u32,
    mut write_item: impl FnMut(&mut Engine, Ptr) -> bool,
) {
    let start = typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, buffer)
    );
    let mut count = 0u32;
    while node != 0 {
        let value = item(e, node);
        if value != 0 && write_item(e, Ptr::new(value)) {
            count = count.wrapping_add(1);
        }
        node = next_node(e, node);
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(e, buffer, count, start)
    );
}

fn write_stage(e: &mut Engine, buffer: Ptr, stage: Ptr) {
    let number = typed_call!(ai::FAMILY, 0x0093_73f0, ai::movement::byte_at_0(e, stage));
    let flags = typed_call!(
        scripts::FAMILY,
        0x005d_c960,
        scripts::fields::tesscriptfunctions_read_u8_at_1(e, stage)
    );
    write_local(e, buffer, u32::from(number), 1);
    write_local(e, buffer, u32::from(flags), 1);
    let start = typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, buffer)
    );
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(stage))
    );
    let mut count = 0u32;
    while node != 0 {
        let entry = item(e, node);
        if entry != 0 {
            let state = typed_call!(
                scripts::FAMILY,
                0x005d_c980,
                scripts::fields::tesscriptfunctions_read_u8_at_64(e, Ptr::new(entry))
            );
            let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, entry));
            write_local(e, buffer, u32::from(state), 1);
            write_local(e, buffer, u32::from(object != 0), 1);
            if object != 0 {
                write_bytes(e, buffer, Ptr::new(object), 4);
            }
            count = count.wrapping_add(1);
        }
        node = next_node(e, node);
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(e, buffer, count, start)
    );
}

// Typed from 0060e810
pub fn save_quest(e: &mut Engine, quest: Ptr, buffer: Ptr) {
    typed_call!(
        FAMILY,
        0x0048_4d60,
        super::tesform::write_flags(e, quest.addr(), buffer.addr())
    );
    if changes(e, buffer, 2) {
        write_bytes(e, buffer, quest.byte_add(0x3c), 1);
    }
    if changes(e, buffer, 4) {
        write_bytes(e, buffer, quest.byte_add(0x40), 4);
    }
    if changes(e, buffer, 0x8000_0000) {
        write_list(e, buffer, quest.addr() + 0x44, |e, stage| {
            write_stage(e, buffer, stage);
            true
        });
    }
    if changes(e, buffer, 0x4000_0000) {
        let locals = e.mem.u32(quest.addr() + 0x5c);
        typed_call!(
            scripts::FAMILY,
            0x005a_9db0,
            scripts::tesscript::script_locals_save_game(e, Ptr::new(locals), buffer)
        );
    }
    if changes(e, buffer, 0x2000_0000) {
        write_list(e, buffer, quest.addr() + 0x4c, |e, objective| {
            let state = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, objective));
            if state == 0 {
                return false;
            }
            let id = next_node(e, objective.addr());
            write_local(e, buffer, id, 4);
            write_local(e, buffer, state, 4);
            true
        });
    }
}

fn init_value(e: &mut Engine, value: Ptr) {
    typed_call!(FAMILY, 0x004b_0fa0, super::lifecycle::construct_4(e, value));
}

fn finish_value(e: &mut Engine, value: Ptr) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, value.addr())
    );
}

fn store_object(e: &mut Engine, entry: Ptr, object: Ptr) {
    typed_call!(
        ai::FAMILY,
        0x0040_7800,
        ai::fields::middle_high_process_set_saved_acquire_object(e, entry, object)
    );
}

fn copy_value(e: &mut Engine, dest: Ptr, value: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x004b_1000,
        super::lifecycle::initialize_field_2(e, dest, value.addr())
    )
}

fn install_value(e: &mut Engine, entry: Ptr, value: Ptr) {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 4u32)
    );
    let copy = if block.is_null() {
        block
    } else {
        copy_value(e, block, value)
    };
    store_object(e, entry, copy);
}

fn restore_stage(e: &mut Engine, quest: Ptr, index: Ptr, state: Ptr, legacy: bool) -> u32 {
    let number = e.mem.u8(index.addr());
    let stage = typed_call!(
        FAMILY,
        0x0060_db40,
        record_values::query_stage_list(e, quest, number)
    );
    if stage != 0 {
        let flags = e.mem.u8(state.addr());
        typed_call!(
            FAMILY,
            0x0067_fdb0,
            schedule::set_day_of_week(e, stage, flags)
        );
    } else {
        let name = e.vcall(quest.addr(), 0x138, &[]).u32();
        let number = u32::from(e.mem.u8(index.addr()));
        if legacy {
            e.call(0x005b_5e40, &args![0x0104_adc0u32, number, name]);
        } else {
            e.call(0x0084_5cc0, &args![0x0104_adc0u32, number, name]);
        }
    }
    stage
}

fn stage_entry(e: &mut Engine, stage: u32, index: Ptr) -> Ptr {
    let number = e.mem.u8(index.addr());
    Ptr::new(typed_call!(
        scripts::FAMILY,
        0x0060_f2c0,
        scripts::quest_records::stage_find_item(e, Ptr::new(stage), number)
    ))
}

fn finish_stages(e: &mut Engine, quest: Ptr) {
    e.mem.set_u8(quest.addr() + 0x60, 0);
    typed_call!(
        scripts::FAMILY,
        0x0060_d670,
        scripts::quest_state::tes_quest_raise_current_stage(e, quest)
    );
}

fn read_raw(e: &mut Engine, buffer: Ptr, dest: Ptr, size: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(e, buffer, dest, size)
    );
}

fn read_count(e: &mut Engine, buffer: Ptr) -> u32 {
    typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, buffer)
    )
}

fn read_stages(e: &mut Engine, quest: Ptr, buffer: Ptr, frame: Ptr) {
    let index = frame.byte_add(0x6a);
    let state = frame.byte_add(0x6b);
    let item_index = frame.byte_add(0x57);
    let present = frame.byte_add(0x56);
    let value = frame.byte_add(0x58);
    for _ in 0..read_count(e, buffer) {
        e.mem.set_u8(index.addr(), 0);
        e.mem.set_u8(state.addr(), 0);
        read_raw(e, buffer, index, 1);
        read_raw(e, buffer, state, 1);
        let stage = restore_stage(e, quest, index, state, false);
        for _ in 0..read_count(e, buffer) {
            e.mem.set_u8(item_index.addr(), 0);
            e.mem.set_u8(present.addr(), 0);
            init_value(e, value);
            read_raw(e, buffer, item_index, 1);
            read_raw(e, buffer, present, 1);
            if e.mem.u8(present.addr()) != 0 {
                read_raw(e, buffer, value, 4);
            }
            if e.mem.u8(present.addr()) != 0 && stage != 0 {
                let entry = stage_entry(e, stage, item_index);
                if !entry.is_null() {
                    install_value(e, entry, value);
                }
            }
            finish_value(e, value);
        }
    }
    finish_stages(e, quest);
}

// Typed from 0060eaf0
pub fn load_quest(e: &mut Engine, quest: Ptr, buffer: Ptr) {
    typed_call!(
        FAMILY,
        0x0048_4da0,
        super::tesform::read_flags(e, quest.addr(), buffer.addr())
    );
    if changes(e, buffer, 2) {
        read_raw(e, buffer, quest.byte_add(0x3c), 1);
    }
    if changes(e, buffer, 4) {
        read_raw(e, buffer, quest.byte_add(0x40), 4);
    }
    e.with_stack(0x80, |e, frame| {
        if changes(e, buffer, 0x8000_0000) {
            read_stages(e, quest, buffer, frame);
        }
        if changes(e, buffer, 0x4000_0000) {
            let locals = e.mem.u32(quest.addr() + 0x5c);
            let dest = if locals == 0 {
                let temp = frame.byte_add(0x3c);
                typed_call!(
                    scripts::FAMILY,
                    0x005a_8b80,
                    scripts::tesscript::script_locals_construct(e, temp.cast())
                );
                temp
            } else {
                Ptr::new(locals)
            };
            typed_call!(
                scripts::FAMILY,
                0x005a_9f20,
                scripts::tesscript::script_locals_load_game(e, dest.cast(), buffer)
            );
            if locals == 0 {
                typed_call!(
                    scripts::FAMILY,
                    0x005a_8bc0,
                    scripts::tesscript::fn_005a8bc0(e, dest.cast())
                );
            }
        }
        if changes(e, buffer, 0x2000_0000) {
            let pair = frame.byte_add(0x28);
            for _ in 0..read_count(e, buffer) {
                e.mem.set_u32(pair.addr(), 0);
                e.mem.set_u32(pair.addr() + 4, 0);
                read_raw(e, buffer, pair, 4);
                read_raw(e, buffer, pair.byte_add(4), 4);
                let key = e.mem.u32(pair.addr());
                let objective = typed_call!(
                    scripts::FAMILY,
                    0x0060_c8e0,
                    scripts::quest::fn_0060c8e0(e, quest, key)
                );
                if objective != 0 {
                    let state = e.mem.u32(pair.addr() + 4);
                    typed_call!(
                        FAMILY,
                        0x0050_f9c0,
                        super::object::set_word_20(e, objective, state)
                    );
                }
            }
        }
    });
}

const QUEST_SOURCE: u32 = 0x0104_ad80;
const BLOCK_TAG: u32 = 0x424c_4f4b;

fn game_ptr(e: &Engine) -> Ptr {
    Ptr::new(e.global::<u32>(0x011d_e45c))
}

fn position_in_save(e: &mut Engine) -> u32 {
    let game = game_ptr(e);
    typed_call!(
        scene::FAMILY,
        0x0082_5c00,
        scene::frame::word_at_14(e, game)
    )
}

fn legacy_write(e: &mut Engine, data: Ptr, len: u32) {
    let game = game_ptr(e);
    typed_call!(
        FAMILY,
        0x0085_79b0,
        operations::tessaveloadgame_invoke_memcpy(e, game, data, len)
    );
}

fn save_form_byte(e: &mut Engine, quest: Ptr, data: Ptr) {
    typed_call!(
        FAMILY,
        0x0048_4ce0,
        super::tesform::save_game_data_old(e, quest.addr(), data.addr(), 1u32)
    );
}

fn quest_flag_address(e: &mut Engine, quest: Ptr) -> u32 {
    typed_call!(
        crate::multibound::FAMILY,
        0x005a_8080,
        crate::multibound::getters::address_3c(e, quest)
    )
}

fn save_old_stage(e: &mut Engine, quest: Ptr, stage: Ptr, frame: Ptr) {
    let index = frame.byte_add(0x3e);
    let state = frame.byte_add(0x3f);
    let count = frame.byte_add(0x37);
    let item_byte = frame.byte_add(0x2b);
    let value = frame.byte_add(0x24);
    let number = typed_call!(ai::FAMILY, 0x0093_73f0, ai::movement::byte_at_0(e, stage));
    e.mem.set_u8(index.addr(), number);
    let flags = typed_call!(
        scripts::FAMILY,
        0x005d_c960,
        scripts::fields::tesscriptfunctions_read_u8_at_1(e, stage)
    );
    e.mem.set_u8(state.addr(), flags);
    save_form_byte(e, quest, index);
    save_form_byte(e, quest, state);
    e.mem.set_u8(count.addr(), 0);
    let count_at = position_in_save(e);
    save_form_byte(e, quest, count);
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(stage))
    );
    while node != 0 {
        let entry = item(e, node);
        if entry != 0 {
            let byte = typed_call!(
                scripts::FAMILY,
                0x005d_c980,
                scripts::fields::tesscriptfunctions_read_u8_at_64(e, Ptr::new(entry))
            );
            e.mem.set_u8(item_byte.addr(), byte);
            let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, entry));
            save_form_byte(e, quest, item_byte);
            if object == 0 {
                init_value(e, value);
                legacy_write(e, value, 4);
                finish_value(e, value);
            } else {
                legacy_write(e, Ptr::new(object), 4);
            }
            let n = e.mem.u8(count.addr()).wrapping_add(1);
            e.mem.set_u8(count.addr(), n);
        }
        node = next_node(e, node);
    }
    let n = e.mem.u8(count.addr());
    e.mem.set_u8(count_at, n);
}

fn report_written(e: &mut Engine, bytes: u32) {
    let record = saving_record(e);
    if record != 0 {
        let name = record_name(e, record);
        let id = e.mem.u32(record);
        let flags = e.mem.u32(record + 5);
        typed_call!(leaf::FAMILY,0x0040_fbe0,leaf::nothing(e); words 0x0101_53a0u32,bytes,id,name,flags,0xfa3u32,QUEST_SOURCE);
    } else {
        typed_call!(leaf::FAMILY,0x0040_fbe0,leaf::nothing(e); words 0x0101_536cu32,bytes,0xfa3u32,QUEST_SOURCE);
    }
}

// Typed from 0060dd50
pub fn save_legacy_quest(e: &mut Engine, quest: Ptr, flags: u32) {
    typed_call!(
        FAMILY,
        0x0048_4c20,
        super::tesform::save_flags(e, quest.addr(), flags)
    );
    e.with_stack(0x70, |e, frame| {
        let size = frame.byte_add(0x5c);
        let tag = frame.byte_add(0x54);
        let byte = frame.byte_add(0x53);
        let count = frame.byte_add(0x52);
        e.mem.set_u16(size.addr(), 0);
        let mut start = position_in_save(e);
        if report_sizes(e) {
            start = position_in_save(e);
        }
        let mut placeholder = 0;
        if save_blocks(e) {
            e.mem.set_u32(tag.addr(), BLOCK_TAG);
            legacy_write(e, tag, 4);
            placeholder = position_in_save(e);
            legacy_write(e, size, 2);
        }
        if flags & 2 != 0 {
            let at = quest_flag_address(e, quest);
            let value = e.mem.u8(at);
            e.mem.set_u8(byte.addr(), value);
            save_form_byte(e, quest, byte);
        }
        if flags & 0x8000_0000 != 0 {
            e.mem.set_u8(count.addr(), 0);
            let position = position_in_save(e);
            save_form_byte(e, quest, count);
            let mut node = typed_call!(
                scripts::FAMILY,
                0x005d_43c0,
                scripts::fields::tesscriptfunctions_member_address_at_44(e, quest.addr())
            );
            while node != 0 {
                let stage = item(e, node);
                if stage != 0 {
                    save_old_stage(e, quest, Ptr::new(stage), frame);
                    let n = e.mem.u8(count.addr()).wrapping_add(1);
                    e.mem.set_u8(count.addr(), n);
                }
                node = next_node(e, node);
            }
            let n = e.mem.u8(count.addr());
            e.mem.set_u8(position, n);
        }
        if flags & 0x4000_0000 != 0 {
            let locals = e.mem.u32(quest.addr() + 0x5c);
            typed_call!(
                scripts::FAMILY,
                0x005a_9670,
                scripts::tesscript::fn_005a9670(e, Ptr::new(locals))
            );
        }
        if report_sizes(e) {
            let end = position_in_save(e);
            report_written(e, end.wrapping_sub(start));
        }
        if save_blocks(e) {
            let end = position_in_save(e);
            if end > placeholder.wrapping_add(0xffff) {
                e.call(0x005b_5e40, &args![0x0101_5318u32, QUEST_SOURCE, 0xfa3u32]);
            }
            let [lo, hi, _, _] = end.wrapping_sub(placeholder).to_le_bytes();
            e.mem.set_u16(placeholder, u16::from_le_bytes([lo, hi]));
        }
    });
}

fn legacy_read(e: &mut Engine, data: Ptr, len: u32) {
    let game = game_ptr(e);
    typed_call!(
        FAMILY,
        0x0085_79e0,
        operations::tessaveloadgame_invoke_memcpy_2(e, game, data, len)
    );
}

fn load_form_byte(e: &mut Engine, quest: Ptr, dest: Ptr) {
    typed_call!(
        FAMILY,
        0x0048_4d00,
        super::tesform::load_game_data_old(e, quest.addr(), dest.addr(), 1u32)
    );
}

fn loading_record(e: &mut Engine) -> u32 {
    let game = game_ptr(e);
    typed_call!(FAMILY, 0x004f_d3c0, fields::read_u32_at_84(e, game))
}

fn version_byte(e: &mut Engine) -> u32 {
    let game = game_ptr(e);
    u32::from(typed_call!(
        ai::FAMILY,
        0x008d_f040,
        ai::fields::highprocess_read_u8_at_80(e, game)
    ))
}

fn check_tag(e: &mut Engine, slot: Ptr) {
    legacy_read(e, slot, 4);
    if e.mem.u32(slot.addr()) == BLOCK_TAG {
        return;
    }
    let record = loading_record(e);
    if record == 0 {
        let version = version_byte(e);
        e.call(
            0x005b_5e40,
            &args![0x0101_56a8u32, QUEST_SOURCE, 0xfafu32, version],
        );
    } else {
        let name = record_name(e, record);
        let id = e.mem.u32(record);
        let kind = u32::from(e.mem.u8(record + 9));
        let flags = e.mem.u32(record + 5);
        e.call(
            0x005b_5e40,
            &args![
                0x0101_5718u32,
                QUEST_SOURCE,
                0xfafu32,
                id,
                name,
                kind,
                flags
            ],
        );
    }
}

fn check_end(e: &mut Engine, end: u32) {
    let position = position_in_save(e);
    let record = loading_record(e);
    let difference = position.abs_diff(end);
    if record != 0 {
        let id = e.mem.u32(record);
        let form = typed_call!(FAMILY, 0x0048_39c0, super::tesform::form_by_id(e, id));
        if position == end {
            return;
        }
        let format = if position > end {
            0x0101_5588u32
        } else {
            0x0101_5500
        };
        let flags = e.mem.u32(record + 5);
        let kind = u32::from(e.mem.u8(record + 9));
        let name = e.vcall(form, 0x130, &[]).u32();
        let id = e.mem.u32(record);
        e.call(
            0x005b_5e40,
            &args![
                format,
                difference,
                QUEST_SOURCE,
                0x1010u32,
                id,
                name,
                kind,
                flags
            ],
        );
    } else if position != end {
        let format = if position > end {
            0x0101_54a0u32
        } else {
            0x0101_5440
        };
        let version = version_byte(e);
        e.call(
            0x005b_5e40,
            &args![format, difference, QUEST_SOURCE, 0x1010u32, version],
        );
    }
}

fn restore_old_value(e: &mut Engine, entry: Ptr, value: Ptr) {
    let cleared = typed_call!(FAMILY, 0x004b_1030, methods::get_mask(e, value)) & 0xffff == 0
        && typed_call!(FAMILY, 0x004b_1050, methods::get_mask_2(e, value)) & 0xffff == 0;
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, entry));
    if cleared {
        if object != 0 {
            delete_stage_object(e, object);
            store_object(e, entry, Ptr::new(0));
        }
    } else if object != 0 {
        copy_value(e, Ptr::new(object), value);
    } else {
        install_value(e, entry, value);
    }
}

fn read_old_stages(e: &mut Engine, quest: Ptr, frame: Ptr) {
    let count = frame.byte_add(0x6e);
    let index = frame.byte_add(0x66);
    let state = frame.byte_add(0x67);
    let items = frame.byte_add(0x5f);
    let value = frame.byte_add(0x54);
    let item_index = frame.byte_add(0x53);
    load_form_byte(e, quest, count);
    let mut i = 0;
    while i < e.mem.u8(count.addr()) {
        load_form_byte(e, quest, index);
        load_form_byte(e, quest, state);
        let stage = restore_stage(e, quest, index, state, true);
        load_form_byte(e, quest, items);
        let mut j = 0;
        while j < e.mem.u8(items.addr()) {
            init_value(e, value);
            load_form_byte(e, quest, item_index);
            legacy_read(e, value, 4);
            if stage != 0 {
                let entry = stage_entry(e, stage, item_index);
                if !entry.is_null() {
                    restore_old_value(e, entry, value);
                }
            }
            finish_value(e, value);
            j += 1;
        }
        i += 1;
    }
    finish_stages(e, quest);
}

fn load_old_locals(e: &mut Engine, quest: Ptr) {
    let locals = e.mem.u32(quest.addr() + 0x5c);
    if locals != 0 {
        typed_call!(
            scripts::FAMILY,
            0x005a_9950,
            scripts::tesscript::fn_005a9950(e, Ptr::new(locals))
        );
        return;
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x14u32)
    );
    let temp = if block.is_null() {
        Ptr::new(0)
    } else {
        typed_call!(
            scripts::FAMILY,
            0x005a_8b80,
            scripts::tesscript::script_locals_construct(e, block.cast())
        )
    };
    typed_call!(
        scripts::FAMILY,
        0x005a_9950,
        scripts::tesscript::fn_005a9950(e, temp)
    );
    if !temp.is_null() {
        e.call(0x0041_af70, &args![temp, 1u32]);
    }
    let game = game_ptr(e);
    typed_call!(
        FAMILY,
        0x0060_e680,
        methods::set_offset(e, game, 0x4000_0000u32)
    );
}

// Typed from 0060e0d0
pub fn load_legacy_quest(e: &mut Engine, quest: Ptr, flags: u32, second: u32) {
    typed_call!(
        FAMILY,
        0x0048_4c50,
        super::tesform::load_game(e, quest.addr(), flags, second)
    );
    e.with_stack(0x90, |e, frame| {
        let size = frame.byte_add(0x80);
        e.mem.set_u16(size.addr(), 0);
        let mut start = 0;
        if save_blocks(e) {
            check_tag(e, frame.byte_add(0x78));
            start = position_in_save(e);
            legacy_read(e, size, 2);
        }
        if flags & 2 != 0 {
            let byte = frame.byte_add(0x6f);
            load_form_byte(e, quest, byte);
            let dest = quest_flag_address(e, quest);
            let value = e.mem.u8(byte.addr());
            e.mem.set_u8(dest, value);
        }
        if flags & 0x8000_0000 != 0 {
            read_old_stages(e, quest, frame);
        }
        if flags & 0x4000_0000 != 0 {
            load_old_locals(e, quest);
        }
        if save_blocks(e) {
            let end = u32::from(e.mem.u16(size.addr())).wrapping_add(start);
            check_end(e, end);
        }
    });
}
