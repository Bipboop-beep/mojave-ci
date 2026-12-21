//! `TESQuest`'s own record code and its stage classes' members: failed flag, InitItem, flags,
//! save, load, stage queries, and the stage and stage-item constructors.

use super::run::list_is_empty as node_is_empty;
use super::run::list_next as node_next;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `TESQuest`'s quest data (+0x3c), stage list (+0x44), objective list (+0x4c), condition
/// list (+0x54), script locals (+0x5c) and current stage (+0x60).
const DATA: u32 = 0x3c;
const SCRIPT_LOCALS: u32 = 0x5c;
const CURRENT_STAGE: u32 = 0x60;
/// `QuestData`: the flags byte (+0) and the delay time (+4).
const QUEST_FLAGS: u32 = 0;
const QUEST_DELAY: u32 = 4;
/// The quest data flag bits: bit 1 (2), bit 3 (8), bit 4 (0x10) and failed (0x40).
const FLAG_BIT_1: u8 = 0x02;
const FLAG_BIT_3: u8 = 0x08;
const FLAG_BIT_4: u8 = 0x10;
const FLAG_FAILED: u8 = 0x40;
/// `TESQuest`'s vtable slot 0x48 (`AddChange` in the Xbox PDB).
const ADD_CHANGE_SLOT: u32 = 0x48;
/// The change flags: quest flags (2) and stage change (0x80000000); script locals
/// (0x40000000).
const CHANGE_QUEST_FLAGS: u32 = 2;
const CHANGE_QUEST_STAGES: u32 = 0x8000_0000;
const CHANGE_SCRIPT_LOCALS: u32 = 0x4000_0000;
/// `0077a480`: `HUDMainMenu::ShowQuestName` (cdecl, one stack word).
const SHOW_QUEST_NAME: u32 = 0x0077_a480;
/// The INI setting object (`011cb81c`) read through `00408d60` (its +4, a bool).
const SETTING_OBJECT: u32 = 0x011c_b81c;
/// The stage item list of a stage (`00717e50`), the item's script (`0048d150`) and the script's
/// header (`00500940`, `this + 0x18`).
const STAGE_ITEM_LIST: u32 = 0x0071_7e50;
const OBJECTIVE_LOAD: u32 = 0x005e_c370;
/// `TESForm::iFormFlags` bit 3 test (`004013e0`) - the same as `FORM_FLAG_TEST_BIT_3`.
/// The form type of a quest record (`QUST`).
const FORM_TYPE_QUEST: u8 = 0x47;
/// Chunk tags, as the little-endian words the file reader returns.
const CHUNK_FULL: u32 = 0x4c4c_5546;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_SCDA: u32 = 0x4144_4353;
const CHUNK_CTDA: u32 = 0x4144_5443;
const CHUNK_QSTA: u32 = 0x4154_5351;
const CHUNK_SCRI: u32 = 0x4952_4353;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_SLSD: u32 = 0x4453_4c53;
const CHUNK_QOBJ: u32 = 0x4a42_4f51;
const CHUNK_SCVR: u32 = 0x5256_4353;
const CHUNK_SCRO: u32 = 0x4f52_4353;
const CHUNK_CNAM: u32 = 0x4d41_4e43;
const CHUNK_ICON: u32 = 0x4e4f_4349;
const CHUNK_SCHR: u32 = 0x5248_4353;
const CHUNK_QSDT: u32 = 0x5444_5351;
const CHUNK_SCRV: u32 = 0x5652_4353;
const CHUNK_INDX: u32 = 0x5844_4e49;
/// The editor ID slot of a quest's vtable and the object-bound slot.
const SLOT_SET_EDITOR_ID: u32 = 0x134;
const SLOT_LOAD_OBJECT_BOUND: u32 = 0xe0;

/// The quest data of `this`.
#[inline]
fn quest_data(this: Ptr) -> u32 {
    this.addr() + DATA
}

/// The item of a list node (`006815c0` returns the node, whose first word is the item).
#[inline]
fn node_item(e: &mut Engine, node: u32) -> u32 {
    let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(node)
}

