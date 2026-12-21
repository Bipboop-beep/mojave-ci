//! The third batch of `tesscriptfunctions_p4`: `005cbb50` to `005cd910` (the quest target and
//! log commands, Lock and Unlock, the package commands, flames, `MoveTo` and the remaining
//! commands).

use super::{
    cast_form, cast_to_actor, console_print, echo_enabled, parse_into, parse_text,
    saved_acquire_object, this_condition, this_condition_or_false, ScriptArgs,
};
use crate::scripts::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// Size of the stack buffer the editor ID commands parse their text into.
const TEXT_BUFFER_SIZE: u32 = 0x200;
/// `thiscall` (unnamed): the first result of `004b1190` applied to the word
/// at `+0` of a date, an index into the table of string objects at
/// [`MONTH_TABLE`].
const DATE_GET_MONTH_INDEX: u32 = 0x004b_10a0;
/// `thiscall` (unnamed): the second result (a word) of `004b1190` applied to
/// the word at `+0` of a date.
const DATE_GET_DAY: u32 = 0x004b_1070;

/// `Script::SetActionFlag` (Xbox PDB), `cdecl` (`target, extra data list,
/// flag`).
const SET_ACTION_FLAG: u32 = 0x005a_c750;
/// `TESObjectREFR::AddAddonNodes` (Xbox PDB), `cdecl` (`node`): `AL`.
/// `TESObjectREFR::RemoveAddonNodes` (Xbox PDB), `cdecl` (`node`): `AL`.
/// `TESObjectREFR::GetOrientation` (Xbox PDB), `thiscall` (`NiMatrix3`
/// buffer): returns the buffer.
/// `TESObjectREFR::SetLocationOnReference` (Xbox PDB), `thiscall` (the
/// address of three floats).
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;
/// `TESObjectREFR::MoveRefToNewSpace` (Xbox PDB), `cdecl` (`reference, cell,
/// world space`).
const MOVE_REF_TO_NEW_SPACE: u32 = 0x0057_3800;
/// `bhkCharacterController::SetPosition` (Xbox PDB), `thiscall` (the address
/// of three floats).
const CHAR_CONTROLLER_SET_POSITION: u32 = 0x0056_20e0;
/// `PlayerCharacter::CheckForQuestTargetUpdate` (Xbox PDB), `thiscall`
/// (`reference`).
const CHECK_FOR_QUEST_TARGET_UPDATE: u32 = 0x0095_2c30;
/// The error report of the unit (`005b5e40`, `cdecl`,
/// format first).
const SCRIPT_ERROR: u32 = 0x005b_5e40;
/// `thiscall` on a reference (unnamed, the unit): whether the
/// reference can be moved by a script.
/// `thiscall` on the data handler (unnamed; `form
/// ID`): whether the form ID is in a loaded file.
const DATA_HANDLER_HAS_FORM_ID: u32 = 0x0046_9860;
/// The data handler singleton pointer.
const DATA_HANDLER: u32 = 0x011c_3f2c;
const QUEUE_COMMAND: u32 = 0x0087_a8b0;
/// `thiscall` (unnamed, the unit; `ECX`): `ECX + 4`, or the address
/// of a static zeroed dword when `ECX` is 0.
const GET_FIELD_4_ADDRESS: u32 = 0x0043_d4d0;
/// `BGSOpenCloseForm::SetOpenState` (Xbox PDB), `cdecl` (`reference, 0, 1`).
const SET_OPEN_STATE: u32 = 0x0047_aec0;
/// `BGSTerminal::LockOut` (Xbox PDB), `cdecl` (`reference, 0`).
const TERMINAL_LOCK_OUT: u32 = 0x0050_1930;
/// `thiscall` on a reference (unnamed, the unit): its full name.
const REFERENCE_GET_NAME: u32 = 0x0055_d520;
/// `Script::IsGuardConditionFunction` (Xbox PDB), same arguments as
/// [`GET_ALERT_CONDITION`].
const IS_GUARD_CONDITION: u32 = 0x005a_10b0;
/// `Script::IsTalkingConditionFunction` (Xbox PDB), same arguments.
const IS_TALKING_CONDITION: u32 = 0x005a_1150;
/// `Script::GetWalkSpeedConditionFunction` (Xbox PDB), same arguments.
const GET_WALK_SPEED_CONDITION: u32 = 0x0059_c860;
/// Condition function of the unit (unnamed), same
/// arguments.
const CONDITION_ONE: u32 = 0x005a_1210;
/// Condition function of the unit (unnamed), same
/// arguments.
const CONDITION_TWO: u32 = 0x005a_1770;
/// `Script::IsTrespassingConditionFunction` (Xbox PDB), same arguments.
const IS_TRESPASSING_CONDITION: u32 = 0x005a_1900;
/// `Script::IsInMyOwnedCellConditionFunction` (Xbox PDB), same arguments.
const IS_IN_MY_OWNED_CELL_CONDITION: u32 = 0x005a_19a0;
/// `Script::IsContinuingPackagePCNearConditionFunction` (Xbox PDB), same
/// arguments.
const IS_CONTINUING_PACKAGE_PC_NEAR_CONDITION: u32 = 0x005a_1a40;
/// `Script::CanHaveFlamesConditionFunction` (Xbox PDB), same arguments.
const CAN_HAVE_FLAMES_CONDITION: u32 = 0x005a_1ad0;
/// `Script::HasFlamesConditionFunction` (Xbox PDB), same arguments.
const HAS_FLAMES_CONDITION: u32 = 0x005a_1b80;
/// `Script::GetOpenStateConditionFunction` (Xbox PDB), same arguments.
const GET_OPEN_STATE_CONDITION: u32 = 0x005a_1c30;
/// `thiscall` on the player (unnamed, the unit; `book`):
/// selects a book (the command passes a `TESObjectBOOK`).
const PLAYER_SELECT_BOOK: u32 = 0x0094_c950;
/// `TESCreature::InitDefaultWorn` (Xbox PDB), `thiscall` on the creature
/// form (`actor, 1, 1, 1`).
/// `thiscall` on the NPC form (unnamed, the unit; `actor, value, 1`).
const NPC_REFRESH_WORN: u32 = 0x0060_6540;

