//! A quest stage item's record code: its `Load`, its `InitItem`, the "set done" that `SetStage`
//! reaches, its two flag tests and the log entry it looks up.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

const CURRENT_SCRIPT_VARIABLE: u32 = 0x011c_b8ec;
/// `00717e50`: the item's condition list (`this + 4`).
const CONDITIONS_OF: u32 = 0x0071_7e50;
/// The item's fields: the result script (+0xc), the conditions (+4), the record offset
/// (+0x60), the index (+0x64), the has-log-entry byte (+0x65), the log date (+0x68), the owner
/// (+0x6c) and the next quest (+0x70).
const RESULT_SCRIPT: u32 = 0x0c;
const RECORD_OFFSET: u32 = 0x60;
const ITEM_INDEX: u32 = 0x64;
const HAS_LOG_ENTRY: u32 = 0x65;
const LOG_DATE: u32 = 0x68;
const ITEM_OWNER: u32 = 0x6c;
const NEXT_QUEST: u32 = 0x70;
/// Chunk tags, as the little-endian words the file reader returns.
const CHUNK_SCHR: u32 = 0x5248_4353;
const CHUNK_SCDA: u32 = 0x4144_4353;
const CHUNK_SLSD: u32 = 0x4453_4c53;
const CHUNK_SCRO: u32 = 0x4f52_4353;
const CHUNK_SCVR: u32 = 0x5256_4353;
const CHUNK_QSDT: u32 = 0x5444_5351;
const CHUNK_SCRV: u32 = 0x5652_4353;
const CHUNK_NAM0: u32 = 0x304d_414e;
const CHUNK_CNAM: u32 = 0x4d41_4e43;
const SET_ERROR_COUNT: u32 = 0x004f_ffe0;
/// The warning printer (`005b5e40`) and its formats.
const WARNING: u32 = 0x005b_5e40;
const MSG_INIT_ITEM_ERRORS: u32 = 0x0104_ae98;
const MSG_NO_NEXT_QUEST: u32 = 0x0104_ae54;
const MSG_ALREADY_LOGGED: u32 = 0x0104_af30;
/// `__RTDynamicCast` (`00ec43fb`) and the RTTI type descriptors of `TESForm` and `TESQuest`.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_QUEST: u32 = 0x0118_6500;
/// The editor ID slot of a form's vtable.
const SLOT_EDITOR_ID: u32 = 0x130;
/// The player pointer and what its stage log uses: the active quest (`005cbb50`), its setter
/// (`009529d0`) and the stage item add (`009528c0`).
const PLAYER: u32 = 0x011d_ea3c;
/// The calendar (`011de7b8`) and its year (`00867c60`), month (`00867d20`) and day
/// (`00867d60`) getters; the date constructor (`004b0fc0`: day, month, year).
const CALENDAR: u32 = 0x011d_e7b8;
const SCRIPT_RUN: u32 = 0x005a_c1e0;
/// `TESForm::GetThreadSafeFile` (`004739b0`), `TESFile::SetOffset` (`004723a0`), the file's
/// record type (`00472660`), the form type (`00401170`) and the form type table
/// (`01187000`).
const FORM_TYPE_TABLE: u32 = 0x0118_7000;
/// The log-entry cache: the item and its text (`011cb86c`, `011cb8a0`).
const LOG_ENTRY_ITEM: u32 = 0x011c_b86c;
const LOG_ENTRY_TEXT: u32 = 0x011c_b8a0;