// Typed from 0060caf0
/// `TESQuest::SetFailed` (Xbox PDB): with `failed` non-zero and the quest not in the state
/// `0059e400` tests (bit 1 of the quest data flags) and not already failed, sets the failed bit
/// (0x40) and bit 1, signals a quest-flags change through vtable slot 0x48 and shows the quest
/// name. With `failed` zero and the failed bit set, clears it and signals the change.
pub fn tes_quest_set_failed(e: &mut Engine, this: Ptr, failed: u8) {
    let data = quest_data(this);
    if failed != 0
        && typed_call!(
            crate::scripts::FAMILY,
            0x0059_e400,
            crate::scripts::conditions::fn_0059e400(e, crate::word_as(this))
        )
    {
        return;
    }
    let flags = e.mem.u8(data + QUEST_FLAGS);
    if failed != 0 && flags & FLAG_FAILED == 0 {
        e.mem.set_u8(data + QUEST_FLAGS, flags | FLAG_FAILED);
        let flags = e.mem.u8(data + QUEST_FLAGS) | FLAG_BIT_1;
        e.mem.set_u8(data + QUEST_FLAGS, flags);
        e.vcall(this.addr(), ADD_CHANGE_SLOT, &args![CHANGE_QUEST_FLAGS]);
        e.call(SHOW_QUEST_NAME, &args![this]);
        return;
    }
    if failed == 0 && e.mem.u8(data + QUEST_FLAGS) & FLAG_FAILED != 0 {
        let flags = e.mem.u8(data + QUEST_FLAGS) & !FLAG_FAILED;
        e.mem.set_u8(data + QUEST_FLAGS, flags);
        e.vcall(this.addr(), ADD_CHANGE_SLOT, &args![CHANGE_QUEST_FLAGS]);
    }
}

// Typed from 0060cba0
/// The quest's `InitItem` (vtable slot 0x88). Unless the form is flagged (bit 3 of the form
/// flags): runs the script component's `InitItem`; when the form has a script, creates the
/// script locals, hands the script the quest, forces a script-locals change when the locals
/// exist, and enables the quest when the INI setting (`011cb81c`) is on. Then initializes the
/// conditions, every stage (`0060f320`) and every objective, sets the bit `0060cd00` toggles
/// from the quest's enabled state and flags the form (`00484ab0` with 1).
pub fn quest_init_item(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if typed_call!(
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
            crate::word_as(base + 0x18),
            crate::word_as(this)
        )
    );
    if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, base + 0x18)) != 0 {
        let script = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, base + 0x18));
        let locals = typed_call!(
            crate::scripts::FAMILY,
            0x005a_bf60,
            crate::scripts::tesscript::fn_005abf60(e, crate::word_as(script))
        )
        .addr();
        e.mem.set_u32(base + SCRIPT_LOCALS, locals);
        let script = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, base + 0x18));
        typed_call!(
            crate::task_queue::FAMILY,
            0x0087_ce80,
            crate::task_queue::interface::fn_0087ce80(
                e,
                crate::word_as(script),
                crate::word_as(this)
            )
        );
        if e.mem.u32(base + SCRIPT_LOCALS) != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0048_4b90,
                crate::forms::tesform::force_change(
                    e,
                    crate::word_as(this),
                    crate::word_as(CHANGE_SCRIPT_LOCALS)
                )
            );
        }
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_8d60,
            crate::game_update::readers::setting_byte(e, crate::word_as(SETTING_OBJECT))
        );
        if e.mem.u8(setting) != 0 {
            typed_call!(
                crate::scripts::FAMILY,
                0x0060_c9c0,
                crate::scripts::quest::fn_0060c9c0(e, crate::word_as(this), 1u8)
            );
        }
    }
    let conditions = typed_call!(
        crate::forms::FAMILY,
        0x005f_5760,
        crate::forms::fields::member_address_at_54(e, crate::word_as(this))
    )
    .addr();
    if conditions != 0 {
        let conditions = typed_call!(
            crate::forms::FAMILY,
            0x005f_5760,
            crate::forms::fields::member_address_at_54(e, crate::word_as(this))
        )
        .addr();
        typed_call!(
            FAMILY,
            0x0068_0a20,
            super::condition::condition_init_item(e, Ptr::new(conditions), this.addr())
        );
    }
    let mut node = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    while node != 0 && !node_is_empty(e, node) {
        let stage = node_item(e, node);
        typed_call!(
            FAMILY,
            0x0060_f320,
            stage_init_items(e, Ptr::new(stage), this)
        );
        node = node_next(e, node);
    }
    let mut node = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43e0,
        crate::scripts::commands::fn_005d43e0(e, crate::word_as(this))
    );
    while node != 0 && !node_is_empty(e, node) {
        let objective = node_item(e, node);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_c210,
            crate::forms::record_values::bgsquestobjective_update_target_list(
                e,
                crate::word_as(objective),
                crate::word_as(this)
            )
        );
        node = node_next(e, node);
    }
    let enabled = u8::from(typed_call!(
        crate::game_update::FAMILY,
        0x0045_5620,
        crate::game_update::scripts::quest_running(e, crate::word_as(this))
    ));
    typed_call!(FAMILY, 0x0060_cd00, quest_set_data_bit_4(e, this, enabled));
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), true)
    );
}