/// The `ProcessLists` object (the address the methods get as `this`).
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// The calendar object (the address `Calendar::GetHour` gets as `this`).
const CALENDAR: u32 = 0x011d_e7b8;
/// An object (the address `0043d4d0` gets as `this`) whose dword at `+4` the
/// `MoveTo` commands compare with 1: above it they send a message instead of
/// moving (unnamed).
const MOVE_COUNTER_OBJECT: u32 = 0x011c_3ea4;
/// Table of pointers to string objects (the month names, indexed by
/// [`DATE_GET_MONTH_INDEX`]).
const MONTH_TABLE: u32 = 0x0118_9588;
/// `1.0` (`double`).
const ONE: u32 = 0x0101_2070;
/// `FLT_MAX` (`0x7f7fffff`), the `float` the move commands store when a
/// moved actor's cell is not loaded.
const FLOAT_MAX: u32 = 0x0101_6970;
/// RTTI type descriptor of `SpellItem` (`.?AVSpellItem@@`).
const RTTI_SPELL_ITEM: u32 = 0x0118_3060;
/// RTTI type descriptor of `TESObjectBOOK` (`.?AVTESObjectBOOK@@`).
const RTTI_TES_OBJECT_BOOK: u32 = 0x0118_a650;
/// RTTI type descriptor of `TESForm` (`.?AVTESForm@@`).
const RTTI_TES_FORM: u32 = 0x0118_3028;

/// `"------------------------------------------------"`
const MSG_DASHES: u32 = 0x0103_b5dc;
/// `"%d of %s, %d"`
const FORMAT_DATE: u32 = 0x0103_b5cc;
/// `"%s"`
const FORMAT_TEXT: u32 = 0x0101_9f08;
/// `"%s cannot be moved."`
const FORMAT_CANNOT_BE_MOVED: u32 = 0x0103_a598;
/// `"SCRIPTS: Script '%s' (%08X) is attempting to move reference '%s'
/// (%08X), but it cannot be moved"`
const FORMAT_SCRIPT_CANNOT_MOVE: u32 = 0x0103_a538;
/// `"AI: Actor being moved is Disabled he has no process"`
const MSG_MOVED_ACTOR_HAS_NO_PROCESS: u32 = 0x0103_b66c;
/// `"AddFlames >> %0.2f"`
const FORMAT_ADD_FLAMES: u32 = 0x0103_b640;
/// `"RemoveFlames >> %0.2f"`
const FORMAT_REMOVE_FLAMES: u32 = 0x0103_b654;
/// `"Locked %s with lock level %d"`
const FORMAT_LOCKED: u32 = 0x0103_b610;
/// `"Unlocked %s "`
const FORMAT_UNLOCKED: u32 = 0x0103_b630;
/// `"Player Spell set to %s"`
const FORMAT_PLAYER_SPELL_SET: u32 = 0x0103_b6a0;
/// `"NONE"`
const TEXT_NONE: u32 = 0x0101_a6c0;
/// `"No current targets"`
const MSG_NO_CURRENT_TARGETS: u32 = 0x0103_b5a4;
/// `"No active quest"`
const MSG_NO_ACTIVE_QUEST: u32 = 0x0103_b514;

/// Size of the two-word list head the quest log commands keep on the stack.
const LIST_HEAD_SIZE: u32 = 8;
/// Size of the text buffer (`0x104` bytes) of the quest log commands.
const LOG_TEXT_BUFFER_SIZE: u32 = 0x104;
/// Longest log text copied (`0x103` bytes).
const LOG_TEXT_LENGTH: u32 = 0x103;
/// Size of the `NiUpdateData` the commands keep on the stack.
const UPDATE_DATA_SIZE: u32 = 0xc;
/// Size of an `NiMatrix3`.
const MATRIX_SIZE: u32 = 0x24;
/// Size of the position request `MoveToFunctionBase` allocates.
const POSITION_REQUEST_SIZE: u32 = 0x34;

/// What the two quest log commands do once their arguments are parsed:
/// fills a list head with `fill_quest_log(list, quest, flag, 0, 0)`
/// and prints, for each entry, a separator line, the entry's date ("%d of
/// %s, %d"), the name at `+0x30` of the dword at `+0x6c` of the entry and
/// the entry's text (copied into a 0x104-byte buffer, at most 0x103 bytes).
fn print_quest_log(e: &mut Engine, quest: u32, flag: u32) {
    e.with_stack(LOG_TEXT_BUFFER_SIZE, |e, buffer| {
        e.with_stack(LIST_HEAD_SIZE, |e, list| {
            typed_call!(
                crate::ai::FAMILY,
                0x0096_a2d0,
                crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(list))
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0060_d8f0,
                crate::forms::quest_log::fill_quest_log(
                    e,
                    list,
                    quest,
                    crate::word_as(flag),
                    0u8,
                    0u8
                )
            );
            let mut node = list.addr();
            while node != 0 {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                if e.mem.u32(slot) == 0 {
                    break;
                }
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let entry = e.mem.u32(slot);
                let field_6c = typed_call!(
                    crate::forms::FAMILY,
                    0x005e_3fa0,
                    crate::forms::run_005e::explosion_id(e, crate::word_as(entry))
                );
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_3d30,
                    crate::crt::mem::memset_wrapper(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(0u32),
                        crate::word_as(LOG_TEXT_BUFFER_SIZE)
                    )
                );
                let text = typed_call!(
                    crate::scripts::FAMILY,
                    0x0060_fdb0,
                    crate::scripts::quest_stages::stage_item_get_log_entry(
                        e,
                        crate::word_as(entry),
                        crate::word_as(field_6c)
                    )
                );
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_a903,
                    crate::crt::misc2::mbsnbcpy(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(text),
                        crate::word_as(LOG_TEXT_LENGTH)
                    )
                );
                let date = saved_acquire_object(e, entry);
                console_print(e, &[MSG_DASHES]);
                let word_2 = engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::forms::FAMILY,
                    0x004b_1050,
                    crate::forms::methods::get_mask_2(e, crate::word_as(date))
                ))
                .u16() as u32;
                let month = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_10a0,
                    crate::forms::run_004b0cf0::fn_004b10a0(e, crate::word_as(date))
                );
                let month_string = e.mem.u32(MONTH_TABLE + 4 * month);
                let month_name = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3df0,
                    crate::game_update::readers::setting_string(e, crate::word_as(month_string))
                );
                let day = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_1070,
                    crate::forms::run_004b0cf0::fn_004b1070(e, crate::word_as(date))
                ))
                .u16() as u32;
                console_print(e, &[FORMAT_DATE, day, month_name, word_2]);
                let field_6c = typed_call!(
                    crate::forms::FAMILY,
                    0x005e_3fa0,
                    crate::forms::run_005e::explosion_id(e, crate::word_as(entry))
                );
                let name = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_8da0,
                    crate::cell_refs::methods::mapmarkerdata_get_offset(
                        e,
                        crate::word_as(field_6c + 0x30)
                    )
                );
                console_print(e, &[FORMAT_TEXT, name]);
                console_print(e, &[FORMAT_TEXT, buffer.addr()]);
            }
            typed_call!(
                crate::scene::FAMILY,
                0x0046_ffb0,
                crate::scene::containers::list_destruct(e, crate::word_as(list))
            );
        });
    });
}