// Typed from 0060f6a0
/// `TESQuestStageItem::Load` (Xbox PDB): reads the file's current chunk into the item, then
/// moves to the next chunk. False for a null file. `SCHR` fills the result script's header
/// (+0xc + 0x18, swapped in place when the reader swaps), `SCDA` hands a zeroed copy of the
/// chunk to `Script::SetCompileData`, `SLSD` creates a `ScriptVariable` (0x20 bytes, remembered
/// in the global `011cb8ec`), loads it and adds it to the script's variable list, `SCVR` names
/// that variable (+0x18, up to 0x200 bytes), `SCRO` / `SCRV` add a referenced object holding
/// the chunk's dword at +8 / +0xc, `QSDT` stores the record's file offset (+0x60) and reads the
/// flags byte (+0). Then, after a successful move to the next chunk, a `NAM0` chunk gives the
/// next quest (+0x70, as a form ID) and the reader moves once more. Returns whether the last
/// move succeeded.
pub fn stage_item_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    if file.is_null() {
        return false;
    }
    let script = this.addr() + RESULT_SCRIPT;
    match typed_call!(
        crate::forms::FAMILY,
        0x0047_26b0,
        crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
    ) {
        CHUNK_SCHR => {
            let header = typed_call!(
                FAMILY,
                0x0050_0940,
                super::run::plus_18(e, Ptr::new(script))
            );
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(header), crate::word_as(0u32)); registers file, header, 0u32);
            if (typed_call!(
                crate::forms::FAMILY,
                0x0040_1680,
                crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                    e,
                    crate::word_as(file)
                )
            ) != 0)
            {
                let header = typed_call!(
                    FAMILY,
                    0x0050_0940,
                    super::run::plus_18(e, Ptr::new(script))
                );
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_4220,
                    crate::extra_data::records::swap_four_words(e, crate::word_as(header))
                );
            }
        }
        CHUNK_SCDA => {
            let size = typed_call!(
                crate::forms::FAMILY,
                0x0040_1660,
                crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
            );
            e.with_stack(size, |e, buffer| {
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_3d30,
                    crate::crt::mem::memset_wrapper(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(0u32),
                        crate::word_as(size)
                    )
                );
                engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(buffer), crate::word_as(0u32)); registers file, buffer, 0u32);
                typed_call!(
                    crate::scripts::FAMILY,
                    0x005a_ae70,
                    crate::scripts::tesscript::script_set_compile_data(
                        e,
                        crate::word_as(script),
                        crate::word_as(size),
                        crate::word_as(buffer)
                    )
                );
            });
        }
        CHUNK_SLSD | CHUNK_SCVR => {
            if typed_call!(
                crate::forms::FAMILY,
                0x0047_26b0,
                crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
            ) == CHUNK_SLSD
            {
                let memory = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, 0x20u32)
                )
                .addr();
                let variable = if memory != 0 {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x005e_28b0,
                        crate::forms::run_005e::construct_script_variable(
                            e,
                            crate::word_as(memory)
                        )
                    )
                    .addr()
                } else {
                    0
                };
                e.set_global(CURRENT_SCRIPT_VARIABLE, variable);
                let variable: u32 = e.global(CURRENT_SCRIPT_VARIABLE);
                typed_call!(
                    FAMILY,
                    0x005e_2a20,
                    super::run_manager::script_variable_load(e, Ptr::new(variable), file)
                );
                let list = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43e0,
                    crate::scripts::commands::fn_005d43e0(e, crate::word_as(script))
                );
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5820,
                    crate::ai::actor_state::highprocess_update_operator_new(
                        e,
                        crate::word_as(list),
                        crate::word_as(CURRENT_SCRIPT_VARIABLE)
                    )
                );
            } else if e.global::<u32>(CURRENT_SCRIPT_VARIABLE) != 0 {
                let size = typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                );
                e.with_stack(size, |e, buffer| {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(buffer), crate::word_as(0x200u32)); registers file, buffer, 0x200u32);
                    let variable: u32 = e.global(CURRENT_SCRIPT_VARIABLE);
                    engine_core::typed_call!(
                        crate::magic::FAMILY,
                        0x0040_37f0,
                        crate::magic::effect_processing::bs_string_set(
                            e,
                            crate::word_as(variable + 0x18),
                            crate::word_as(buffer),
                            crate::word_as(0u32)
                        )
                    );
                });
            }
        }
        CHUNK_SCRO => load_referenced_object(e, this, file, 0x08),
        CHUNK_SCRV => load_referenced_object(e, this, file, 0x0c),
        CHUNK_QSDT => {
            let offset = typed_call!(
                crate::forms::FAMILY,
                0x0046_7bb0,
                crate::forms::fields::tesdatahandler_read_u32_at_264(e, crate::word_as(file))
            );
            e.mem.set_u32(this.addr() + RECORD_OFFSET, offset);
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(this), crate::word_as(1u32)); registers file, this, 1u32);
        }
        _ => {}
    }
    if !typed_call!(
        crate::forms::FAMILY,
        0x0047_26f0,
        crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
    ) {
        return false;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_26b0,
        crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
    ) == CHUNK_NAM0
    {
        let next = e.with_stack(4, |e, value| {
            typed_call!(
                crate::forms::FAMILY,
                0x0047_27f0,
                crate::forms::operations::tes_file_get_chunk_data(
                    e,
                    crate::word_as(file),
                    crate::word_as(value)
                )
            );
            e.mem.u32(value.addr())
        });
        e.mem.set_u32(this.addr() + NEXT_QUEST, next);
        if !typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        ) {
            return false;
        }
    }
    true
}