// Typed from 0060cd00
/// Sets (`flag` non-zero) or clears bit 4 (0x10) of the quest data flags.
pub fn quest_set_data_bit_4(e: &mut Engine, this: Ptr, flag: u8) {
    let data: u32 = typed_call!(
        crate::multibound::FAMILY,
        0x005a_8080,
        crate::multibound::getters::address_3c(e, crate::word_as(this))
    );
    let flags = e.mem.u8(data + QUEST_FLAGS);
    let flags = if flag != 0 {
        flags | FLAG_BIT_4
    } else {
        flags & !FLAG_BIT_4
    };
    e.mem.set_u8(data + QUEST_FLAGS, flags);
}

// Typed from 0060cd60
/// `TESQuest::Save` (Xbox PDB): starts the form; saves the script component (+0x18), the name
/// (+0x30) and the icon with the `ICON` tag (+0x24); writes the quest data (+0x3c, 8 bytes)
/// with its delay time byte-swapped before and after when the writer swaps; saves the
/// conditions when present, each stage (`00483710`, an empty function) and each objective;
/// closes the form.
pub fn tes_quest_save(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cca0,
        crate::forms::record_loaders::save_script(e, crate::word_as(base + 0x18))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(e, crate::word_as(base + 0x30))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_e370,
        crate::forms::methods::tes_texture_save(
            e,
            crate::word_as(base + 0x24),
            crate::word_as(CHUNK_ICON)
        )
    );
    if (typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        typed_call!(
            FAMILY,
            0x0060_ce80,
            quest_swap_delay(e, Ptr::new(quest_data(this)))
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5e20,
        crate::forms::tesform::save_data_chunk(
            e,
            crate::word_as(this),
            crate::word_as(base + DATA),
            8u32
        )
    );
    if (typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        typed_call!(
            FAMILY,
            0x0060_ce80,
            quest_swap_delay(e, Ptr::new(quest_data(this)))
        );
    }
    let conditions = typed_call!(
        crate::forms::FAMILY,
        0x005f_5760,
        crate::forms::fields::member_address_at_54(e, crate::word_as(this))
    )
    .addr();
    if conditions != 0 {
        let conditions = typed_call!(
            crate::forms::FAMILY,
            0x005f_5760,
            crate::forms::fields::member_address_at_54(e, crate::word_as(this))
        )
        .addr();
        typed_call!(
            FAMILY,
            0x0068_0910,
            super::condition::condition_save(e, Ptr::new(conditions))
        );
    }
    let mut node = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    while node != 0 && !node_is_empty(e, node) {
        let stage = node_item(e, node);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(stage))
        );
        node = node_next(e, node);
    }
    let mut node = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43e0,
        crate::scripts::commands::fn_005d43e0(e, crate::word_as(this))
    );
    while node != 0 && !node_is_empty(e, node) {
        let objective = node_item(e, node);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_c280,
            crate::forms::record_values::bgs_quest_objective_save(e, crate::word_as(objective))
        );
        node = node_next(e, node);
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 0060ce80
pub fn quest_swap_delay(e: &mut Engine, data: Ptr) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1080,
        crate::crt::game_wrappers::swap_word_in_place(
            e,
            crate::word_as(data.addr() + QUEST_DELAY),
            0u32
        )
    );
}