/// `f32` sum the x87 code makes: added in extended precision, stored as a
/// `float` (the bits).
fn float_sum_bits(word: u32, addend: f32) -> u32 {
    #[allow(clippy::cast_possible_truncation)] // The sum stored as a float.
    let sum = (f64::from(f32::from_bits(word)) + f64::from(addend)) as f32;
    sum.to_bits()
}

/// The part `MoveTo` and the command at `005cd0e0` share: parses the target
/// and the offsets, refuses (with messages) a `thisObj` that cannot be
/// moved. `None` when the parameters do not parse, otherwise the target and
/// the offsets as `float` bits, the target 0 when nothing is to be moved.
fn move_to_prologue(e: &mut Engine, a: ScriptArgs) -> Option<(u32, [u32; 3])> {
    let [target, x, y, z] = parse_into(e, a, [0, 0, 0, 0])?;
    if !a.this_obj.is_null()
        && !typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_2c80,
            crate::refr_3d::queries::fn_00572c80(e, crate::word_as(a.this_obj))
        )
    {
        if echo_enabled(e) {
            let name = e.vcall(a.this_obj.addr(), 0x130, &args![]).u32();
            console_print(e, &[FORMAT_CANNOT_BE_MOVED, name]);
        }
        let handler = e.mem.u32(DATA_HANDLER);
        let script_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, a.script_obj));
        if !e
            .call(DATA_HANDLER_HAS_FORM_ID, &args![handler, script_id])
            .bool()
        {
            let this_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, a.this_obj));
            let this_name = e.vcall(a.this_obj.addr(), 0x130, &args![]).u32();
            let script_id =
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, a.script_obj));
            let script_name = e.vcall(a.script_obj.addr(), 0x130, &args![]).u32();
            e.call(
                SCRIPT_ERROR,
                &args![
                    FORMAT_SCRIPT_CANNOT_MOVE,
                    script_name,
                    script_id,
                    this_name,
                    this_id
                ],
            );
        }
        return Some((0, [x, y, z]));
    }
    Some((target, [x, y, z]))
}

/// Whether the object at [`MOVE_COUNTER_OBJECT`] says to send the move as a
/// message (its dword at `+4` above 1).
fn move_is_messaged(e: &mut Engine) -> bool {
    let counter = e
        .call(GET_FIELD_4_ADDRESS, &args![MOVE_COUNTER_OBJECT])
        .u32();
    (e.mem.u32(counter) as i32) > 1
}

/// Builds and sends the message for a messaged move (see
/// [`move_is_messaged`]): `opcode` is `0x109e` or `0x124f`.
fn send_move_message(e: &mut Engine, opcode: u32, a: ScriptArgs, target: u32, offsets: [u32; 3]) {
    let [x, y, z] = offsets.map(|word| f64::from(f32::from_bits(word)));
    // 005cd09c..005cd0a7 (and 005cd233..005cd23e): the words are pushed before the getter
    // 004537b0, which takes none; they and its answer go to 0087a8b0.
    let queue = typed_call!(
        crate::ai::FAMILY,
        0x0045_37b0,
        crate::ai::actor_update::current_object(e)
    );
    e.call(
        QUEUE_COMMAND,
        &args![queue, opcode, a.this_obj, target, x, y, z],
    );
}

// Typed from 005cbb50
pub fn fn_005cbb50(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x6b8)
}

// Typed from 005cbb70
pub fn fn_005cbb70(e: &mut Engine, this: Ptr) -> u32 {
    let doors = this.addr() + 0x20;
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, doors)) != 0 {
        let link = typed_call!(
            crate::pathing::FAMILY,
            0x0055_8dd0,
            crate::pathing::navmesh::triangle_at(e, crate::word_as(doors), 0u32)
        )
        .addr();
        e.mem.u32(link)
    } else {
        e.mem.u32(this.addr() + 0xc)
    }
}

// Typed from 005cbbb0
pub fn fn_005cbbb0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([flag]) = parse_into(e, a, [0]) else {
        return false;
    };
    print_quest_log(e, 0, (flag != 0) as u32);
    true
}

// Typed from 005cbd90
/// A wrapper of `__mbsnbcpy(dest, source, count)`; returns what it returns.
pub fn fn_005cbd90(e: &mut Engine, dest: u32, source: u32, count: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_a903,
        crate::crt::misc2::mbsnbcpy(
            e,
            crate::word_as(dest),
            crate::word_as(source),
            crate::word_as(count)
        )
    )
}

// Typed from 005cbdb0
pub fn fn_005cbdb0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([quest]) = parse_into(e, a, [0]) else {
        return false;
    };
    print_quest_log(e, quest, 0);
    true
}