/// A new `SCRIPT_REFERENCED_OBJECT` (0 when the allocation fails) whose word at `field` is the
/// chunk's dword, added to the result script's referenced-object list.
fn load_referenced_object(e: &mut Engine, this: Ptr, file: Ptr, field: u32) {
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x10u32)
    )
    .addr();
    let object = if memory != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0050_0910,
            crate::forms::lifecycle::script_referenced_object_initialize(e, crate::word_as(memory))
        )
        .addr()
    } else {
        0
    };
    e.with_stack(8, |e, frame| {
        let (cell, value) = (frame.addr(), frame.addr() + 4);
        e.mem.set_u32(cell, object);
        typed_call!(
            crate::forms::FAMILY,
            0x0047_27f0,
            crate::forms::operations::tes_file_get_chunk_data(
                e,
                crate::word_as(file),
                crate::word_as(value)
            )
        );
        let word = e.mem.u32(value);
        e.mem.set_u32(object + field, word);
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(this.addr() + RESULT_SCRIPT)
            )
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5820,
            crate::ai::actor_state::highprocess_update_operator_new(
                e,
                crate::word_as(list),
                crate::word_as(cell)
            )
        );
    });
}

// Typed from 0060fa10
/// The stage item's `InitItem`: initializes the item's conditions when it has them, then the
/// result script with warnings disabled and the thread's error count cleared; when that count
/// is non-zero afterwards it prints a warning with the stage number, the quest's editor ID and
/// form ID. The count is put back. The owner (+0x6c) becomes the quest cast to `TESQuest`; a
/// next quest form ID (+0x70) is adjusted to the quest's file, looked up, cast to `TESQuest`
/// (with a warning when that fails) and stored back (`0057bd60`).
pub fn stage_item_init_item(e: &mut Engine, this: Ptr, quest: Ptr, stage: Ptr) {
    if engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(this))
    ) != 0
    {
        let conditions = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(this))
        );
        typed_call!(
            FAMILY,
            0x0068_0a20,
            super::condition::condition_init_item(e, Ptr::new(conditions), quest.addr())
        );
    }
    let saved_errors = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_e8a0,
        crate::forms::inventory_updates::tesdatahandler_get_offset(e)
    );
    typed_call!(crate::cell_refs::FAMILY, 0x0043_b2b0, crate::cell_refs::methods::message_handler_inc_disable_warning_count(e, 1u8); words 1u32);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_ffe0,
        crate::forms::terminal::set_thread_word(e, crate::word_as(0u32))
    );
    let script = typed_call!(
        crate::animation::FAMILY,
        0x0048_d150,
        crate::animation::transform::rotate_of(e, crate::word_as(this))
    )
    .addr();
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_b400,
        crate::scripts::tesscript::script_init_item(
            e,
            crate::word_as(script),
            crate::word_as(quest)
        )
    );
    typed_call!(crate::cell_refs::FAMILY, 0x0043_b2b0, crate::cell_refs::methods::message_handler_inc_disable_warning_count(e, 0u8); words 0u32);
    let errors = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_e8a0,
        crate::forms::inventory_updates::tesdatahandler_get_offset(e)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_ffe0,
        crate::forms::terminal::set_thread_word(e, crate::word_as(saved_errors))
    );
    if errors != 0 {
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, quest));
        let editor_id = e.vcall(quest.addr(), SLOT_EDITOR_ID, &args![]).u32();
        let number = typed_call!(
            crate::ai::FAMILY,
            0x0093_73f0,
            crate::ai::movement::byte_at_0(e, crate::word_as(stage))
        );
        e.call(
            WARNING,
            &args![MSG_INIT_ITEM_ERRORS, u32::from(number), editor_id, form_id],
        );
    }
    let owner = e
        .call(
            DYNAMIC_CAST,
            &args![quest, 0u32, TYPE_TES_FORM, TYPE_TES_QUEST, 0u32],
        )
        .u32();
    e.mem.set_u32(this.addr() + ITEM_OWNER, owner);
    let next = e.mem.u32(this.addr() + NEXT_QUEST);
    if next == 0 {
        return;
    }
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), next);
        let file = typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(
                e,
                crate::word_as(quest),
                crate::word_as(0xffff_ffffu32)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(e, crate::word_as(cell), crate::word_as(file))
        );
        let form_id = e.mem.u32(cell.addr());
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
        );
        let found = e
            .call(
                DYNAMIC_CAST,
                &args![form, 0u32, TYPE_TES_FORM, TYPE_TES_QUEST, 0u32],
            )
            .u32();
        if found == 0 {
            let form_id = e.mem.u32(cell.addr());
            e.call(WARNING, &args![MSG_NO_NEXT_QUEST, form_id]);
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_bd60,
            crate::cell_refs::fields::tesobjectrefr_write_u32_at_70(
                e,
                crate::word_as(this),
                crate::word_as(found)
            )
        );
    });
}