// Typed from 0060ceb0
/// The quest's form loader (vtable slot 0x20). Returns false unless the file's record is a
/// quest (type 0x47). Otherwise `TESForm::LoadForm`, then every chunk: `EDID` to vtable slot
/// 0x134, `OBND` to slot 0xe0, `SCRI` to the script component (+0x18), `FULL` and `ICON` to
/// their components, `DATA` into the quest data (+0x3c, 8 bytes), `QOBJ` (a new
/// `BGSQuestObjective`, 0x24 bytes, added to the objective list), `QSTA` (a new
/// `TESQuestTarget`, 0x48 bytes, added to the current objective's target list, creating an
/// objective when there is none), `INDX` (a new `TESQuestStage`, 0xc bytes, added to the stage
/// list), `QSDT` (a new `TESQuestStageItem`, 0x74 bytes, loaded, given a running index and
/// added to the current stage's item list), the script chunks (`SCDA`, `SLSD`, `SCVR`,
/// `SCRO`, `SCHR`, `SCRV`) to the current stage item's loader, `CNAM` (marks the item as
/// having a log entry) and `CTDA` (a condition for the current item, else the current target,
/// else the quest). After the last chunk the delay time is swapped back when the reader swaps.
///
/// The item loader and the script chunks leave the file on the next unhandled chunk, so those
/// cases do not advance. A `QSDT` chunk with no current stage does not advance either, as in
/// the exe, and so never ends.
pub fn quest_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    if engine_core::abi::RetVal::into_ret(typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    ))
    .u8()
        != FORM_TYPE_QUEST
    {
        return false;
    }
    let base = this.addr();
    // The four locals the exe keeps on its stack: current stage, item, target and objective.
    let frame = e.mem.alloc(0x10);
    let (stage_cell, item_cell, target_cell, objective_cell) =
        (frame, frame + 4, frame + 8, frame + 12);
    for cell in [stage_cell, item_cell, target_cell, objective_cell] {
        e.mem.set_u32(cell, 0);
    }
    let mut buffers: Vec<u32> = Vec::new();
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5110,
        crate::forms::tesform::load_form(e, crate::word_as(this), crate::word_as(file))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), false)
    );
    let mut stage_item_index: u8 = 0;
    loop {
        let chunk = typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        );
        if chunk == 0 {
            break;
        }
        match chunk {
            CHUNK_EDID => {
                let size = typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                );
                let buffer = e.mem.alloc(size);
                buffers.push(buffer);
                engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(buffer), crate::word_as(0x200u32)); registers file, buffer, 0x200u32);
                e.vcall(base, SLOT_SET_EDITOR_ID, &args![buffer]);
            }
            CHUNK_OBND => {
                e.vcall(base, SLOT_LOAD_OBJECT_BOUND, &args![file]);
            }
            CHUNK_SCRI => {
                let value = e.mem.alloc(4);
                buffers.push(value);
                e.mem.set_u32(value, 0);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_27f0,
                    crate::forms::operations::tes_file_get_chunk_data(
                        e,
                        crate::word_as(file),
                        crate::word_as(value)
                    )
                );
                let script = e.mem.u32(value);
                typed_call!(
                    crate::ai::FAMILY,
                    0x006e_cd40,
                    crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                        e,
                        crate::word_as(base + 0x18),
                        crate::word_as(script)
                    )
                );
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_cd90,
                    crate::forms::inventory_updates::tes_scriptable_form_init_item(
                        e,
                        crate::word_as(base + 0x18),
                        crate::word_as(this)
                    )
                );
            }
            CHUNK_FULL => {
                let component = if base == 0 { 0 } else { base + 0x30 };
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_7050,
                    crate::forms::form_components::load_full_name(
                        e,
                        crate::word_as(component),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_ICON => {
                let component = if base == 0 { 0 } else { base + 0x24 };
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_e3d0,
                    crate::forms::record_loaders::load_texture(
                        e,
                        crate::word_as(component),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_DATA => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_61f0,
                    crate::forms::tesform::load_data(
                        e,
                        crate::word_as(this),
                        crate::word_as(file),
                        crate::word_as(base + DATA),
                        crate::word_as(8u32)
                    )
                );
            }
            CHUNK_QOBJ => {
                let objective = new_objective(e);
                e.mem.set_u32(objective_cell, objective);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005e_c370,
                    crate::forms::bgsquestobjective::bgs_quest_objective_load(
                        e,
                        crate::word_as(objective),
                        crate::word_as(file)
                    )
                );
                let list = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43e0,
                    crate::scripts::commands::fn_005d43e0(e, crate::word_as(this))
                );
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5820,
                    crate::ai::actor_state::highprocess_update_operator_new(
                        e,
                        crate::word_as(list),
                        crate::word_as(objective_cell)
                    )
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_7730,
                    crate::cell_refs::records::set_extra_say_to_topic_info_p_topic(
                        e,
                        crate::word_as(objective),
                        crate::word_as(this)
                    )
                );
            }
            CHUNK_QSTA => {
                e.mem.set_u32(stage_cell, 0);
                e.mem.set_u32(item_cell, 0);
                let memory = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, 0x48u32)
                )
                .addr();
                let target = if memory != 0 {
                    typed_call!(
                        crate::scripts::FAMILY,
                        0x0060_ff70,
                        crate::scripts::quest_records::quest_target_construct(
                            e,
                            crate::word_as(memory)
                        )
                    )
                    .addr()
                } else {
                    0
                };
                e.mem.set_u32(target_cell, target);
                typed_call!(
                    crate::scripts::FAMILY,
                    0x0061_0120,
                    crate::scripts::quest_records::quest_target_load(
                        e,
                        crate::word_as(target),
                        crate::word_as(file)
                    )
                );
                if e.mem.u32(objective_cell) == 0 {
                    let objective = new_objective(e);
                    e.mem.set_u32(objective_cell, objective);
                    let list = typed_call!(
                        crate::scripts::FAMILY,
                        0x005d_43e0,
                        crate::scripts::commands::fn_005d43e0(e, crate::word_as(this))
                    );
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5820,
                        crate::ai::actor_state::highprocess_update_operator_new(
                            e,
                            crate::word_as(list),
                            crate::word_as(objective_cell)
                        )
                    );
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_7730,
                        crate::cell_refs::records::set_extra_say_to_topic_info_p_topic(
                            e,
                            crate::word_as(objective),
                            crate::word_as(this)
                        )
                    );
                }
                let objective = e.mem.u32(objective_cell);
                let targets = typed_call!(
                    crate::scene::FAMILY,
                    0x007d_6bb0,
                    crate::scene::frame::member_at_14(e, crate::word_as(objective))
                )
                .addr();
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5820,
                    crate::ai::actor_state::highprocess_update_operator_new(
                        e,
                        crate::word_as(targets),
                        crate::word_as(target_cell)
                    )
                );
            }
            CHUNK_INDX => {
                let memory = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, 0x0cu32)
                )
                .addr();
                let stage = if memory != 0 {
                    typed_call!(
                        FAMILY,
                        0x0060_f210,
                        quest_stage_construct(e, Ptr::new(memory))
                    )
                    .addr()
                } else {
                    0
                };
                e.mem.set_u32(stage_cell, stage);
                typed_call!(
                    FAMILY,
                    0x0060_f440,
                    quest_stage_load_data(e, Ptr::new(stage), file)
                );
                let list = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(this)
                    )
                );
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5820,
                    crate::ai::actor_state::highprocess_update_operator_new(
                        e,
                        crate::word_as(list),
                        crate::word_as(stage_cell)
                    )
                );
            }
            CHUNK_QSDT => {
                if e.mem.u32(stage_cell) != 0 {
                    let memory = typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1000,
                        crate::crt::crt_a::operator_new(e, 0x74u32)
                    )
                    .addr();
                    let item = if memory != 0 {
                        typed_call!(
                            FAMILY,
                            0x0060_f520,
                            quest_stage_item_construct(e, Ptr::new(memory))
                        )
                        .addr()
                    } else {
                        0
                    };
                    e.mem.set_u32(item_cell, item);
                    typed_call!(
                        crate::scripts::FAMILY,
                        0x0060_f6a0,
                        crate::scripts::quest_stages::stage_item_load(
                            e,
                            crate::word_as(item),
                            crate::word_as(file)
                        )
                    );
                    typed_call!(
                        crate::scripts::FAMILY,
                        0x0060_d4b0,
                        crate::scripts::quest_state::stage_item_set_index(
                            e,
                            crate::word_as(item),
                            crate::word_as(u32::from(stage_item_index))
                        )
                    );
                    stage_item_index = stage_item_index.wrapping_add(1);
                    let stage = e.mem.u32(stage_cell);
                    let items = engine_core::typed_call!(
                        engine_core::typed::shared::FAMILY,
                        0x0071_7e50,
                        engine_core::typed::shared::address_plus_4(e, crate::word_as(stage))
                    );
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5820,
                        crate::ai::actor_state::highprocess_update_operator_new(
                            e,
                            crate::word_as(items),
                            crate::word_as(item_cell)
                        )
                    );
                }
                // The item loader reads on to the next chunk it does not handle itself.
                continue;
            }
            CHUNK_SCDA | CHUNK_SLSD | CHUNK_SCVR | CHUNK_SCRO | CHUNK_SCHR | CHUNK_SCRV => {
                let item = e.mem.u32(item_cell);
                if item != 0 {
                    typed_call!(
                        crate::scripts::FAMILY,
                        0x0060_f6a0,
                        crate::scripts::quest_stages::stage_item_load(
                            e,
                            crate::word_as(item),
                            crate::word_as(file)
                        )
                    );
                    continue;
                }
            }
            CHUNK_CNAM => {
                let item = e.mem.u32(item_cell);
                if item != 0 {
                    typed_call!(
                        crate::scripts::FAMILY,
                        0x0060_d490,
                        crate::scripts::quest_state::stage_item_set_log_entry(
                            e,
                            crate::word_as(item),
                            1u8
                        )
                    );
                }
            }
            CHUNK_CTDA => {
                let item = e.mem.u32(item_cell);
                let target = e.mem.u32(target_cell);
                let conditions = if item != 0 {
                    engine_core::typed_call!(
                        engine_core::typed::shared::FAMILY,
                        0x0071_7e50,
                        engine_core::typed::shared::address_plus_4(e, crate::word_as(item))
                    )
                } else if target != 0 {
                    engine_core::typed_call!(
                        engine_core::typed::shared::FAMILY,
                        0x0071_7e50,
                        engine_core::typed::shared::address_plus_4(e, crate::word_as(target))
                    )
                } else {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x005f_5760,
                        crate::forms::fields::member_address_at_54(e, crate::word_as(this))
                    )
                    .addr()
                };
                typed_call!(
                    FAMILY,
                    0x0068_0960,
                    super::condition::condition_load(e, Ptr::new(conditions), file)
                );
            }
            _ => {}
        }
        if !typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        ) {
            break;
        }
    }
    if (typed_call!(
        crate::forms::FAMILY,
        0x0040_1680,
        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
    ) != 0)
    {
        typed_call!(
            FAMILY,
            0x0060_ce80,
            quest_swap_delay(e, Ptr::new(quest_data(this)))
        );
    }
    for buffer in buffers {
        e.mem.free(buffer);
    }
    e.mem.free(frame);
    true
}