// Typed from 005cbf80
pub fn script_lock_function(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return false;
    }
    let this = a.this_obj.addr();
    let Some([mut level, connected]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    if typed_call!(
        crate::game_update::FAMILY,
        0x0057_2d30,
        crate::game_update::script_blocks::has_action(e, crate::word_as(this), 4u32)
    ) {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_aec0,
            crate::forms::bgsopencloseform::bgs_open_close_form_set_open_state(
                e,
                crate::word_as(this),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
    }
    let mut lock = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9160,
        crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(this))
    );
    if lock == 0 {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        if u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
        )) == 0x17
        {
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
            let clamped = (level as i32).clamp(0, 5) as u32;
            typed_call!(
                crate::forms::FAMILY,
                0x0050_1a80,
                crate::forms::operations::bgsterminal_invoke_extra_data(
                    e,
                    crate::word_as(form),
                    crate::word_as(this),
                    crate::word_as(clamped)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0050_18b0,
                crate::forms::methods::bgs_terminal_set_hacked(e, crate::word_as(this), 0u32)
            );
            level = clamped;
        } else {
            lock = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_90a0,
                crate::cell_refs::reference_streams::tes_object_refr_add_lock(
                    e,
                    crate::word_as(this)
                )
            );
        }
    }
    if lock != 0 {
        if level != 0 {
            e.mem.set_u8(lock, super::low_byte(level));
        }
        typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0a90,
            crate::extra_data::objects::lock_set_locked(e, crate::word_as(lock), true)
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_89b0,
            crate::cell_refs::operations::tes_object_refr_add_lock_change(e, crate::word_as(this))
        );
        if (connected as i32) > 0 {
            let teleport = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8e50,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                    e,
                    crate::word_as(this)
                )
            );
            if teleport != 0 {
                typed_call!(crate::cell_refs::FAMILY, 0x0043_a210, crate::cell_refs::operations::door_teleport_data_set_connected_cells_public(e, crate::word_as(teleport), crate::word_as(this), 0u8); words teleport, this, 0u32);
            }
        }
        e.vcall(this, 0xc8, &args![1u32]);
    }
    if echo_enabled(e) {
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(this))
        );
        console_print(e, &[FORMAT_LOCKED, name, level]);
    }
    true
}

// Typed from 005cc120
pub fn script_unlock_function(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return false;
    }
    let this = a.this_obj.addr();
    let Some([connected]) = parse_into(e, a, [0]) else {
        return false;
    };
    let lock = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9160,
        crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(this))
    );
    if lock != 0 {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0a90,
            crate::extra_data::objects::lock_set_locked(e, crate::word_as(lock), false)
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_89b0,
            crate::cell_refs::operations::tes_object_refr_add_lock_change(e, crate::word_as(this))
        );
        if (connected as i32) > 0 {
            let teleport = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8e50,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                    e,
                    crate::word_as(this)
                )
            );
            if teleport != 0 {
                typed_call!(crate::cell_refs::FAMILY, 0x0043_a210, crate::cell_refs::operations::door_teleport_data_set_connected_cells_public(e, crate::word_as(teleport), crate::word_as(this), 1u8); words teleport, this, 1u32);
            }
        }
        e.vcall(this, 0xc8, &args![1u32]);
    } else {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        if u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
        )) == 0x17
        {
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
            typed_call!(
                crate::forms::FAMILY,
                0x0050_1b40,
                crate::forms::methods::invoke_record(e, crate::word_as(form), crate::word_as(this))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_1930,
                crate::forms::terminal::lock_out(e, crate::word_as(this), crate::word_as(0u32))
            );
        }
    }
    if echo_enabled(e) {
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(this))
        );
        console_print(e, &[FORMAT_UNLOCKED, name]);
    }
    true
}

// Typed from 005cc240
pub fn fn_005cc240(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    let Some([v0, v1, v2]) = parse_into(e, a, [0, 0, 0]) else {
        return false;
    };
    let actor = cast_to_actor(e, a.this_obj);
    if typed_call!(
        crate::ai::FAMILY,
        0x0097_2600,
        crate::ai::process_lists::crime_matches(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(v2),
            crate::word_as(v1),
            crate::word_as(actor),
            crate::word_as(v0),
            0u32,
            crate::word_as(0xffff_ffffu32)
        )
    ) {
        e.mem.set_f64(a.result.addr(), 1.0);
    }
    true
}

// Typed from 005cc2f0
pub fn script_get_crime_function(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    let Some([crime, victim]) = parse_into(e, a, [0, 0xffff_ffff]) else {
        return false;
    };
    if a.this_obj.is_null() {
        return true;
    }
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_0f90,
        crate::scripts::conditions::script_get_crime_condition_function(
            e,
            crate::word_as(a.this_obj),
            crate::word_as(crime),
            crate::word_as(victim),
            crate::word_as(a.result)
        )
    )
}

// Typed from 005cc370
pub fn fn_005cc370(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition_or_false(e, a, IS_GUARD_CONDITION)
}

// Typed from 005cc3a0
pub fn fn_005cc3a0(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition_or_false(e, a, IS_TALKING_CONDITION)
}

// Typed from 005cc3d0
pub fn fn_005cc3d0(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition_or_false(e, a, GET_WALK_SPEED_CONDITION)
}

// Typed from 005cc400
pub fn fn_005cc400(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, CONDITION_ONE)
}

// Typed from 005cc430
pub fn fn_005cc430(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, CONDITION_TWO)
}

// Typed from 005cc460
pub fn fn_005cc460(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, IS_TRESPASSING_CONDITION)
}

// Typed from 005cc490
pub fn fn_005cc490(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, IS_IN_MY_OWNED_CELL_CONDITION)
}

// Typed from 005cc4c0
pub fn fn_005cc4c0(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, IS_CONTINUING_PACKAGE_PC_NEAR_CONDITION)
}