// Typed from 0060fb60
/// Marks a stage item done (`0060f4a0` calls it for each item of a stage with its flag). An item
/// that already has a log date and an owner whose quest bit 3 is clear only prints a warning.
/// Unless `force` is set, the item's conditions must hold for the player. Then: a new 4-byte
/// date from the calendar's day, month and year becomes the log date (+0x68; null when the
/// allocation fails); flag bit 0 completes the owner quest and bit 1 fails it, each clearing
/// the player's active quest when it is the owner; an item with a log entry is added to the
/// player's log; with script processing on and a result script whose header's data size is not
/// zero, the header's quest-script byte is cleared and the script runs on the player with the
/// player's script locals.
pub fn stage_item_set_done(e: &mut Engine, this: Ptr, force: u8) {
    let owner = e.mem.u32(this.addr() + ITEM_OWNER);
    if e.mem.u32(this.addr() + LOG_DATE) != 0
        && owner != 0
        && !typed_call!(
            crate::scripts::FAMILY,
            0x0060_d5e0,
            crate::scripts::quest_state::quest_data_bit_3(e, crate::word_as(owner))
        )
    {
        e.call(WARNING, &args![MSG_ALREADY_LOGGED]);
        return;
    }
    if force == 0 {
        let player: u32 = e.global(PLAYER);
        let conditions = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(this))
        );
        if !typed_call!(
            FAMILY,
            0x0068_0c30,
            super::condition::condition_is_true(e, Ptr::new(conditions), player, 0)
        ) {
            return;
        }
    }
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 4u32)
    )
    .addr();
    let date = if memory != 0 {
        let year = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::save::FAMILY,
            0x0086_7c60,
            crate::save::calendar::fn_00867c60(e, crate::word_as(CALENDAR))
        ))
        .u32();
        let month = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::save::FAMILY,
            0x0086_7d20,
            crate::save::calendar::calendar_get_month(e, crate::word_as(CALENDAR))
        ))
        .u32();
        let day = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai::FAMILY,
            0x0086_7d60,
            crate::ai::middle_low_process::calendar_day(e, crate::word_as(CALENDAR))
        ))
        .u8();
        // MOVSX CX,AL; MOVZX EDX,CX: the day byte sign-extended to 16 bits.
        let day = u32::from(i16::from(day as i8) as u16);
        typed_call!(
            crate::forms::FAMILY,
            0x004b_0fc0,
            crate::forms::operations::construct_2(
                e,
                crate::word_as(memory),
                crate::word_as(day),
                crate::word_as(month),
                crate::word_as(year)
            )
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(this.addr() + LOG_DATE, date);
    if typed_call!(FAMILY, 0x0060_fd70, stage_item_completes(e, this))
        && e.mem.u32(this.addr() + ITEM_OWNER) != 0
    {
        let owner = e.mem.u32(this.addr() + ITEM_OWNER);
        typed_call!(
            crate::scripts::FAMILY,
            0x0060_ca30,
            crate::scripts::quest::fn_0060ca30(e, crate::word_as(owner), 1u8)
        );
        clear_active_quest_if_owner(e, this);
    }
    if typed_call!(FAMILY, 0x0060_fd90, stage_item_fails(e, this))
        && e.mem.u32(this.addr() + ITEM_OWNER) != 0
    {
        let owner = e.mem.u32(this.addr() + ITEM_OWNER);
        typed_call!(
            crate::scripts::FAMILY,
            0x0060_caf0,
            crate::scripts::quest_state::tes_quest_set_failed(e, crate::word_as(owner), 1u8)
        );
        clear_active_quest_if_owner(e, this);
    }
    if e.mem.u8(this.addr() + HAS_LOG_ENTRY) != 0 {
        let player: u32 = e.global(PLAYER);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0095_28c0,
            crate::ai::actor_state::player_character_add_quest_stage_item(
                e,
                crate::word_as(player),
                crate::word_as(this)
            )
        );
    }
    let script = typed_call!(
        crate::animation::FAMILY,
        0x0048_d150,
        crate::animation::transform::rotate_of(e, crate::word_as(this))
    )
    .addr();
    if !(typed_call!(
        crate::scripts::FAMILY,
        0x005a_c740,
        crate::scripts::tesscript::script_get_process_scripts(e)
    ) != 0)
        || script == 0
    {
        return;
    }
    let header = typed_call!(
        FAMILY,
        0x0050_0940,
        super::run::plus_18(e, Ptr::new(script))
    );
    if e.mem.u32(header + 8) == 0 {
        return;
    }
    let header = typed_call!(
        FAMILY,
        0x0050_0940,
        super::run::plus_18(e, Ptr::new(script))
    );
    e.mem.set_u8(header + 0x10, 0);
    let player: u32 = e.global(PLAYER);
    let extra = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(player))
    );
    let locals = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8830,
        crate::extra_data::access::script_locals(e, crate::word_as(extra))
    );
    let player: u32 = e.global(PLAYER);
    e.call(SCRIPT_RUN, &args![script, player, locals, 0u32, 1u32]);
}