/// A new `BGSQuestObjective`: 0x24 bytes from `operator new`, constructed by `005ec090` (0
/// when the allocation fails).
fn new_objective(e: &mut Engine) -> u32 {
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x24u32)
    )
    .addr();
    if memory != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x005e_c090,
            crate::forms::run_005e::quest_objective_construct(e, crate::word_as(memory))
        )
        .addr()
    } else {
        0
    }
}

// Typed from 0060d490
/// Stores the byte at +0x65 of a stage item (its has-log-entry byte).
pub fn stage_item_set_log_entry(e: &mut Engine, this: Ptr, has_log_entry: u8) {
    e.mem.set_u8(this.addr() + 0x65, has_log_entry);
}

// Typed from 0060d4b0
/// Stores the byte at +0x64 of a stage item (its index).
pub fn stage_item_set_index(e: &mut Engine, this: Ptr, index: u8) {
    e.mem.set_u8(this.addr() + 0x64, index);
}

// Typed from 0060d510
pub fn tes_quest_set_stage_done(e: &mut Engine, this: Ptr, stage: u8) -> bool {
    let mut node = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    while node != 0 && !node_is_empty(e, node) {
        let item = node_item(e, node);
        if typed_call!(
            crate::ai::FAMILY,
            0x0093_73f0,
            crate::ai::movement::byte_at_0(e, crate::word_as(item))
        ) == stage
        {
            if !typed_call!(
                crate::scripts::FAMILY,
                0x0059_e400,
                crate::scripts::conditions::fn_0059e400(e, crate::word_as(this))
            ) || typed_call!(FAMILY, 0x0060_d5e0, quest_data_bit_3(e, this))
            {
                typed_call!(
                    crate::scripts::FAMILY,
                    0x0060_c9c0,
                    crate::scripts::quest::fn_0060c9c0(e, crate::word_as(this), 1u8)
                );
            }
            if e.mem.u8(this.addr() + CURRENT_STAGE) < stage {
                e.mem.set_u8(this.addr() + CURRENT_STAGE, stage);
            }
            typed_call!(
                crate::scripts::FAMILY,
                0x0060_f4a0,
                crate::scripts::quest_state::quest_stage_mark_done(
                    e,
                    crate::word_as(item),
                    crate::word_as(this),
                    0u8
                )
            );
            e.vcall(this.addr(), ADD_CHANGE_SLOT, &args![CHANGE_QUEST_STAGES]);
            return true;
        }
        node = node_next(e, node);
    }
    false
}