// Typed from 005cc4f0
pub fn fn_005cc4f0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([package]) = parse_into(e, a, [0]) else {
        return false;
    };
    let actor = cast_to_actor(e, a.this_obj);
    if actor != 0
        && typed_call!(
            crate::ai::FAMILY,
            0x0093_36c0,
            crate::ai::mobile_object::is_in_dialogue(e, crate::word_as(actor))
        )
    {
        e.vcall(actor, 0x288, &args![]);
    }
    if actor == 0 || package == 0 {
        return true;
    }
    if saved_acquire_object(e, actor) == 0 {
        return true;
    }
    let process = saved_acquire_object(e, actor);
    let current = e.vcall(process, 0x22c, &args![]).u32();
    if current != 0 {
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(actor)
            )
        );
        e.call(SET_ACTION_FLAG, &args![current, list, 0x800u32]);
        let process = saved_acquire_object(e, actor);
        e.vcall(process, 0x59c, &args![actor, current]);
    }
    let process = saved_acquire_object(e, actor);
    e.vcall(process, 0x5a8, &args![0u32]);
    let list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    e.call(SET_ACTION_FLAG, &args![package, list, 0x200u32]);
    let process = saved_acquire_object(e, actor);
    e.vcall(process, 0x598, &args![actor, package]);
    if engine_core::abi::RetVal::into_ret(typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(package))
    ))
    .i32()
        == -1
    {
        let value = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9b80,
            crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_c(
                e,
                crate::word_as(actor)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0067_77b0,
            crate::forms::package_place::calculate_procedure_type(
                e,
                crate::word_as(package),
                crate::word_as(value)
            )
        );
    }
    let rotation = typed_call!(
        crate::extra_data::FAMILY,
        0x0043_0830,
        crate::extra_data::objects::angles_of(e, crate::word_as(actor))
    );
    let angle = e.mem.u32(rotation + 8);
    let position = e.vcall(actor, 0x1f4, &args![]).u32();
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
    );
    let world_space = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(actor)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_ae10,
        crate::cell_refs::refr_members::set_package_start_location(
            e,
            crate::word_as(actor),
            crate::word_as(world_space),
            crate::word_as(cell),
            crate::word_as(position),
            crate::word_as(angle)
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0067_4e00,
        crate::forms::package::set_script_package(e, crate::word_as(package), 1u8)
    );
    e.vcall(actor, 0x2f4, &args![package, 0u32, 0u32]);
    if saved_acquire_object(e, actor) != 0 {
        let process = saved_acquire_object(e, actor);
        if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) != 0 {
            let hour = f64::from(typed_call!(
                crate::save::FAMILY,
                0x0086_7da0,
                crate::save::calendar::calendar_get_hour(e, crate::word_as(CALENDAR))
            ));
            let one: f64 = e.global(ONE);
            #[allow(clippy::cast_possible_truncation)] // The hour stored as a float.
            let value = (hour - one) as f32;
            let process = saved_acquire_object(e, actor);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0069_3d50,
                crate::dispatch::refs::set_hour(e, crate::word_as(process), crate::word_as(value))
            );
            let process = saved_acquire_object(e, actor);
            if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 1 {
                let process = saved_acquire_object(e, actor);
                let state = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process));
                typed_call!(
                    crate::ai::FAMILY,
                    0x0096_d470,
                    crate::ai::process_lists::remove_reference(
                        e,
                        crate::word_as(PROCESS_LISTS),
                        crate::word_as(actor),
                        crate::word_as(state)
                    )
                );
                let process = saved_acquire_object(e, actor);
                let state = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process));
                typed_call!(
                    crate::ai::FAMILY,
                    0x0096_d450,
                    crate::ai::process_lists::add_reference(
                        e,
                        crate::word_as(PROCESS_LISTS),
                        crate::word_as(actor),
                        crate::word_as(state),
                        0u32,
                        0u32,
                        0u32
                    )
                );
            }
            return true;
        }
    }
    let player = e.mem.u32(0x011d_ea3c);
    if actor == player {
        typed_call!(FAMILY, 0x005c_c7a0, fn_005cc7a0(e, Ptr::new(player), 1));
    }
    true
}

// Typed from 005cc7a0
pub fn fn_005cc7a0(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x79b, value);
}

// Typed from 005cc7c0
pub fn fn_005cc7c0(e: &mut Engine, a: ScriptArgs) -> bool {
    let actor = cast_to_actor(e, a.this_obj);
    if actor == 0 {
        return true;
    }
    e.vcall(actor, 0x434, &args![0u32]);
    let package = typed_call!(
        crate::ai::FAMILY,
        0x0088_1510,
        crate::ai::actor_core_packages::package_set_as_current(e, crate::word_as(actor))
    );
    if package != 0 {
        if typed_call!(
            crate::forms::FAMILY,
            0x0067_4d40,
            crate::forms::package::is_created(e, crate::word_as(package))
        ) {
            let list = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(actor)
                )
            );
            let package_extra = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_cb10,
                crate::extra_data::packages::package(e, crate::word_as(list))
            );
            let list = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(actor)
                )
            );
            e.call(SET_ACTION_FLAG, &args![package_extra, list, 0x400u32]);
            let list = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(actor)
                )
            );
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_cc60,
                crate::extra_data::packages::remove_package(e, crate::word_as(list))
            );
        } else {
            let list = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(actor)
                )
            );
            e.call(SET_ACTION_FLAG, &args![package, list, 0x400u32]);
            let process = saved_acquire_object(e, actor);
            e.vcall(process, 0x234, &args![]);
            let process = saved_acquire_object(e, actor);
            e.vcall(process, 0x24, &args![actor, 1u32]);
        }
    }
    let player = e.mem.u32(0x011d_ea3c);
    if actor == player {
        typed_call!(FAMILY, 0x005c_c7a0, fn_005cc7a0(e, Ptr::new(player), 0));
        let animation = typed_call!(
            crate::game_update::FAMILY,
            0x0095_0a60,
            crate::game_update::player_steps::animation(e, crate::word_as(player), 1u8)
        );
        typed_call!(
            crate::animation::FAMILY,
            0x0049_8910,
            crate::animation::special::special_idle_free(e, crate::word_as(animation), 1u8, 0u8)
        );
        let animation = typed_call!(
            crate::game_update::FAMILY,
            0x0095_0a60,
            crate::game_update::player_steps::animation(e, crate::word_as(player), 0u8)
        );
        typed_call!(
            crate::animation::FAMILY,
            0x0049_8910,
            crate::animation::special::special_idle_free(e, crate::word_as(animation), 1u8, 0u8)
        );
    }
    true
}

// Typed from 005cc910
pub fn fn_005cc910(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, CAN_HAVE_FLAMES_CONDITION)
}

// Typed from 005cc940
pub fn fn_005cc940(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, HAS_FLAMES_CONDITION)
}

// Typed from 005cc970
pub fn script_add_flames_function(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return true;
    }
    let this = a.this_obj.addr();
    if e.vcall(this, 0x1d0, &args![]).u32() == 0 {
        return true;
    }
    let object = e.vcall(this, 0x1d0, &args![]).u32();
    let mut node = 0;
    if object != 0 {
        node = e.vcall(object, 0xc, &args![]).u32();
    }
    let added = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_7e20,
        crate::cell_refs::scene_effects::tes_object_refr_add_addon_nodes(e, crate::word_as(node))
    ))
    .u8();
    e.mem.set_f64(a.result.addr(), f64::from(added));
    if added != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(node))
        );
        e.with_stack(UPDATE_DATA_SIZE, |e, update_data| {
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(update_data),
                    0.0f32,
                    1u8,
                    0u8
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update_data))
            );
        });
    }
    if echo_enabled(e) {
        let result = e.mem.f64(a.result.addr());
        console_print(e, &args![FORMAT_ADD_FLAMES, result]);
    }
    true
}