/// Clears the player's active quest when it is the item's owner.
fn clear_active_quest_if_owner(e: &mut Engine, this: Ptr) {
    let player: u32 = e.global(PLAYER);
    let active = typed_call!(
        crate::scripts::FAMILY,
        0x005c_bb50,
        crate::scripts::commands::c::fn_005cbb50(e, crate::word_as(player))
    );
    if e.mem.u32(this.addr() + ITEM_OWNER) == active {
        let player: u32 = e.global(PLAYER);
        typed_call!(
            crate::ai::FAMILY,
            0x0095_29d0,
            crate::ai::methods::player_character_set_active_quest(e, crate::word_as(player), 0u32)
        );
    }
}

// Typed from 0060fd70
/// Bit 0 of the item's flags byte: `SetDone` completes the owner quest when it is set.
pub fn stage_item_completes(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr()) & 1 != 0
}

// Typed from 0060fd90
/// Bit 1 of the item's flags byte: `SetDone` fails the owner quest when it is set.
pub fn stage_item_fails(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr()) & 2 != 0
}

// Typed from 0060fdb0
/// `TESQuestStageItem::GetLogEntry` (`RET 4`, the quest): 0 without a quest. Unless this item
/// is the one the cache holds, it becomes it and the cached text is emptied; then 0 when the
/// quest has no file or the item no record offset, when the thread-safe file can't seek to the
/// offset, or when the record's type is not the quest's. The record's chunks are walked: each
/// `QSDT` counts a stage item, the one whose count is the item's index marking the next
/// `CNAM`s, whose text is cached; the walk stops once the cache holds text or at the last
/// chunk. Answers the cached text, 0 when it is empty.
pub fn stage_item_get_log_entry(e: &mut Engine, this: Ptr, quest: u32) -> u32 {
    if quest == 0 {
        return 0;
    }
    if this.addr() != e.global::<u32>(LOG_ENTRY_ITEM) {
        e.set_global::<u32>(LOG_ENTRY_ITEM, this.addr());
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(LOG_ENTRY_TEXT),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        let file = typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(
                e,
                crate::word_as(quest),
                crate::word_as(0xffff_ffffu32)
            )
        );
        if file == 0 || e.mem.u32(this.addr() + RECORD_OFFSET) == 0 {
            return 0;
        }
        let file = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_39b0,
            crate::forms::file_records::tes_file_get_thread_safe_file(e, crate::word_as(file))
        )
        .addr();
        let offset = e.mem.u32(this.addr() + RECORD_OFFSET);
        if engine_core::typed_call!(crate::forms::FAMILY, 0x0047_23a0, crate::forms::plugin_loading::set_offset(e, crate::word_as(file), crate::word_as(offset)); registers file, offset).u32() & 0xff == 0 {
            return 0;
        }
        let record = typed_call!(
            crate::forms::FAMILY,
            0x0047_2660,
            crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
        ) & 0xff;
        let quest_type = u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(quest))
        ));
        let expected = e
            .mem
            .u8(FORM_TYPE_TABLE.wrapping_add(quest_type.wrapping_mul(0xc)));
        if record != u32::from(expected) {
            return 0;
        }
        let mut marked = false;
        let mut index = 0u8;
        loop {
            let chunk = typed_call!(
                crate::forms::FAMILY,
                0x0047_26b0,
                crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
            );
            if chunk == 0 {
                break;
            }
            if chunk == CHUNK_CNAM {
                if marked {
                    let size = typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1660,
                        crate::forms::records::get_tes_file_m_actual_chunk_size(
                            e,
                            crate::word_as(file)
                        )
                    );
                    e.with_stack(size, |e, buffer| {
                        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(buffer), crate::word_as(size)); registers file, buffer, size);
                        engine_core::typed_call!(
                            crate::magic::FAMILY,
                            0x0040_37f0,
                            crate::magic::effect_processing::bs_string_set(
                                e,
                                crate::word_as(LOG_ENTRY_TEXT),
                                crate::word_as(buffer),
                                crate::word_as(0u32)
                            )
                        );
                    });
                }
            } else if chunk == CHUNK_QSDT {
                if index == e.mem.u8(this.addr() + ITEM_INDEX) {
                    marked = true;
                }
                index = index.wrapping_add(1);
            }
            if typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, LOG_ENTRY_TEXT)
            ) != 0
            {
                break;
            }
            if !typed_call!(
                crate::forms::FAMILY,
                0x0047_26f0,
                crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
            ) {
                break;
            }
        }
    }
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, LOG_ENTRY_TEXT)
    ) != 0
    {
        typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, LOG_ENTRY_TEXT)
        )
    } else {
        0
    }
}