// Typed from 0060d5e0
/// Bit 3 (8) of the quest data flags.
pub fn quest_data_bit_3(e: &mut Engine, this: Ptr) -> bool {
    let data: u32 = typed_call!(
        crate::multibound::FAMILY,
        0x005a_8080,
        crate::multibound::getters::address_3c(e, crate::word_as(this))
    );
    e.mem.u8(data + QUEST_FLAGS) & FLAG_BIT_3 != 0
}

// Typed from 0060d600
/// The done byte (+1) of the stage numbered `stage`, 0 when there is no such stage.
pub fn tes_quest_stage_done_byte(e: &mut Engine, this: Ptr, stage: u8) -> u8 {
    let mut node = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    while node != 0 && !node_is_empty(e, node) {
        let item = node_item(e, node);
        if typed_call!(
            crate::ai::FAMILY,
            0x0093_73f0,
            crate::ai::movement::byte_at_0(e, crate::word_as(item))
        ) == stage
        {
            let item = node_item(e, node);
            return typed_call!(
                crate::scripts::FAMILY,
                0x005d_c960,
                crate::scripts::fields::tesscriptfunctions_read_u8_at_1(e, crate::word_as(item))
            );
        }
        node = node_next(e, node);
    }
    0
}

// Typed from 0060d670
pub fn tes_quest_raise_current_stage(e: &mut Engine, this: Ptr) {
    let mut highest: u8 = 0;
    let mut node = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    while node != 0 && !node_is_empty(e, node) {
        let stage = node_item(e, node);
        if (typed_call!(
            crate::scripts::FAMILY,
            0x005d_c960,
            crate::scripts::fields::tesscriptfunctions_read_u8_at_1(e, crate::word_as(stage))
        ) != 0)
        {
            let number = typed_call!(
                crate::ai::FAMILY,
                0x0093_73f0,
                crate::ai::movement::byte_at_0(e, crate::word_as(stage))
            );
            if number > highest {
                highest = typed_call!(
                    crate::ai::FAMILY,
                    0x0093_73f0,
                    crate::ai::movement::byte_at_0(e, crate::word_as(stage))
                );
            }
        }
        node = node_next(e, node);
    }
    if e.mem.u8(this.addr() + CURRENT_STAGE) < highest {
        e.mem.set_u8(this.addr() + CURRENT_STAGE, highest);
    }
}