// Typed from 005cca50
pub fn script_remove_flames_function(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return true;
    }
    let this = a.this_obj.addr();
    if e.vcall(this, 0x1d0, &args![]).u32() == 0 {
        return true;
    }
    let object = e.vcall(this, 0x1d0, &args![]).u32();
    if object != 0 {
        let node = e.vcall(object, 0xc, &args![]).u32();
        let removed = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_8300,
            crate::cell_refs::scene_effects::tes_object_refr_remove_addon_nodes(
                e,
                crate::word_as(node)
            )
        ))
        .u8();
        e.mem.set_f64(a.result.addr(), f64::from(removed));
    }
    if echo_enabled(e) {
        let result = e.mem.f64(a.result.addr());
        console_print(e, &args![FORMAT_REMOVE_FLAMES, result]);
    }
    true
}

// Typed from 005ccaf0
pub fn fn_005ccaf0(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, GET_OPEN_STATE_CONDITION)
}

// Typed from 005ccb20
pub fn script_move_to_function_base(
    e: &mut Engine,
    reference: Ptr,
    target: Ptr,
    dx: f32,
    dy: f32,
    dz: f32,
) {
    let reference = reference.addr();
    let target = target.addr();
    let player = e.mem.u32(0x011d_ea3c);
    if reference == player && e.vcall(player, 0x22c, &args![0u32]).bool() {
        return;
    }
    if reference == 0 || target == 0 {
        return;
    }
    let is_actor = e.vcall(reference, 0x100, &args![]).bool();
    if is_actor {
        typed_call!(
            crate::ai::FAMILY,
            0x0097_2840,
            crate::ai::process_lists::update_combat_targets(
                e,
                crate::word_as(PROCESS_LISTS),
                crate::word_as(reference),
                0u8
            )
        );
        let process = saved_acquire_object(e, reference);
        if process != 0 && e.vcall(process, 0x4bc, &args![]).u32() != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x0088_d640,
                crate::ai::actor_p2_equip::get_out_of_furniture_quick(e, crate::word_as(reference))
            );
        }
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(target))
    );
    let world_space = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(target)
        )
    );
    let rotation_address = typed_call!(
        crate::extra_data::FAMILY,
        0x0043_0830,
        crate::extra_data::objects::angles_of(e, crate::word_as(target))
    );
    let rotation = [
        e.mem.u32(rotation_address),
        e.mem.u32(rotation_address + 4),
        e.mem.u32(rotation_address + 8),
    ];
    let position_address = e.vcall(target, 0x1f4, &args![]).u32();
    let position = [
        e.mem.u32(position_address),
        e.mem.u32(position_address + 4),
        e.mem.u32(position_address + 8),
    ];
    let new_position = [
        float_sum_bits(position[0], dx),
        float_sum_bits(position[1], dy),
        float_sum_bits(position[2], dz),
    ];
    if reference == player {
        let request = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(POSITION_REQUEST_SIZE))
        )
        .addr();
        // The game constructs the request only when the allocation worked
        // and then writes into it without looking.
        let request = if request != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0045_6540,
                crate::forms::unplaced_members::construct_record(e, crate::word_as(request))
            )
        } else {
            0
        };
        for (i, word) in new_position.iter().enumerate() {
            e.mem.set_u32(request + 8 + 4 * super::word_index(i), *word);
        }
        e.mem.set_u32(request + 0x1c, rotation[2]);
        e.mem.set_u32(request + 0x14, rotation[0]);
        e.mem.set_u8(request + 0x20, 1);
        if world_space != 0 {
            e.mem.set_u32(request, world_space);
        } else if cell != 0
            && typed_call!(
                crate::game_update::FAMILY,
                0x0042_5fd0,
                crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
            )
        {
            e.mem.set_u32(request + 4, cell);
        }
        e.mem.set_u32(request + 0x2c, target);
        typed_call!(
            crate::ai::FAMILY,
            0x0093_be30,
            crate::ai::operations::player_character_request_position_player(
                e,
                crate::word_as(player),
                crate::word_as(request)
            )
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0070_3da0,
            crate::interface::interface_cpp::interface_close_console(e)
        );
    } else {
        e.with_stack(12, |e, location| {
            let flag = e.vcall(reference, 0xfc, &args![]).bool();
            for (i, word) in new_position.iter().enumerate() {
                e.mem
                    .set_u32(location.addr() + 4 * super::word_index(i), *word);
            }
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5830,
                crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                    e,
                    crate::word_as(reference),
                    crate::word_as(location)
                )
            );
            let tes = e.mem.u32(0x011d_ea10);
            if cell != 0
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_11e0,
                    crate::cell_refs::attach::is_cell_loaded(
                        e,
                        crate::word_as(tes),
                        crate::word_as(cell),
                        0u8
                    )
                )
            {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_57d0,
                    crate::cell_refs::components::z_angle(
                        e,
                        crate::word_as(reference),
                        crate::word_as(rotation[2])
                    )
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5770,
                    crate::cell_refs::methods::x_angle(e, crate::word_as(reference), 0.0f32)
                );
                let node = e.vcall(reference, 0x1d0, &args![]).u32();
                if node != 0 {
                    let position = e.vcall(reference, 0x1f4, &args![]).u32();
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0044_0460,
                        crate::animation::bone::set_translate(
                            e,
                            crate::word_as(node),
                            crate::word_as(position)
                        )
                    );
                    e.with_stack(MATRIX_SIZE, |e, matrix| {
                        let orientation = typed_call!(
                            crate::refr_3d::FAMILY,
                            0x0056_fa00,
                            crate::refr_3d::collision::tes_object_refr_get_orientation(
                                e,
                                crate::word_as(reference),
                                crate::word_as(matrix)
                            )
                        )
                        .addr();
                        engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0043_fa80,
                            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                                e,
                                crate::word_as(node),
                                crate::word_as(orientation)
                            )
                        );
                    });
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00c6_bd00,
                        crate::havok::shape_resources::bhk_ni_collision_object_reset_sim(
                            e,
                            Ptr::new(node),
                            1
                        )
                    );
                    e.with_stack(UPDATE_DATA_SIZE, |e, update_data| {
                        typed_call!(
                            crate::game_update::FAMILY,
                            0x0043_d410,
                            crate::game_update::frame::update_data_new(
                                e,
                                crate::word_as(update_data),
                                0.0f32,
                                0u8,
                                0u8
                            )
                        );
                        typed_call!(
                            crate::scene::FAMILY,
                            0x00a5_9c60,
                            crate::scene::walk::update(
                                e,
                                crate::word_as(node),
                                crate::word_as(update_data)
                            )
                        );
                    });
                }
            } else if reference != e.mem.u32(0x011d_ea3c) && flag {
                let far: u32 = e.global(FLOAT_MAX);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5770,
                    crate::cell_refs::methods::x_angle(
                        e,
                        crate::word_as(reference),
                        crate::word_as(far)
                    )
                );
            }
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_3800,
                crate::cell_refs::object_refr_p4::tes_object_refr_move_ref_to_new_space(
                    e,
                    crate::word_as(reference),
                    crate::word_as(cell),
                    crate::word_as(world_space)
                )
            );
            if typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
            ) != 0
            {
                let own_cell = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
                );
                let tes = e.mem.u32(0x011d_ea10);
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_11e0,
                    crate::cell_refs::attach::is_cell_loaded(
                        e,
                        crate::word_as(tes),
                        crate::word_as(own_cell),
                        0u8
                    )
                ) {
                    e.vcall(reference, 0x1c4, &args![]);
                }
            }
            if flag {
                let controller = typed_call!(
                    crate::ai::FAMILY,
                    0x0093_06d0,
                    crate::ai::mobile_object::char_controller(e, crate::word_as(reference))
                );
                if controller != 0 {
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_20e0,
                        crate::cell_refs::object_refr::bhk_character_controller_set_position(
                            e,
                            crate::word_as(controller),
                            crate::word_as(location)
                        )
                    );
                }
            }
            if is_actor {
                if saved_acquire_object(e, reference) != 0 {
                    let process = saved_acquire_object(e, reference);
                    e.vcall(process, 0x28, &args![]);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x008b_3ab0,
                        crate::ai::actor_pathing::stop_moving(e, crate::word_as(reference))
                    );
                    let process = saved_acquire_object(e, reference);
                    e.vcall(process, 0x24, &args![reference, 1u32]);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x008b_cd20,
                        crate::ai::actor_p6b::fade_in(e, crate::word_as(reference))
                    );
                    typed_call!(
                        crate::ai::FAMILY,
                        0x008c_4640,
                        crate::ai::actor_magic::update_alpha(e, crate::word_as(reference))
                    );
                } else {
                    e.call(SCRIPT_ERROR, &args![MSG_MOVED_ACTOR_HAS_NO_PROCESS]);
                }
            }
        });
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0095_2c30,
        crate::ai::player_character_p2::player_character_check_for_quest_target_update(
            e,
            crate::word_as(player),
            crate::word_as(reference)
        )
    );
}