// Typed from 0060d700
/// `TESQuest::GetCurrentStage` (Xbox PDB): the current stage byte (+0x60).
pub fn tes_quest_current_stage(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + CURRENT_STAGE)
}

// Typed from 0060f210
/// Constructor of a `TESQuestStage` (0xc bytes): the stage data constructor `0060f240`
/// (zeroes the two bytes) and the list constructor `0096a2d0` on `this + 4`. Returns `this`.
pub fn quest_stage_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x0060_f240,
        super::quest_records::stage_data_construct(e, this)
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this.addr() + 4))
    );
    this
}

// Typed from 0060f320
/// For a stage of `quest`: initializes every item of its item list (`this + 4`) with
/// `0060fa10` (quest, stage) and clears the byte at +0x10 of the item's script data. Null
/// items are skipped. The exe also counts the items in a local it never reads.
pub fn stage_init_items(e: &mut Engine, this: Ptr, quest: Ptr) {
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(this))
    );
    while node != 0 {
        let item = node_item(e, node);
        if item != 0 {
            typed_call!(
                crate::scripts::FAMILY,
                0x0060_fa10,
                crate::scripts::quest_stages::stage_item_init_item(
                    e,
                    crate::word_as(item),
                    crate::word_as(quest),
                    crate::word_as(this)
                )
            );
            let script = typed_call!(
                crate::animation::FAMILY,
                0x0048_d150,
                crate::animation::transform::rotate_of(e, crate::word_as(item))
            )
            .addr();
            let data = typed_call!(
                FAMILY,
                0x0050_0940,
                super::run::plus_18(e, Ptr::new(script))
            );
            e.mem.set_u8(data + 0x10, 0);
        }
        node = node_next(e, node);
    }
}