// Typed from 005ccf50
pub fn script_move_to_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some((target, offsets)) = move_to_prologue(e, a) else {
        return false;
    };
    if target != 0 {
        if move_is_messaged(e) {
            send_move_message(e, 0x109e, a, target, offsets);
        } else {
            let [x, y, z] = offsets.map(f32::from_bits);
            typed_call!(
                FAMILY,
                0x005c_cb20,
                script_move_to_function_base(e, a.this_obj, Ptr::new(target), x, y, z)
            );
        }
    }
    true
}

// Typed from 005cd0e0
pub fn fn_005cd0e0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some((target, offsets)) = move_to_prologue(e, a) else {
        return false;
    };
    if target == 0 {
        return true;
    }
    if move_is_messaged(e) {
        send_move_message(e, 0x124f, a, target, offsets);
        return true;
    }
    let [x, y, z] = offsets.map(f32::from_bits);
    let this = a.this_obj.addr();
    // An actor with a process of type 0 fades out; everything else moves at
    // once.
    let fades = e.vcall(this, 0x100, &args![]).bool()
        && saved_acquire_object(e, this) != 0
        && engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai::FAMILY,
            0x0093_1850,
            crate::ai::mobile_object::current_process_type(e, crate::word_as(this))
        ))
        .u32()
            == 0;
    if fades {
        let process = saved_acquire_object(e, this);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008f_e9e0,
            crate::ai::process_actions::high_process_fade_out_and_move(
                e,
                crate::word_as(process),
                crate::word_as(this),
                crate::word_as(target),
                x,
                y,
                z
            )
        );
    } else {
        typed_call!(
            FAMILY,
            0x005c_cb20,
            script_move_to_function_base(e, a.this_obj, Ptr::new(target), x, y, z)
        );
    }
    true
}

// Typed from 005cd330
pub fn script_move_to_quest_target_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([count]) = parse_into(e, a, [1]) else {
        return false;
    };
    let player = e.mem.u32(0x011d_ea3c);
    let mut target = 0;
    if typed_call!(FAMILY, 0x005c_bb50, fn_005cbb50(e, Ptr::new(player))) != 0 {
        let mut list = typed_call!(
            crate::ai::FAMILY,
            0x0095_2ba0,
            crate::ai::methods::player_character_get_current_target_list(e, crate::word_as(player))
        );
        if list == 0 {
            console_print(e, &[MSG_NO_CURRENT_TARGETS]);
        }
        let mut index = 0i32;
        while list != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
            if e.mem.u32(slot) == 0 || index >= count as i32 {
                break;
            }
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
            let item = e.mem.u32(slot);
            list = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list));
            target = typed_call!(
                crate::scripts::FAMILY,
                0x0061_01b0,
                crate::scripts::quest_records::quest_target_get_reference(
                    e,
                    crate::word_as(item),
                    1u8
                )
            )
            .addr();
            index += 1;
        }
    } else {
        console_print(e, &[MSG_NO_ACTIVE_QUEST]);
    }
    if target != 0 {
        typed_call!(
            FAMILY,
            0x005c_cb20,
            script_move_to_function_base(e, Ptr::new(player), Ptr::new(target), 0.0, 0.0, 0.0)
        );
    }
    true
}

// Typed from 005cd440
pub fn script_get_is_current_package_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([package]) = parse_into(e, a, [0]) else {
        return false;
    };
    if a.this_obj.is_null() || package == 0 {
        return true;
    }
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_1c90,
        crate::scripts::conditions::script_get_is_current_package_condition_function(
            e,
            crate::word_as(a.this_obj),
            crate::word_as(package),
            0u32,
            crate::word_as(a.result)
        )
    )
}

// Typed from 005cd4b0
pub fn fn_005cd4b0(e: &mut Engine, a: ScriptArgs) -> bool {
    e.with_stack(TEXT_BUFFER_SIZE, |e, buffer| {
        if !parse_text(e, a, buffer) {
            return false;
        }
        if !a.this_obj.is_null() {
            let object = e.vcall(a.this_obj.addr(), 0x1b8, &args![0u32]).u32();
            if object != 0 {
                e.vcall(object, 0x124, &args![buffer]);
            }
        }
        true
    })
}

// Typed from 005cd570
pub fn fn_005cd570(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_1d80,
        crate::scripts::conditions::script_get_day_of_week_condition_function(
            e,
            0u32,
            0u32,
            0u32,
            crate::word_as(a.result)
        )
    )
}

// Typed from 005cd590
pub fn fn_005cd590(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_1de0,
        crate::scripts::conditions::script_is_pc_sleeping_condition_function(
            e,
            0u32,
            0u32,
            0u32,
            crate::word_as(a.result)
        )
    )
}

// Typed from 005cd5b0
pub fn script_wake_up_pc_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([hours]) = parse_into(e, a, [0]) else {
        return false;
    };
    let player = e.mem.u32(0x011d_ea3c);
    if (typed_call!(
        crate::game_update::FAMILY,
        0x005a_1e50,
        crate::game_update::readers::byte_658(e, crate::word_as(player))
    ) != 0)
    {
        let hours = (hours as i32).max(0) as u32;
        typed_call!(
            crate::scripts::FAMILY,
            0x005c_1a00,
            crate::scripts::lifecycle::tesscriptfunctions_initialize_field_654(
                e,
                crate::word_as(player),
                crate::word_as(hours),
                1u8
            ); words player, hours, 1u8);
        if hours == 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0070_55c0,
                crate::interface::interface_cpp::interface_close_sleep_menu(e)
            );
        }
    }
    true
}

// Typed from 005cd630
pub fn fn_005cd630(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_1e70,
        crate::scripts::conditions::script_is_pca_murderer_condition_function(
            e,
            0u32,
            0u32,
            0u32,
            crate::word_as(a.result)
        )
    )
}

// Typed from 005cd650
pub fn fn_005cd650(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = parse_into(e, a, [0]) else {
        return false;
    };
    if a.this_obj.is_null() {
        return true;
    }
    let actor = cast_to_actor(e, a.this_obj);
    if actor == 0 {
        return true;
    }
    typed_call!(
        crate::ai::FAMILY,
        0x008a_8010,
        crate::ai::actor_ammo::set_combat_style(e, crate::word_as(actor), crate::word_as(value))
    );
    if !(typed_call!(
        crate::ai::FAMILY,
        0x0056_6950,
        crate::ai::movement::force_next_update(e, crate::word_as(actor))
    ) != 0)
    {
        return true;
    }
    if e.vcall(actor, 0x21c, &args![]).bool() {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_9e00,
            crate::forms::creature::init_default_worn(
                e,
                crate::word_as(form),
                crate::word_as(actor),
                crate::word_as(1u32),
                crate::word_as(1u32),
                crate::word_as(1u32)
            )
        );
    } else {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
        let value = e.vcall(actor, 0x1e8, &args![]).u32();
        // The seam around this call (`0x5CD736`, ADR-0016): JIP LN NVSE's LockEquipment hook
        // re-equips differently when `TESNPC::ReEquipAll` runs for this command (its hook reads the
        // return address `0x5CD73B`), so the call is marked (a guard). The seam itself has an
        // `e.site` too (no handler is registered there in the built-in port; the hook is answered
        // by the mark). While the hook has no user: one load.
        e.site(0x005c_d736, &args![form, actor, value, 1u32]);
        let mark = e.mark_caller(engine_core::extend::Hook::LockEquipment, 0x005c_d736);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_6540,
            crate::forms::npc::fn_00606540(
                e,
                crate::word_as(form),
                crate::word_as(actor),
                crate::word_as(value),
                crate::word_as(1u32)
            )
        );
        drop(mark);
    }
    true
}

// Typed from 005cd750
pub fn script_select_player_spell_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([form]) = parse_into(e, a, [0]) else {
        return false;
    };
    if form == 0 {
        return true;
    }
    let player = e.mem.u32(0x011d_ea3c);
    let spell = cast_form(e, form, RTTI_TES_FORM, RTTI_SPELL_ITEM);
    let book = cast_form(e, form, RTTI_TES_FORM, RTTI_TES_OBJECT_BOOK);
    if book == 0 {
        let item = if spell != 0 { spell + 0x18 } else { 0 };
        typed_call!(
            crate::ai::FAMILY,
            0x0094_c8e0,
            crate::ai::methods::player_character_set_selected_spell(
                e,
                crate::word_as(player),
                crate::word_as(item)
            )
        );
    } else {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0094_c950,
            crate::ai::player_character_p2::fn_0094c950(
                e,
                crate::word_as(player),
                crate::word_as(book)
            )
        );
    }
    if echo_enabled(e) {
        let name = if spell == 0 {
            TEXT_NONE
        } else {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(
                    e,
                    crate::word_as(spell + 0x18)
                )
            )
        };
        console_print(e, &[FORMAT_PLAYER_SPELL_SET, name]);
    }
    true
}

// Typed from 005cd870
pub fn fn_005cd870(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    let Some([base, number]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    if base != 0 {
        typed_call!(
            FAMILY,
            0x005c_d8f0,
            fn_005cd8f0(e, Ptr::new(base + 0x30), ((number as i32) > 0) as u8)
        );
    }
    true
}

// Typed from 005cd8f0
pub fn fn_005cd8f0(e: &mut Engine, this: Ptr, value: u8) {
    typed_call!(
        crate::forms::FAMILY,
        0x0047_dd50,
        crate::forms::actor_base_data::set_flag_bit(
            e,
            crate::word_as(this),
            2u32,
            crate::word_as(value),
            1u8
        )
    );
}

// Typed from 005cd910
pub fn fn_005cd910(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    let Some([form, number]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    if form != 0 {
        e.vcall(form, 0xcc, &args![((number as i32) > 0) as u32]);
    }
    true
}