// Typed from 0060f440
/// Reads the stage data from the file's current chunk when it is `INDX`: an 8-byte chunk is
/// read into a buffer and only its first two bytes are kept; any other size reads two bytes
/// straight into `this` (stage number and done byte).
pub fn quest_stage_load_data(e: &mut Engine, this: Ptr, file: Ptr) {
    if file.is_null() {
        return;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_26b0,
        crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
    ) != CHUNK_INDX
    {
        return;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0040_1660,
        crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
    ) == 8
    {
        let buffer = e.mem.alloc(8);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(buffer), crate::word_as(8u32)); registers file, buffer, 8u32);
        let done = e.mem.u8(buffer + 1);
        let index = e.mem.u8(buffer);
        e.mem.free(buffer);
        e.mem.set_u8(this.addr() + 1, done);
        e.mem.set_u8(this.addr(), index);
    } else {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(this), crate::word_as(2u32)); registers file, this, 2u32);
    }
}

// Typed from 0060f520
/// Constructor of a `TESQuestStageItem` (0x74 bytes): constructs the condition list (+4) and
/// the embedded `Script` (+0xc), zeroes the first byte (`memset`), the file offset (+0x60),
/// flags the script (`00484ab0` with 0), marks it temporary and sets the byte at +0x10 of its
/// data to 1, and clears the owner, log date, next-quest pointers, index and has-log-entry
/// byte. Returns `this`.
pub fn quest_stage_item_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::forms::FAMILY,
        0x0068_0890,
        crate::forms::conditions::construct(e, crate::word_as(base + 4))
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_a0f0,
        crate::scripts::tesscript::script_script(e, crate::word_as(base + 0xc))
    );
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(e, crate::word_as(this), crate::word_as(0u32), 1u32)
    );
    e.mem.set_u32(base + 0x70, 0);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(base + 0xc), false)
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4490,
        crate::forms::tesform::set_temporary(e, crate::word_as(base + 0xc))
    );
    let data = typed_call!(
        FAMILY,
        0x0050_0940,
        super::run::plus_18(e, Ptr::new(base + 0xc))
    );
    e.mem.set_u8(data + 0x10, 1);
    e.mem.set_u32(base + 0x60, 0);
    e.mem.set_u32(base + 0x68, 0);
    e.mem.set_u32(base + 0x6c, 0);
    e.mem.set_u8(base + 0x64, 0);
    e.mem.set_u8(base + 0x65, 0);
    this
}

// Typed from 0060f4a0
/// Marks a stage done (`TESQuest::SetStageDone` calls it with the quest and 0): when the stage
/// is not done yet, or `quest` is given and its bit 3 is set, sets the done byte (+1) and runs
/// `0060fb60` with `force` on every non-null item of the stage's item list. The walk stops at
/// a null node.
pub fn quest_stage_mark_done(e: &mut Engine, this: Ptr, quest: Ptr, force: u8) {
    // The seam at `0x0060F4A9` (JIP LN NVSE's SetQuestStage), in place of the done tests: an
    // answer of 0 stops, any other answer goes on.
    let answer = if e.hook_users(engine_core::extend::Hook::SetQuestStage) != 0 {
        e.site(0x0060_f4a9, &[this.addr(), quest.addr()])
    } else {
        None
    };
    match answer {
        Some(0) => return,
        Some(_) => {}
        None => {
            if (typed_call!(
                crate::scripts::FAMILY,
                0x005d_c960,
                crate::scripts::fields::tesscriptfunctions_read_u8_at_1(e, crate::word_as(this))
            ) != 0)
                && (quest.is_null()
                    || !typed_call!(FAMILY, 0x0060_d5e0, quest_data_bit_3(e, quest)))
            {
                return;
            }
        }
    }
    e.mem.set_u8(this.addr() + 1, 1);
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(this))
    );
    while node != 0 {
        let first = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(first);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if item != 0 {
            typed_call!(
                crate::scripts::FAMILY,
                0x0060_fb60,
                crate::scripts::quest_stages::stage_item_set_done(
                    e,
                    crate::word_as(item),
                    crate::word_as(u32::from(force))
                )
            );
        }
    }
}
