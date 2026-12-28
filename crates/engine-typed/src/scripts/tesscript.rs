//! The `ScriptLocals`, `Script` and save/load functions of `engine-fallout-script`'s
//! `tesscript.rs` (`005a8b80` to `005acc90`), typed as members of the scripts family: the locals'
//! constructor, destructors and reset, their lookup and save/load in both save formats, the
//! script form's constructor and destructors and its copy, the four pending-reference lists,
//! `Script::Init` and `InitItem`, the script record's load and save, the variable copies, and the
//! parameter reader's numeric id helpers.
//!
//! A body is `thiscall` or `cdecl` as the translation says. Callees stay by address except the
//! family's own typed ones, which go through `typed_call!`; the `leaf` family's small accessors
//! are typed calls too, as the translation makes them.
//!
//! **Threads and floats.** The code runs where scripts run, on the main thread or an AI thread
//! (the family says `Threads::Both`). The values stored in doubles are x87 stores: they quiet a
//! signalling NaN ([`x87_local_value`]), as the translation does.

use super::quest::low_u16;
use super::run::quiet_double as x87_local_value;
use super::run::{list_is_empty, list_item, list_next};
use super::value::form_id_of;
use super::FAMILY;
use crate::image;
use engine_core::ptr::{Field, Ptr};
use engine_core::typed::leaf;
use engine_core::x87::x87_step;
use engine_core::{args, typed_call, Engine};

image! {
    /// `ScriptLocals` (Xbox PDB), 0x14 bytes: the variables and the action flags of one running
    /// script instance.
    pub struct ScriptLocals / ScriptLocalsImage: 0x14 {
        /// `m_pMasterScript` (Xbox PDB): the `Script` it belongs to.
        0x00 m_pMasterScript: u32,
        /// `m_cFlags` (Xbox PDB).
        0x04 m_cFlags: u8,
        0x05 unknown_05: [u8; 3],
        /// `m_pActionList` (Xbox PDB): `BSSimpleList<ACTION_OBJECT *> *`.
        0x08 m_pActionList: u32,
        /// `m_pLocalList` (Xbox PDB): `BSSimpleList<SCRIPT_LOCAL *> *`.
        0x0c m_pLocalList: u32,
        /// `m_pScriptEffectData` (Xbox PDB): `SCRIPT_EFFECT_DATA *` (8 bytes).
        0x10 m_pScriptEffectData: u32,
    }

    /// `ACTION_OBJECT` (Xbox PDB), 8 bytes: a form and its action flags.
    pub struct ActionObject / ActionObjectImage: 0x08 {
        /// `pForm` (Xbox PDB).
        0x00 pForm: u32,
        /// `iFlags` (Xbox PDB).
        0x04 iFlags: u32,
    }

    /// `SCRIPT_LOCAL` (Xbox PDB), 0x18 bytes: one script variable.
    pub struct ScriptLocal / ScriptLocalImage: 0x18 {
        /// `uiID` (Xbox PDB).
        0x00 uiID: u32,
        0x04 unknown_04: [u8; 4],
        /// `fValue` (Xbox PDB).
        0x08 fValue: f64,
        /// `bIsInteger` (Xbox PDB).
        0x10 bIsInteger: bool,
        0x11 unknown_11: [u8; 7],
    }

    /// `SCRIPT_REFERENCED_OBJECT` (Xbox PDB), 0x10 bytes.
    pub struct ScriptReferencedObject / ScriptReferencedObjectImage: 0x10 {
        0x00 editor_id: [u8; 8],
        /// The form, at +8.
        0x08 form: u32,
        /// `uiVariableID` (Xbox PDB).
        0x0c uiVariableID: u32,
    }

    /// `SCRIPT_HEADER` (Xbox PDB), 0x14 bytes.
    pub struct ScriptHeader / ScriptHeaderImage: 0x14 {
        /// `variableCount` (Xbox PDB).
        0x00 variableCount: u32,
        /// `refObjectCount` (Xbox PDB).
        0x04 refObjectCount: u32,
        /// `dataSize` (Xbox PDB).
        0x08 dataSize: u32,
        /// `m_uiLastID` (Xbox PDB).
        0x0c m_uiLastID: u32,
        /// `bIsQuestScript` (Xbox PDB).
        0x10 bIsQuestScript: bool,
        /// `bIsMagicEffectScript` (Xbox PDB).
        0x11 bIsMagicEffectScript: bool,
        /// `bIsCompiled` (Xbox PDB).
        0x12 bIsCompiled: bool,
        0x13 unknown_13: u8,
    }

    /// `Script` (Xbox PDB), 0x54 bytes on PC.
    pub struct Script / ScriptImage: 0x54 {
        0x00 vtable: u32,
        /// The `TESForm` base, 0x14 bytes.
        0x04 form: [u8; 0x14],
        /// `m_header` (Xbox PDB).
        0x18 m_header: ScriptHeader = [u8; 0x14],
        /// `m_text` (Xbox PDB).
        0x2c m_text: u32,
        /// `m_data` (Xbox PDB).
        0x30 m_data: u32,
        /// `fProfilerTimer` (Xbox PDB).
        0x34 fProfilerTimer: f32,
        /// `fQuestScriptDelay` (Xbox PDB).
        0x38 fQuestScriptDelay: f32,
        /// `fQuestScriptGetSecondsBuffer` (Xbox PDB).
        0x3c fQuestScriptGetSecondsBuffer: f32,
        /// `pOwnerQuest` (Xbox PDB).
        0x40 pOwnerQuest: u32,
        /// `listRefObjects` (Xbox PDB): a `BSSimpleList` embedded here.
        0x44 listRefObjects: [u8; 8],
        /// `listVariables` (Xbox PDB): a `BSSimpleList` embedded here.
        0x4c listVariables: [u8; 8],
    }

    /// `ScriptCompileData` (Xbox PDB), 0x58 bytes: the output of the script compiler that
    /// `Script::Init` takes.
    pub struct ScriptCompileData / ScriptCompileDataImage: 0x58 {
        0x00 unknown_00: [u8; 0xc],
        /// `cScriptName` (Xbox PDB): a `BSStringT<char>`.
        0x0c cScriptName: [u8; 8],
        0x14 unknown_14: [u8; 0xc],
        /// `pOutput` (Xbox PDB): the compiled bytes.
        0x20 pOutput: u32,
        0x24 unknown_24: u32,
        /// `header` (Xbox PDB).
        0x28 header: ScriptHeader = [u8; 0x14],
        /// `listVariables` (Xbox PDB): a `BSSimpleList` embedded here.
        0x3c listVariables: [u8; 8],
        /// `listRefObjects` (Xbox PDB): a `BSSimpleList` embedded here.
        0x44 listRefObjects: [u8; 8],
        0x4c unknown_4c: [u8; 0xc],
    }
}

// ---- Logging, saving and loading --------------------------------------------------------------

const SCRIPT_LOG: u32 = 0x005b_5e40;
/// The save/load game object's global and the object `00408d60` turns into the byte that says
/// "log the save sizes".
const SAVE_LOAD_GAME_GLOBAL: u32 = 0x011d_e45c;
const SAVE_SIZE_LOG_OBJECT: u32 = 0x011d_e4e8;
const FLAG_BYTE_ADDRESS: u32 = 0x0040_8d60;
/// `TESSaveLoadGame` methods on the global (`this` first).
/// The critical section that guards the pending reference lists and its enter/leave.
const SCRIPT_REF_LIST_CRITICAL_SECTION: u32 = 0x011c_acf8;
/// The pending reference lists (module notes of the translation).
const REFERENCES_TO_ENABLE: u32 = 0x011c_aca8;
const REFERENCES_TO_DISABLE: u32 = 0x011c_ac98;
const REFERENCES_TO_DELETE: u32 = 0x011c_acb8;
const REFERENCES_TO_FADE_DISABLE: u32 = 0x011c_ace8;
/// `__RTDynamicCast(object, 0, source type, target type, 0)`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The type descriptors the cast in `SetVariable` uses.
const RTTI_SOURCE_FORM: u32 = 0x0118_3028;
const RTTI_TARGET_REFERENCE: u32 = 0x0118_41cc;

/// The source file string the unit's messages report (`01036d58`).
const SOURCE_FILE: u32 = 0x0103_6d58;
/// `GetSaveSize()` and `SaveGame()` messages: without and with the form being saved.
const FORMAT_SAVE_SIZE_PLAIN: u32 = 0x0101_2c78;
const FORMAT_SAVE_SIZE_FORM: u32 = 0x0101_2cb0;
const FORMAT_SAVE_PLAIN: u32 = 0x0101_536c;
const FORMAT_SAVE_FORM: u32 = 0x0101_53a0;
const FORMAT_BLOCK_TOO_LARGE: u32 = 0x0101_5318;
/// `LoadGame` block header errors and buffer overrun/underrun messages.
const FORMAT_BLOCK_HEADER_PLAIN: u32 = 0x0101_56a8;
const FORMAT_BLOCK_HEADER_FORM: u32 = 0x0101_5718;
const FORMAT_OVERRUN_PLAIN: u32 = 0x0101_54a0;
const FORMAT_UNDERRUN_PLAIN: u32 = 0x0101_5440;
const FORMAT_OVERRUN_FORM: u32 = 0x0101_5588;
const FORMAT_UNDERRUN_FORM: u32 = 0x0101_5500;
/// `"BLOK"` as a little-endian word: the marker that starts a save block.
const BLOCK_MARKER: u32 = 0x424c_4f4b;

/// Fields of the TLS block this unit uses.
const TLS_LAST_VARIABLE: u32 = 0x270;
const TLS_LAST_VARIABLE_ID: u32 = 0x274;
const TLS_LAST_LOCALS: u32 = 0x278;
const TLS_LAST_REF_SEARCH_SCRIPT: u32 = 0x288;

// ---- Small helpers ----------------------------------------------------------------------------

fn new_block(e: &mut Engine, size: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr()
}

/// `new BSSimpleList` (8 bytes): the block is constructed unless the allocation failed.
fn new_list(e: &mut Engine) -> u32 {
    let block = new_block(e, 8);
    if block != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    }
}

fn save_load_game(e: &Engine) -> u32 {
    e.global::<u32>(SAVE_LOAD_GAME_GLOBAL)
}

fn use_save_game_blocks(e: &mut Engine) -> bool {
    let save_load = save_load_game(e);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_2110,
        crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
            e,
            crate::word_as(save_load)
        )
    )
}

fn file_version(e: &mut Engine) -> u8 {
    let save_load = save_load_game(e);
    typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
    )
}

fn stream_position(e: &mut Engine) -> u32 {
    let save_load = save_load_game(e);
    typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(save_load))
    )
}

fn stream_write(e: &mut Engine, data: u32, size: u32) {
    let save_load = save_load_game(e);
    typed_call!(
        crate::forms::FAMILY,
        0x0085_79b0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy(
            e,
            crate::word_as(save_load),
            crate::word_as(data),
            crate::word_as(size)
        )
    );
}

fn stream_read(e: &mut Engine, data: u32, size: u32) {
    let save_load = save_load_game(e);
    typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(save_load),
            crate::word_as(data),
            crate::word_as(size)
        )
    );
}

/// Whether the "log the save sizes" byte is set.
fn save_size_logging(e: &mut Engine) -> bool {
    let flag = e
        .call(FLAG_BYTE_ADDRESS, &args![SAVE_SIZE_LOG_OBJECT])
        .u32();
    e.mem.u8(flag) != 0
}

/// The type name of a form (virtual slot `+0x130`, no arguments).
fn form_type_name(e: &mut Engine, form: u32) -> u32 {
    e.vcall(form, 0x130, &args![]).u32()
}

// ---- ScriptLocals ----------------------------------------------------------------------------

/// Empties and deletes one of the two lists a `ScriptLocals` owns.
fn free_item_list(e: &mut Engine, this: Ptr<ScriptLocals>, field: Field<ScriptLocals, u32>) {
    if e.get(this, field) == 0 {
        return;
    }
    loop {
        let list = e.get(this, field);
        if list_item(e, list) == 0 {
            break;
        }
        let list = e.get(this, field);
        let item = list_item(e, list);
        let list = e.get(this, field);
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(item))
        );
    }
    let list = e.get(this, field);
    if list != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
        );
    }
    e.set(this, field, 0);
}

// Typed from 005a8b80
/// Constructs `ScriptLocals`: clears its twenty bytes through the game's memset, then
/// explicitly clears the master script and effect data.
pub fn script_locals_construct(e: &mut Engine, this: Ptr<ScriptLocals>) -> Ptr<ScriptLocals> {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(e, crate::word_as(this), crate::word_as(0u32), 0x14u32)
    );
    e.set(this, ScriptLocals::m_pMasterScript, 0);
    e.set(this, ScriptLocals::m_pScriptEffectData, 0);
    this
}

// Typed from 005a8bc0
/// The destructor body of `ScriptLocals`: empties the action list and the variable list and
/// frees the script effect data.
pub fn fn_005a8bc0(e: &mut Engine, this: Ptr<ScriptLocals>) {
    typed_call!(FAMILY, 0x005a_8c00, fn_005a8c00(e, this));
    typed_call!(FAMILY, 0x005a_8c90, fn_005a8c90(e, this));
    let effect_data = e.get(this, ScriptLocals::m_pScriptEffectData);
    if effect_data != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(effect_data))
        );
    }
}

// Typed from 005a8c00
/// Frees every `ACTION_OBJECT` and the action list.
pub fn fn_005a8c00(e: &mut Engine, this: Ptr<ScriptLocals>) {
    free_item_list(e, this, ScriptLocals::m_pActionList);
}

// Typed from 005a8c90
/// Frees every `SCRIPT_LOCAL` and the variable list.
pub fn fn_005a8c90(e: &mut Engine, this: Ptr<ScriptLocals>) {
    free_item_list(e, this, ScriptLocals::m_pLocalList);
}

// Typed from 005a8f40
pub fn fn_005a8f40(e: &mut Engine, this: Ptr<ScriptLocals>, source: u32) {
    if e.get(this, ScriptLocals::m_pActionList) != 0 {
        typed_call!(FAMILY, 0x005a_8c00, fn_005a8c00(e, this));
    }
    if source == 0 {
        return;
    }
    let mut node = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, source));
    if node == 0 || list_is_empty(e, node) {
        return;
    }
    let mut destination = e.get(this, ScriptLocals::m_pActionList);
    while node != 0 {
        if list_item(e, node) == 0 {
            break;
        }
        let original = list_item(e, node);
        let copy = new_block(e, 8);
        let form = e.mem.u32(original);
        let flags = e.mem.u32(original + 4);
        e.mem.set_u32(copy, form);
        e.mem.set_u32(copy + 4, flags);
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), copy);
            if destination == 0 {
                let list = new_list(e);
                e.set(this, ScriptLocals::m_pActionList, list);
                crate::forms::unplaced_a_005::prepend(e, list, slot);
                destination = e.get(this, ScriptLocals::m_pActionList);
            } else {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5820,
                    crate::ai::actor_state::list_append(
                        e,
                        crate::word_as(destination),
                        crate::word_as(slot)
                    )
                );
                destination = list_next(e, destination);
            }
        });
        node = list_next(e, node);
    }
}

// Typed from 005a9460
pub fn fn_005a9460(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x1c4)
}

// Typed from 005a9480
/// Whether one of the master script's referenced objects has the variable id `variable_id`.
pub fn fn_005a9480(e: &mut Engine, this: Ptr<ScriptLocals>, variable_id: u32) -> bool {
    if e.get(this, ScriptLocals::m_pMasterScript) == 0 {
        return false;
    }
    let master = e.get(this, ScriptLocals::m_pMasterScript);
    let mut node = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(master))
    );
    while node != 0 {
        if list_item(e, node) == 0 {
            break;
        }
        let object = list_item(e, node);
        if e.mem.u32(object + 0xc) == variable_id {
            return true;
        }
        node = list_next(e, node);
    }
    false
}

/// Logs a save size message with the form being saved.
fn log_saved_size(e: &mut Engine, header: u32, size: u32, line: u32, formats: (u32, u32)) {
    if header != 0 {
        let header_id = e.mem.u32(header);
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(header_id))
        );
        let flags = e.mem.u32(header + 5);
        let name = form_type_name(e, form);
        let header_id = e.mem.u32(header);
        typed_call!(engine_core::typed::leaf::FAMILY, 0x0040_fbe0, engine_core::typed::leaf::nothing(e); words formats.0, size, header_id, name, flags, line, SOURCE_FILE);
    } else {
        typed_call!(engine_core::typed::leaf::FAMILY, 0x0040_fbe0, engine_core::typed::leaf::nothing(e); words formats.1, size, line, SOURCE_FILE);
    }
}

// Typed from 005a94f0
/// The size in bytes (a 16-bit count) the old save format needs for these locals.
pub fn fn_005a94f0(e: &mut Engine, this: Ptr<ScriptLocals>) -> u16 {
    let mut size: u16 = 0;
    if use_save_game_blocks(e) {
        size = size.wrapping_add(6);
    }
    size = size.wrapping_add(2);
    let mut node = e.get(this, ScriptLocals::m_pLocalList);
    while node != 0 {
        let variable = list_item(e, node);
        if variable != 0 && e.mem.f64(variable + 8) != 0.0 {
            let id = e.mem.u32(variable);
            if typed_call!(FAMILY, 0x005a_9480, fn_005a9480(e, this, id)) {
                size = size.wrapping_add(8);
            } else {
                size = size.wrapping_add(0xc);
            }
        }
        node = list_next(e, node);
    }
    size = size.wrapping_add(1);
    if e.get(this, ScriptLocals::m_pScriptEffectData) != 0 {
        size = size.wrapping_add(8);
    }
    if save_size_logging(e) {
        let save_load = save_load_game(e);
        let header = typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(save_load))
        );
        log_saved_size(
            e,
            header,
            u32::from(size),
            0x27e,
            (FORMAT_SAVE_SIZE_FORM, FORMAT_SAVE_SIZE_PLAIN),
        );
    }
    size
}

// Typed from 005a9670
/// Writes the locals in the old save format straight to the save/load game stream.
pub fn fn_005a9670(e: &mut Engine, this: Ptr<ScriptLocals>) {
    e.with_stack(0x20, |e, frame| old_save_body(e, this, frame.addr()));
}

fn old_save_body(e: &mut Engine, this: Ptr<ScriptLocals>, frame: u32) {
    let marker = frame;
    let block_size = frame + 4;
    let count = frame + 8;
    let id_word = frame + 0xc;
    let numeric = frame + 0x10;
    let flag = frame + 0x14;
    let mut block_position = 0u32;
    let mut start = stream_position(e);
    if save_size_logging(e) {
        start = stream_position(e);
    }
    if use_save_game_blocks(e) {
        e.mem.set_u32(marker, BLOCK_MARKER);
        stream_write(e, marker, 4);
        block_position = stream_position(e);
        stream_write(e, block_size, 2);
    }
    e.mem.set_u16(count, 0);
    let count_position = stream_position(e);
    stream_write(e, count, 2);
    let mut node = e.get(this, ScriptLocals::m_pLocalList);
    while node != 0 {
        let variable = list_item(e, node);
        if variable != 0 && e.mem.f64(variable + 8) != 0.0 {
            let id = e.mem.u32(variable);
            if typed_call!(FAMILY, 0x005a_9480, fn_005a9480(e, this, id)) {
                e.mem.set_u32(numeric, 0);
                typed_call!(
                    crate::scripts::FAMILY,
                    0x005a_cc90,
                    crate::scripts::tesscript::fn_005acc90(
                        e,
                        crate::word_as(numeric),
                        crate::word_as(variable + 8)
                    )
                );
                e.mem.set_u32(id_word, e.mem.u32(variable) | 0x8000_0000);
                stream_write(e, id_word, 4);
                let save_load = save_load_game(e);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0085_7a10,
                    crate::forms::record_streams::tes_save_load_game_save_numeric_id(
                        e,
                        crate::word_as(save_load),
                        crate::word_as(numeric),
                        crate::word_as(4u32)
                    )
                );
            } else {
                stream_write(e, variable, 4);
                stream_write(e, variable + 8, 8);
            }
            let saved = e.mem.u16(count);
            e.mem.set_u16(count, saved.wrapping_add(1));
        }
        node = list_next(e, node);
    }
    let saved = e.mem.u16(count);
    e.mem.set_u16(count_position, saved);
    let effect_data = e.get(this, ScriptLocals::m_pScriptEffectData);
    e.mem.set_u8(flag, u8::from(effect_data != 0));
    stream_write(e, flag, 1);
    if e.mem.u8(flag) != 0 {
        let effect_data = e.get(this, ScriptLocals::m_pScriptEffectData);
        stream_write(e, effect_data, 8);
    }
    if save_size_logging(e) {
        let end = stream_position(e);
        let save_load = save_load_game(e);
        let header = typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(save_load))
        );
        log_saved_size(
            e,
            header,
            end.wrapping_sub(start),
            0x2b6,
            (FORMAT_SAVE_FORM, FORMAT_SAVE_PLAIN),
        );
    }
    if use_save_game_blocks(e) {
        let end = stream_position(e);
        if end > block_position.wrapping_add(0xffff) {
            e.call(
                SCRIPT_LOG,
                &args![FORMAT_BLOCK_TOO_LARGE, SOURCE_FILE, 0x2b6u32],
            );
        }
        e.mem
            .set_u16(block_position, low_u16(end.wrapping_sub(block_position)));
    }
}

/// Logs a load error with the form being loaded.
fn log_loading_form(
    e: &mut Engine,
    header: u32,
    form: u32,
    leading: &[u32],
    line: u32,
    formats: (u32, u32),
) {
    let mut words: Vec<u32> = Vec::new();
    if header != 0 {
        let flags = e.mem.u32(header + 5);
        let version = u32::from(e.mem.u8(header + 9));
        let header_id = e.mem.u32(header);
        let name = form_type_name(e, form);
        words.push(formats.0);
        words.extend_from_slice(leading);
        words.extend_from_slice(&[SOURCE_FILE, line, header_id, name, version, flags]);
    } else {
        let version = u32::from(file_version(e));
        words.push(formats.1);
        words.extend_from_slice(leading);
        words.extend_from_slice(&[SOURCE_FILE, line, version]);
    }
    e.call(SCRIPT_LOG, &words);
}

/// The header of the form being loaded and the form it names.
fn loading_form(e: &mut Engine) -> (u32, u32) {
    let save_load = save_load_game(e);
    let header = typed_call!(
        crate::forms::FAMILY,
        0x004f_d3c0,
        crate::forms::fields::read_u32_at_84(e, crate::word_as(save_load))
    );
    let form = if header != 0 {
        let header_id = e.mem.u32(header);
        typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(header_id))
        )
    } else {
        0
    };
    (header, form)
}

// Typed from 005a9950
/// Reads the locals in the old save format, calling `SetVariable` for each saved variable.
pub fn fn_005a9950(e: &mut Engine, this: Ptr<ScriptLocals>) {
    e.with_stack(0x20, |e, frame| old_load_body(e, this, frame.addr()));
}

fn old_load_body(e: &mut Engine, this: Ptr<ScriptLocals>, frame: u32) {
    let marker = frame;
    let block_size = frame + 4;
    let count = frame + 8;
    let id_word = frame + 0xc;
    let value = frame + 0x10;
    let numeric = frame + 0x18;
    let flag = frame + 0x1c;
    let mut block_start = 0u32;
    if use_save_game_blocks(e) {
        stream_read(e, marker, 4);
        if e.mem.u32(marker) != BLOCK_MARKER {
            let (header, form) = loading_form(e);
            log_loading_form(
                e,
                header,
                form,
                &[],
                0x2bc,
                (FORMAT_BLOCK_HEADER_FORM, FORMAT_BLOCK_HEADER_PLAIN),
            );
        }
        block_start = stream_position(e);
        stream_read(e, block_size, 2);
    }
    stream_read(e, count, 2);
    let total = i32::from(e.mem.u16(count));
    let mut index = 0i32;
    while index < total {
        e.mem.set_u32(id_word, 0);
        e.mem.set_f64(value, 0.0);
        if file_version(e) >= 0x75 {
            stream_read(e, id_word, 4);
            if e.mem.u32(id_word) & 0x8000_0000 != 0 {
                let id = e.mem.u32(id_word) & 0x7fff_ffff;
                e.mem.set_u32(id_word, id);
                let save_load = save_load_game(e);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0085_7aa0,
                    crate::forms::actor_forms::tes_save_load_game_load_numeric_id(
                        e,
                        crate::word_as(save_load),
                        crate::word_as(numeric),
                        crate::word_as(4u32)
                    )
                );
                typed_call!(
                    crate::scripts::FAMILY,
                    0x005a_cc70,
                    crate::scripts::tesscript::script_put_numeric_id_in_double(
                        e,
                        crate::word_as(numeric),
                        crate::word_as(value)
                    )
                );
            } else {
                stream_read(e, value, 8);
            }
        }
        if file_version(e) < 0x75 {
            stream_read(e, id_word, 4);
            stream_read(e, value, 8);
        }
        let variable = super::run::quiet_double(e.mem.f64(value));
        let id = e.mem.u32(id_word);
        typed_call!(
            crate::scripts::FAMILY,
            0x005a_9290,
            crate::scripts::run::set_variable(
                e,
                crate::word_as(this),
                crate::word_as(id),
                variable
            )
        );
        index += 1;
    }
    stream_read(e, flag, 1);
    if e.mem.u8(flag) != 0 {
        let effect_data = new_block(e, 8);
        e.set(this, ScriptLocals::m_pScriptEffectData, effect_data);
        stream_read(e, effect_data, 8);
    }
    if use_save_game_blocks(e) {
        let current = stream_position(e);
        let (header, form) = loading_form(e);
        let expected = u32::from(e.mem.u16(block_size)).wrapping_add(block_start);
        if current > expected {
            log_loading_form(
                e,
                header,
                form,
                &[current - expected],
                0x2eb,
                (FORMAT_OVERRUN_FORM, FORMAT_OVERRUN_PLAIN),
            );
        } else if current < expected {
            log_loading_form(
                e,
                header,
                form,
                &[expected - current],
                0x2eb,
                (FORMAT_UNDERRUN_FORM, FORMAT_UNDERRUN_PLAIN),
            );
        }
    }
}

// Typed from 005a9d00
pub fn fn_005a9d00(e: &mut Engine, this: Ptr<ScriptLocals>) {
    reset_locals(e, this);
}

// Both reset entries call the cleanup routines directly. Neither dispatches the other.
fn reset_locals(e: &mut Engine, this: Ptr<ScriptLocals>) {
    typed_call!(FAMILY, 0x005a_8c90, fn_005a8c90(e, this));
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_8ea0,
        crate::scripts::run::clear_action_flags(e, crate::word_as(this))
    );
    let master = e.get(this, ScriptLocals::m_pMasterScript);
    if master != 0 {
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005a_c020,
            crate::scripts::tesscript::fn_005ac020(e, crate::word_as(master))
        );
        e.set(this, ScriptLocals::m_pLocalList, list);
    }
    let effect_data = e.get(this, ScriptLocals::m_pScriptEffectData);
    if effect_data != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(effect_data))
        );
    }
    e.set(this, ScriptLocals::m_pScriptEffectData, 0);
}

// Typed from 005a9d60
pub fn fn_005a9d60(e: &mut Engine) {
    let tls = e.tls();
    e.mem.set_u32(tls + TLS_LAST_LOCALS, 0);
    e.mem.set_u32(tls + TLS_LAST_VARIABLE_ID, 0xffff_ffff);
    e.mem.set_u32(tls + TLS_LAST_VARIABLE, 0);
}

// Typed from 005a9db0
/// `ScriptLocals::SaveGame`: writes the locals into a `BGSSaveGameBuffer`.
pub fn script_locals_save_game(e: &mut Engine, this: Ptr<ScriptLocals>, buffer: Ptr) {
    e.with_stack(0x10, |e, frame| {
        let id_word = frame.addr();
        let numeric = frame.addr() + 4;
        let flag = frame.addr() + 8;
        let mut count = 0u32;
        let position = typed_call!(
            crate::save::FAMILY,
            0x0086_5f20,
            crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
        );
        let mut node = e.get(this, ScriptLocals::m_pLocalList);
        while node != 0 {
            let variable = list_item(e, node);
            if variable != 0 && e.mem.f64(variable + 8) != 0.0 {
                let id = e.mem.u32(variable);
                if typed_call!(FAMILY, 0x005a_9480, fn_005a9480(e, this, id)) {
                    e.mem.set_u32(numeric, 0);
                    typed_call!(
                        crate::scripts::FAMILY,
                        0x005a_cc90,
                        crate::scripts::tesscript::fn_005acc90(
                            e,
                            crate::word_as(numeric),
                            crate::word_as(variable + 8)
                        )
                    );
                    // PC 005a9e37 reloads the ID after the conversion helper.
                    e.mem.set_u32(id_word, e.mem.u32(variable) | 0x8000_0000);
                    typed_call!(
                        crate::save::FAMILY,
                        0x0086_5e50,
                        crate::save::savegame_buffer::save_bytes(
                            e,
                            crate::word_as(buffer),
                            crate::word_as(id_word),
                            4u32,
                            0u32
                        )
                    );
                    let form_id = e.mem.u32(numeric);
                    typed_call!(
                        crate::save::FAMILY,
                        0x0086_5db0,
                        crate::save::refs::save_numeric_form_id(
                            e,
                            crate::word_as(buffer),
                            crate::word_as(form_id),
                            0u32
                        )
                    );
                } else {
                    typed_call!(
                        crate::save::FAMILY,
                        0x0086_5e50,
                        crate::save::savegame_buffer::save_bytes(
                            e,
                            crate::word_as(buffer),
                            crate::word_as(variable),
                            4u32,
                            0u32
                        )
                    );
                    typed_call!(
                        crate::save::FAMILY,
                        0x0086_5e50,
                        crate::save::savegame_buffer::save_bytes(
                            e,
                            crate::word_as(buffer),
                            crate::word_as(variable + 8),
                            8u32,
                            0u32
                        )
                    );
                }
                count += 1;
            }
            node = list_next(e, node);
        }
        typed_call!(
            crate::save::FAMILY,
            0x0086_5ff0,
            crate::save::savegame_buffer::finish_variable_value(
                e,
                crate::word_as(buffer),
                crate::word_as(count),
                crate::word_as(position)
            )
        );
        let effect_data = e.get(this, ScriptLocals::m_pScriptEffectData);
        e.mem.set_u8(flag, u8::from(effect_data != 0));
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(flag),
                1u32,
                0u32
            )
        );
        // PC 005a9ece tests the live stack byte, then reloads the pointer.
        if e.mem.u8(flag) != 0 {
            let effect_data = e.get(this, ScriptLocals::m_pScriptEffectData);
            typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(effect_data),
                    8u32,
                    0u32
                )
            );
        }
        let any_form_flag = typed_call!(
            crate::game_update::FAMILY,
            0x005a_8ef0,
            crate::game_update::script_blocks::has_event(e, crate::word_as(this), 0u32, 0x1000u32)
        );
        e.mem.set_u8(flag, u8::from(any_form_flag));
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(flag),
                1u32,
                0u32
            )
        );
    });
}

// Typed from 005a9f20
/// `ScriptLocals::LoadGame`: reads what `script_locals_save_game` wrote from a
/// `BGSLoadGameBuffer`.
pub fn script_locals_load_game(e: &mut Engine, this: Ptr<ScriptLocals>, buffer: Ptr) {
    e.with_stack(0x20, |e, frame| {
        let id_word = frame.addr();
        let numeric = frame.addr() + 4;
        let value = frame.addr() + 8;
        let effect_flag = frame.addr() + 0x10;
        let action_flag = frame.addr() + 0x11;
        let count = typed_call!(
            crate::save::FAMILY,
            0x0086_4a60,
            crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
        );
        let mut index = 0u32;
        while index < count {
            e.mem.set_f64(value, 0.0);
            e.mem.set_u32(id_word, 0);
            typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(id_word),
                    4u32
                )
            );
            if e.mem.u32(id_word) & 0x8000_0000 != 0 {
                let id = e.mem.u32(id_word) & 0x7fff_ffff;
                e.mem.set_u32(id_word, id);
                e.mem.set_u32(numeric, 0);
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_48e0,
                    crate::save::load_game_buffer::load_form_id_into(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(numeric)
                    )
                );
                typed_call!(
                    crate::scripts::FAMILY,
                    0x005a_cc70,
                    crate::scripts::tesscript::script_put_numeric_id_in_double(
                        e,
                        crate::word_as(numeric),
                        crate::word_as(value)
                    )
                );
            } else {
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_4980,
                    crate::save::load_game_buffer::load_raw(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(value),
                        8u32
                    )
                );
            }
            let variable = super::run::quiet_double(e.mem.f64(value));
            let id = e.mem.u32(id_word);
            typed_call!(
                crate::scripts::FAMILY,
                0x005a_9290,
                crate::scripts::run::set_variable(
                    e,
                    crate::word_as(this),
                    crate::word_as(id),
                    variable
                )
            );
            index += 1;
        }
        e.mem.set_u8(effect_flag, 0);
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(effect_flag),
                1u32
            )
        );
        if e.mem.u8(effect_flag) != 0 {
            let effect_data = new_block(e, 8);
            e.set(this, ScriptLocals::m_pScriptEffectData, effect_data);
            typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(effect_data),
                    8u32
                )
            );
        }
        e.mem.set_u8(action_flag, 0);
        let version = e.vcall(buffer.addr(), 0, &args![]).u8();
        if version >= 0x15 {
            typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(action_flag),
                    1u32
                )
            );
        }
        if e.get(this, ScriptLocals::m_pActionList) == 0 {
            let second = e.vcall(buffer.addr(), 8, &args![]).u32();
            let master = e.get(this, ScriptLocals::m_pMasterScript);
            let manager = typed_call!(
                crate::scripts::FAMILY,
                0x005e_24d0,
                crate::scripts::run::manager_instance(e)
            )
            .addr();
            typed_call!(
                crate::scripts::FAMILY,
                0x005e_2730,
                crate::scripts::run::manager_init_action_list(
                    e,
                    crate::word_as(manager),
                    crate::word_as(master),
                    crate::word_as(second),
                    crate::word_as(this)
                )
            );
        } else {
            typed_call!(
                crate::scripts::FAMILY,
                0x005a_8ea0,
                crate::scripts::run::clear_action_flags(e, crate::word_as(this))
            );
        }
        if e.mem.u8(action_flag) != 0 {
            typed_call!(
                crate::scripts::FAMILY,
                0x005a_8e20,
                crate::scripts::run::set_locals_action_flag(
                    e,
                    crate::word_as(this),
                    0u32,
                    0x1000u32
                )
            );
        }
    });
}

// Typed from 005aa090
pub fn fn_005aa090(e: &mut Engine, this: Ptr<ScriptLocals>, _unused_0: u32) {
    reset_locals(e, this);
}

// ---- Second half of the unit: the Script form, its lists, loading and running ------------------
//
// The translation's functions `005aa0f0` to `005acc90`. The callees are the game's, by address,
// except the ones of this family, which go through `typed_call!` as the translation makes them.

/// The `Script`'s vtable and its base-class constructor and destructor.
const SCRIPT_VTABLE: u32 = 0x0103_7094;
/// The form-type setter (`004f15a0(form, type)`).
const SET_FORM_TYPE: u32 = 0x004f_15a0;
/// `Script` methods the copy of a result script reaches: `SetCompileData(size, data)`, the copies
/// of its referenced objects and variables and `SetText(text)`.
/// The TLS byte `Script::m_bSystemOutput`.
const TLS_SYSTEM_OUTPUT: u32 = 0x268;

/// The `SCRIPT_HEADER` embedded in a `Script`.
#[inline]
fn header_of(this: Ptr<Script>) -> Ptr<ScriptHeader> {
    this.byte_add(Script::m_header.off).cast()
}

/// The name of a `Script` as the game shows it (virtual `+0x130`).
fn script_type_name(e: &mut Engine, this: Ptr<Script>) -> u32 {
    form_type_name(e, this.addr())
}

fn delete_block(e: &mut Engine, block: u32) {
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(block))
    );
}

// Typed from 005aa0f0
pub fn script_script(e: &mut Engine, this: Ptr<Script>) -> Ptr<Script> {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), SCRIPT_VTABLE);
    let ref_objects = this.byte_add(Script::listRefObjects.off);
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(ref_objects))
    );
    let variables = this.byte_add(Script::listVariables.off);
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(variables))
    );
    typed_call!(FAMILY, 0x005a_a220, fn_005aa220(e, this));
    this
}

// Typed from 005aa170
/// Scalar deleting destructor of `Script`: destroys it and, with bit 0 of `flags`, frees the
/// block.
pub fn fn_005aa170(e: &mut Engine, this: Ptr<Script>, flags: u32) -> Ptr<Script> {
    e.call(0x005a_a1a0, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 005aa1a0
/// The destructor body of `Script`: sets the vtable, releases text, data and lists
/// (`fn_005aa2a0`), destroys the two embedded lists and the form base.
pub fn fn_005aa1a0(e: &mut Engine, this: Ptr<Script>) {
    e.mem.set_u32(this.addr(), SCRIPT_VTABLE);
    typed_call!(FAMILY, 0x005a_a2a0, fn_005aa2a0(e, this));
    let variables = this.byte_add(Script::listVariables.off);
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(variables))
    );
    let ref_objects = this.byte_add(Script::listRefObjects.off);
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(ref_objects))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 005aa220
pub fn fn_005aa220(e: &mut Engine, this: Ptr<Script>) {
    let header = header_of(this);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(e, crate::word_as(header), crate::word_as(0u32), 0x14u32)
    );
    e.set(this, Script::m_data, 0u32);
    e.set(this, Script::m_text, 0u32);
    let tls = e.tls();
    e.mem.set_u8(tls + TLS_SYSTEM_OUTPUT, 0);
    e.set(this, Script::pOwnerQuest, 0u32);
    e.set(this, Script::fProfilerTimer, 0.0);
    e.set(this, Script::fQuestScriptDelay, 0.0);
    e.set(this, Script::fQuestScriptGetSecondsBuffer, 0.0);
    e.call(SET_FORM_TYPE, &args![this, 0x11u32]);
}

// Typed from 005aa2a0
pub fn fn_005aa2a0(e: &mut Engine, this: Ptr<Script>) {
    let data = e.get(this, Script::m_data);
    delete_block(e, data);
    let text = e.get(this, Script::m_text);
    delete_block(e, text);
    typed_call!(FAMILY, 0x005a_a2e0, fn_005aa2e0(e, this));
    typed_call!(FAMILY, 0x005a_a350, fn_005aa350(e, this));
}

// Typed from 005aa2e0
pub fn fn_005aa2e0(e: &mut Engine, this: Ptr<Script>) {
    let list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43e0,
        crate::scripts::commands::fn_005d43e0(e, crate::word_as(this))
    );
    while list != 0 && !list_is_empty(e, list) {
        let item = list_item(e, list);
        if item != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0061_cb30,
                crate::forms::destroy::testopicinfo_scalar_deleting_destructor_1(
                    e,
                    crate::word_as(item),
                    1u32
                )
            );
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
}

// Typed from 005aa350
pub fn fn_005aa350(e: &mut Engine, this: Ptr<Script>) {
    let tls = e.tls();
    if e.mem.u32(tls + TLS_LAST_REF_SEARCH_SCRIPT) == this.addr() {
        e.mem.set_u32(tls + TLS_LAST_REF_SEARCH_SCRIPT, 0);
    }
    let list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    while list != 0 && !list_is_empty(e, list) {
        let item = list_item(e, list);
        if item != 0 {
            typed_call!(FAMILY, 0x005a_a3f0, fn_005aa3f0(e, Ptr::new(item), 1));
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
}

// Typed from 005aa3f0
pub fn fn_005aa3f0(e: &mut Engine, this: Ptr<ScriptReferencedObject>, flags: u32) -> Ptr {
    typed_call!(
        crate::dispatch::FAMILY,
        0x007d_9ec0,
        crate::dispatch::forward::startmenu_forward_string_destruct(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this.cast()
}

// Typed from 005aa420
pub fn script_copy_result_script(e: &mut Engine, this: Ptr<Script>, other: Ptr<Script>) {
    if other.is_null() {
        return;
    }
    let other_header = typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(other))
    );
    let header = header_of(this);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(header),
            crate::word_as(other_header),
            0x14u32
        )
    );
    e.set(header, ScriptHeader::variableCount, 0u32);
    let compile_data = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, other));
    let data_size = e.get(header, ScriptHeader::dataSize);
    typed_call!(
        FAMILY,
        0x005a_ae70,
        script_set_compile_data(e, this, data_size, compile_data)
    );
    typed_call!(FAMILY, 0x005a_a350, fn_005aa350(e, this));
    let own_refs = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    let other_refs = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(other))
    );
    typed_call!(
        FAMILY,
        0x005a_b7f0,
        fn_005ab7f0(e, other_refs, own_refs, this.addr())
    );
    typed_call!(FAMILY, 0x005a_a2e0, fn_005aa2e0(e, this));
    let own_vars = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43e0,
        crate::scripts::commands::fn_005d43e0(e, crate::word_as(this))
    );
    let other_vars = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43e0,
        crate::scripts::commands::fn_005d43e0(e, crate::word_as(other))
    );
    typed_call!(
        FAMILY,
        0x005a_b930,
        fn_005ab930(e, other_vars, own_vars, this.addr())
    );
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x0055_b980,
        crate::ai_queries::queries::word_at_2c(e, crate::word_as(other))
    ) != 0
    {
        let text = typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(other))
        );
        typed_call!(FAMILY, 0x005a_be50, script_set_text(e, this, text));
    } else {
        typed_call!(FAMILY, 0x005a_be50, script_set_text(e, this, 0));
    }
    let flag = u32::from(u8::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(other))
    )));
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), crate::word_as(flag))
    );
}
/// Byte that is non-zero while the fade-out of a disabled reference counts.
const FADE_ENABLED_BYTE: u32 = 0x011a_d7b4;
/// `0.0` as a double.
const ZERO_DOUBLE: u32 = 0x0101_2060;

/// Runs `body` with the pending-reference critical section held
/// (`004538a0(cs, 0)` ... `004538c0(cs)`).
fn with_reference_lock<R>(e: &mut Engine, body: impl FnOnce(&mut Engine) -> R) -> R {
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(
            e,
            crate::word_as(SCRIPT_REF_LIST_CRITICAL_SECTION),
            0u32
        )
    );
    let result = body(e);
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(
            e,
            crate::word_as(SCRIPT_REF_LIST_CRITICAL_SECTION)
        )
    );
    result
}

// Typed from 005aa500
pub fn script_add_pending_disabled_reference(e: &mut Engine, reference: u32, fade: u8) {
    with_reference_lock(e, |e| {
        if reference == 0 {
            return;
        }
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), reference);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(REFERENCES_TO_ENABLE),
                    crate::word_as(slot)
                )
            );
            if fade == 0 {
                if !typed_call!(
                    FAMILY,
                    0x005a_a630,
                    script_is_pending_disabled_reference(e, reference)
                ) {
                    crate::forms::unplaced_a_005::prepend(e, REFERENCES_TO_DISABLE, slot);
                }
            } else if !typed_call!(
                FAMILY,
                0x005a_a6d0,
                script_is_pending_fade_disabled_reference(e, reference)
            ) {
                crate::forms::unplaced_a_005::prepend(e, REFERENCES_TO_FADE_DISABLE, slot);
            }
        });
    });
}

// Typed from 005aa580
pub fn script_add_pending_enabled_reference(e: &mut Engine, reference: u32) {
    with_reference_lock(e, |e| {
        if reference == 0 {
            return;
        }
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), reference);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(REFERENCES_TO_DISABLE),
                    crate::word_as(slot)
                )
            );
            if !typed_call!(
                FAMILY,
                0x005a_a680,
                script_is_pending_enabled_reference(e, reference)
            ) {
                crate::forms::unplaced_a_005::prepend(e, REFERENCES_TO_ENABLE, slot);
            }
        });
    });
}

// Typed from 005aa5d0
pub fn script_remove_delayed_script_action_reference(e: &mut Engine, reference: u32) {
    if reference == 0 {
        return;
    }
    with_reference_lock(e, |e| {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), reference);
            for list in [
                REFERENCES_TO_ENABLE,
                REFERENCES_TO_DISABLE,
                REFERENCES_TO_FADE_DISABLE,
                REFERENCES_TO_DELETE,
            ] {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5330,
                    crate::ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        crate::word_as(list),
                        crate::word_as(slot)
                    )
                );
            }
        });
    });
}

/// Whether `reference` (non-null) is in `list`, under the lock.
fn is_pending_in(e: &mut Engine, list: u32, reference: u32) -> bool {
    with_reference_lock(e, |e| {
        let mut found = false;
        if reference != 0 {
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), reference);
                if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005f_65d0,
                    crate::forms::record_values::list_contains(
                        e,
                        crate::word_as(list),
                        crate::word_as(slot)
                    )
                ))
                .bool()
                {
                    found = true;
                }
            });
        }
        found
    })
}

// Typed from 005aa630
pub fn script_is_pending_disabled_reference(e: &mut Engine, reference: u32) -> bool {
    is_pending_in(e, REFERENCES_TO_DISABLE, reference)
}

// Typed from 005aa680
pub fn script_is_pending_enabled_reference(e: &mut Engine, reference: u32) -> bool {
    is_pending_in(e, REFERENCES_TO_ENABLE, reference)
}

// Typed from 005aa6d0
pub fn script_is_pending_fade_disabled_reference(e: &mut Engine, reference: u32) -> bool {
    is_pending_in(e, REFERENCES_TO_FADE_DISABLE, reference)
}

// Typed from 005aa720
pub fn script_run_delayed_script_actions_on_references(e: &mut Engine) {
    with_reference_lock(e, |e| {
        while !list_is_empty(e, REFERENCES_TO_ENABLE) {
            let reference = list_item(e, REFERENCES_TO_ENABLE);
            typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(REFERENCES_TO_ENABLE))
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_3f40,
                crate::cell_refs::object_refr_p4::fn_00573f40(e, crate::word_as(reference))
            );
        }
        while !list_is_empty(e, REFERENCES_TO_DISABLE) {
            let reference = list_item(e, REFERENCES_TO_DISABLE);
            typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(REFERENCES_TO_DISABLE))
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_4400,
                crate::cell_refs::object_refr_p4::tes_object_refr_disable(
                    e,
                    crate::word_as(reference)
                )
            );
        }
        let mut node = REFERENCES_TO_FADE_DISABLE;
        while node != 0 && !list_is_empty(e, node) {
            let mut following = list_next(e, node);
            let reference = list_item(e, node);
            let object = e.vcall(reference, 0x1d0, &args![]).u32();
            let target = if object != 0 {
                e.vcall(object, 0x10, &args![]).u32()
            } else {
                0
            };
            if target == 0 || !typed_call!(FAMILY, 0x005a_a8c0, fn_005aa8c0(e, Ptr::new(target))) {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_4400,
                    crate::cell_refs::object_refr_p4::tes_object_refr_disable(
                        e,
                        crate::word_as(reference)
                    )
                );
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), reference);
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5330,
                        crate::ai::combat_behavior::remove_list_item_by_pointer(
                            e,
                            crate::word_as(REFERENCES_TO_FADE_DISABLE),
                            crate::word_as(slot)
                        )
                    );
                });
                if node == REFERENCES_TO_FADE_DISABLE {
                    following = REFERENCES_TO_FADE_DISABLE;
                }
            }
            node = following;
        }
        while !list_is_empty(e, REFERENCES_TO_DELETE) {
            let reference = list_item(e, REFERENCES_TO_DELETE);
            typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(REFERENCES_TO_DELETE))
            );
            if reference != 0 {
                e.vcall(reference, 0x10, &args![1u32]);
            }
        }
    });
}

// Typed from 005aa8c0
pub fn fn_005aa8c0(e: &mut Engine, this: Ptr) -> bool {
    if !typed_call!(FAMILY, 0x005a_a910, fn_005aa910(e, this))
        && e.global::<u8>(FADE_ENABLED_BYTE) != 0
    {
        let value = f64::from(e.mem.f32(this.addr().wrapping_add(0xb8)));
        let zero: f64 = e.global(ZERO_DOUBLE);
        if value.partial_cmp(&zero) != Some(std::cmp::Ordering::Greater) {
            return false;
        }
    }
    true
}

// Typed from 005aa910
/// Whether the object has flag `0x8000` in the word at +0x30 (`00456630`).
pub fn fn_005aa910(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(
        leaf::FAMILY,
        0x0045_6630,
        leaf::flags_at_30_any(e, this, 0x8000u32)
    )
}

// Typed from 005aa930
pub fn script_save_pending_references(e: &mut Engine, buffer: Ptr) {
    with_reference_lock(e, |e| {
        for list in [
            REFERENCES_TO_ENABLE,
            REFERENCES_TO_DISABLE,
            REFERENCES_TO_DELETE,
            REFERENCES_TO_FADE_DISABLE,
        ] {
            let mut count = 0u32;
            let position = typed_call!(
                crate::save::FAMILY,
                0x0086_5f20,
                crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
            );
            let mut node = list;
            while node != 0 {
                let reference = list_item(e, node);
                if reference != 0 {
                    typed_call!(
                        crate::save::FAMILY,
                        0x0086_5df0,
                        crate::save::refs::save_form_id(
                            e,
                            crate::word_as(buffer),
                            crate::word_as(reference),
                            0u32
                        )
                    );
                    count += 1;
                }
                node = list_next(e, node);
            }
            typed_call!(
                crate::save::FAMILY,
                0x0086_5ff0,
                crate::save::savegame_buffer::finish_variable_value(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(count),
                    crate::word_as(position)
                )
            );
        }
    });
}

// Typed from 005aaaf0
pub fn script_load_pending_references(e: &mut Engine, buffer: Ptr) {
    with_reference_lock(e, |e| {
        let lists = [
            REFERENCES_TO_ENABLE,
            REFERENCES_TO_DISABLE,
            REFERENCES_TO_DELETE,
            REFERENCES_TO_FADE_DISABLE,
        ];
        for list in lists {
            typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(list))
            );
        }
        for list in lists {
            let count = typed_call!(
                crate::save::FAMILY,
                0x0086_4a60,
                crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
            );
            for _ in 0..count {
                let block = new_block(e, 0x68);
                if block != 0 {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0055_a2f0,
                        crate::cell_refs::operations::tes_object_refr_tes_object_refr(
                            e,
                            crate::word_as(block)
                        )
                    );
                }
                let id = typed_call!(
                    crate::save::FAMILY,
                    0x0086_48a0,
                    crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
                );
                let form = typed_call!(
                    crate::forms::FAMILY,
                    0x0048_39c0,
                    crate::forms::tesform::form_by_id(e, crate::word_as(id))
                );
                let reference = e
                    .call(
                        RT_DYNAMIC_CAST,
                        &args![form, 0u32, RTTI_SOURCE_FORM, RTTI_TARGET_REFERENCE, 0u32],
                    )
                    .u32();
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), reference);
                    crate::forms::unplaced_a_005::prepend(e, list, slot);
                });
            }
        }
    });
}

// Typed from 005aae20
pub fn fn_005aae20(e: &mut Engine) {
    with_reference_lock(e, |e| {
        for list in [
            REFERENCES_TO_ENABLE,
            REFERENCES_TO_DISABLE,
            REFERENCES_TO_DELETE,
            REFERENCES_TO_FADE_DISABLE,
        ] {
            typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(list))
            );
        }
    });
}

// ---- Compile data, Init and InitItem ----------------------------------------------------------

const STRING_COMPARE: u32 = 0x0040_4dc0;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
/// `00474cb0(script)`, a test on a script that `fn_005ab040` combines with the name length.
const SCRIPT_IS_NAMED_CHECK: u32 = 0x0047_4cb0;
/// The string constructor (`004037b0(this)`), the copy (`00501c10(this, source)`) that
/// `fn_005ab8b0` runs on a referenced object, and `BSStringT::Set(text, 0)` (`004037f0`).
/// `SCRIPT_REFERENCED_OBJECT` constructor (`00500910(block)`).
/// Virtual slots of a `Script` (byte offsets): the load of the object bounds (`+0xE0`), the
/// editor id setter (`+0x134`), the "set delete" (`+0xC4`) and "set altered" (`+0xC8`), and the
/// clean-up (`+0x88`).
const SLOT_LOAD_BOUNDS: u32 = 0xe0;
const SLOT_SET_EDITOR_ID: u32 = 0x134;
const SLOT_SET_DELETED: u32 = 0xc4;
const SLOT_SET_ALTERED: u32 = 0xc8;
const SLOT_INIT_ITEM: u32 = 0x88;
/// The quest delay setting: its object, the accessor `00403e20(object)` of the float, the table
/// of eight halvings (`011cad20`), the counter of quest scripts initialized (`011cad40`), the
/// divisor as a double (`01011590`) and `00792760(quest)`, the float added to a quest script's
/// delay.
const QUEST_DELAY_SETTING: u32 = 0x011c_ac68;
const QUEST_DELAY_ACCESSOR: u32 = 0x0040_3e20;
const QUEST_DELAY_TABLE: u32 = 0x011c_ad20;
const QUEST_DELAY_COUNTER: u32 = 0x011c_ad40;
const QUEST_DELAY_DIVISOR: u32 = 0x0101_1590;
/// The source lines of the scope guards.
const INIT_ITEM_SCOPE_LINE: u32 = 0xab5;
const BUILD_LOCALS_SCOPE_LINE: u32 = 0xcde;
const COPY_VARIABLES_SCOPE_LINE: u32 = 0xceb;
const COMPILE_AND_RUN_SCOPE_LINE: u32 = 0xd53;

/// Runs `body` between the scope guard `00404eb0(guard, 0x15, 1, file, line)` and
/// `00404ee0(guard)` (the guard is a local of the game).
fn with_scope_guard<R>(e: &mut Engine, line: u32, body: impl FnOnce(&mut Engine) -> R) -> R {
    e.with_stack(4, |e, guard| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                0x15u32,
                1u8,
                crate::word_as(SOURCE_FILE),
                crate::word_as(line)
            )
        );
        let result = body(e);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
        result
    })
}

/// A double stored as a float (`FSTP dword`).
#[allow(clippy::cast_possible_truncation)]
#[inline]
fn to_float(value: f64) -> f32 {
    value as f32
}

/// `new` of `size` bytes zeroed (`005aaee0(1, size)`).
fn new_zeroed(e: &mut Engine, size: u32) -> u32 {
    typed_call!(FAMILY, 0x005a_aee0, fn_005aaee0(e, 1, size))
}

/// Adds `item` at the tail of `list` (the game passes the address of a local that holds it).
fn list_add_tail(e: &mut Engine, list: u32, item: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5820,
            crate::ai::actor_state::list_append(e, crate::word_as(list), crate::word_as(slot))
        );
    });
}

/// The form-type byte of a form (`00401170`).
fn form_type(e: &mut Engine, form: u32) -> u32 {
    u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    ))
}

/// Whether bit 3 of the form flags of `form` is set (`004013e0`).
fn form_flag_bit_3(e: &mut Engine, form: u32) -> bool {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(form))
    )
}

// Typed from 005aae70
pub fn script_set_compile_data(e: &mut Engine, this: Ptr<Script>, size: u32, data: u32) {
    let old = e.get(this, Script::m_data);
    delete_block(e, old);
    e.set(this, Script::m_data, 0u32);
    let header = header_of(this);
    e.set(header, ScriptHeader::dataSize, size);
    if e.get(header, ScriptHeader::dataSize) != 0 {
        let size = e.get(header, ScriptHeader::dataSize);
        let block = new_zeroed(e, size);
        e.set(this, Script::m_data, block);
        // The allocator can change the header before the copy.
        let size = e.get(header, ScriptHeader::dataSize);
        let block = e.get(this, Script::m_data);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(
                e,
                crate::word_as(block),
                crate::word_as(data),
                crate::word_as(size)
            )
        );
    }
}

// Typed from 005aaee0
pub fn fn_005aaee0(e: &mut Engine, count: u32, size: u32) -> u32 {
    let total = size.wrapping_mul(count);
    let manager = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1020,
        crate::draw_f::memory::memory_manager(e)
    )
    .addr();
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![manager, total])
        .u32();
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(block),
            crate::word_as(0u32),
            crate::word_as(total)
        )
    );
    block
}

// Typed from 005aaf20
pub fn script_init(e: &mut Engine, this: Ptr<Script>, buffer: Ptr<ScriptCompileData>) {
    e.vcall(this.addr(), SLOT_INIT_ITEM, &args![]);
    let name = buffer.byte_add(ScriptCompileData::cScriptName.off);
    if typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, crate::word_as(name))
    ) == 0
    {
        e.vcall(this.addr(), SLOT_SET_DELETED, &args![1u32]);
        return;
    }
    if !typed_call!(FAMILY, 0x005a_b040, fn_005ab040(e, this, buffer)) {
        return;
    }
    let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, name));
    e.vcall(this.addr(), SLOT_SET_EDITOR_ID, &args![text]);
    let source_header = buffer
        .byte_add(ScriptCompileData::header.off)
        .cast::<ScriptHeader>();
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(header_of(this)),
            crate::word_as(source_header),
            0x14u32
        )
    );
    let size = e.get(header_of(this), ScriptHeader::dataSize);
    let output = e.get(buffer, ScriptCompileData::pOutput);
    typed_call!(
        FAMILY,
        0x005a_ae70,
        script_set_compile_data(e, this, size, output)
    );
    typed_call!(FAMILY, 0x005a_a350, fn_005aa350(e, this));
    typed_call!(FAMILY, 0x005a_a2e0, fn_005aa2e0(e, this));
    if e.get(header_of(this), ScriptHeader::dataSize) != 0 {
        let own_refs = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(this)
            )
        );
        let other_refs = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(buffer)
            )
        );
        typed_call!(
            FAMILY,
            0x005a_b7f0,
            fn_005ab7f0(e, other_refs, own_refs, this.addr())
        );
        let own_vars = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43e0,
            crate::scripts::commands::fn_005d43e0(e, crate::word_as(this))
        );
        let other_vars = typed_call!(
            crate::multibound::FAMILY,
            0x005a_8080,
            crate::multibound::getters::address_3c(e, crate::word_as(buffer))
        );
        typed_call!(
            FAMILY,
            0x005a_b930,
            fn_005ab930(e, other_vars, own_vars, this.addr())
        );
    }
    e.vcall(this.addr(), SLOT_SET_DELETED, &args![0u32]);
    e.vcall(this.addr(), SLOT_SET_ALTERED, &args![1u32]);
}

// Typed from 005ab040
/// Whether the compiler's output `buffer` differs from this script: true when the unnamed test
/// `00474cb0` passes and the name does not compare equal to the script's type name, when the
/// data size, the referenced-object count, or any compiled byte differs, when the variable lists
/// have different counts or a pair of variables differs (`005e29a0`), or when the
/// referenced-object lists have different counts or a pair differs in the form word at +8.
pub fn fn_005ab040(e: &mut Engine, this: Ptr<Script>, buffer: Ptr<ScriptCompileData>) -> bool {
    let name = buffer.byte_add(ScriptCompileData::cScriptName.off);
    if e.call(SCRIPT_IS_NAMED_CHECK, &args![this]).u32() != 0
        && typed_call!(
            crate::magic::FAMILY,
            0x0040_48e0,
            crate::magic::methods::effectitem_query_offset(e, crate::word_as(name))
        ) != 0
    {
        let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, name));
        let type_name = script_type_name(e, this);
        if e.call(STRING_COMPARE, &args![type_name, text]).u32() != 0 {
            return true;
        }
    }
    let source_header = buffer
        .byte_add(ScriptCompileData::header.off)
        .cast::<ScriptHeader>();
    let header = header_of(this);
    if e.get(header, ScriptHeader::dataSize) != e.get(source_header, ScriptHeader::dataSize) {
        return true;
    }
    if e.get(header, ScriptHeader::refObjectCount)
        != e.get(source_header, ScriptHeader::refObjectCount)
    {
        return true;
    }
    let output = e.get(buffer, ScriptCompileData::pOutput);
    let data = e.get(this, Script::m_data);
    for i in 0..e.get(header, ScriptHeader::dataSize) {
        if e.mem.i8(data.wrapping_add(i)) != e.mem.i8(output.wrapping_add(i)) {
            return true;
        }
    }
    let mut other = typed_call!(
        crate::multibound::FAMILY,
        0x005a_8080,
        crate::multibound::getters::address_3c(e, crate::word_as(buffer))
    );
    let mut own = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43e0,
        crate::scripts::commands::fn_005d43e0(e, crate::word_as(this))
    );
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(other))
    ))
    .u32()
        != engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(own))
        ))
        .u32()
    {
        return true;
    }
    while other != 0 && own != 0 {
        let own_item = list_item(e, own);
        let other_item = list_item(e, other);
        if other_item != 0
            && own_item != 0
            && typed_call!(
                crate::forms::FAMILY,
                0x005e_29a0,
                crate::forms::run_005e::script_variable_differs(
                    e,
                    crate::word_as(other_item),
                    crate::word_as(own_item)
                )
            )
        {
            return true;
        }
        other = list_next(e, other);
        own = list_next(e, own);
    }
    let mut other = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(buffer))
    );
    let mut own = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(other))
    ))
    .u32()
        != engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(own))
        ))
        .u32()
    {
        return true;
    }
    while other != 0 && own != 0 {
        let own_item = list_item(e, own);
        let other_item = list_item(e, other);
        if other_item != 0
            && own_item != 0
            && e.mem.u32(other_item.wrapping_add(8)) != e.mem.u32(own_item.wrapping_add(8))
        {
            return true;
        }
        other = list_next(e, other);
        own = list_next(e, own);
    }
    false
}

// Typed from 005ab240
pub fn script_compare_result_scripts(
    e: &mut Engine,
    this: Ptr<Script>,
    other: Ptr<Script>,
) -> bool {
    if other.is_null() {
        return true;
    }
    let other_header = typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(other))
    );
    let header = header_of(this);
    if e.get(header, ScriptHeader::dataSize) != e.mem.u32(other_header.wrapping_add(8)) {
        return true;
    }
    if e.get(header, ScriptHeader::refObjectCount) != e.mem.u32(other_header.wrapping_add(4)) {
        return true;
    }
    if e.mem
        .u8(header.addr().wrapping_add(ScriptHeader::bIsCompiled.off))
        != e.mem.u8(other_header.wrapping_add(0x12))
    {
        return true;
    }
    let other_data = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, other));
    let data = e.get(this, Script::m_data);
    for i in 0..e.get(header, ScriptHeader::dataSize) {
        if e.mem.i8(data.wrapping_add(i)) != e.mem.i8(other_data.wrapping_add(i)) {
            return true;
        }
    }
    let own_text = typed_call!(
        crate::ai_queries::FAMILY,
        0x0055_b980,
        crate::ai_queries::queries::word_at_2c(e, crate::word_as(this))
    );
    let other_text = if own_text != 0 {
        typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(other))
        )
    } else {
        0
    };
    if own_text != 0 && other_text != 0 {
        let own_text = typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(this))
        );
        let own_length = typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(own_text))
        );
        let other_text = typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(other))
        );
        let other_length = typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(other_text))
        );
        if own_length != other_length {
            return true;
        }
        let other_text = typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(other))
        );
        let own_text = typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(this))
        );
        if engine_core::abi::RetVal::into_ret(typed_call!(
            crate::dispatch::FAMILY,
            0x0046_9880,
            crate::dispatch::forward::tesdatahandler_forward_mbscmp(
                e,
                crate::word_as(own_text),
                crate::word_as(other_text)
            )
        ))
        .u32()
            != 0
        {
            return true;
        }
    } else {
        if typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(this))
        ) != 0
        {
            return true;
        }
        if typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(other))
        ) != 0
        {
            return true;
        }
    }
    let mut other_node = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(other))
    );
    let mut own_node = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    while other_node != 0 && own_node != 0 {
        let own_item = list_item(e, own_node);
        let other_item = list_item(e, other_node);
        if other_item != 0
            && own_item != 0
            && e.mem.u32(other_item.wrapping_add(8)) != e.mem.u32(own_item.wrapping_add(8))
        {
            return true;
        }
        other_node = list_next(e, other_node);
        own_node = list_next(e, own_node);
    }
    false
}

/// Formats of the messages of the second half.
const FORMAT_REFERENCED_OBJECT_INVALID: u32 = 0x0103_7238;
const FORMAT_REFERENCED_OBJECT_NOT_FOUND: u32 = 0x0103_72a0;
const FORMAT_REFERENCE_LIST_CORRUPT: u32 = 0x0103_71d0;
const FORMAT_NOT_COMPILED: u32 = 0x0103_730c;
const FORMAT_LOCAL_VARIABLE_NOT_FOUND: u32 = 0x0103_7350;

// Typed from 005ab400
pub fn script_init_item(e: &mut Engine, this: Ptr<Script>, source: Ptr) {
    if form_flag_bit_3(e, this.addr()) || source.is_null() {
        return;
    }
    with_scope_guard(e, INIT_ITEM_SCOPE_LINE, |e| {
        if source.addr() != this.addr()
            && typed_call!(
                crate::game_update::FAMILY,
                0x0040_77c0,
                crate::game_update::changes::form_temporary(e, crate::word_as(this))
            )
        {
            let file = typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(
                    e,
                    crate::word_as(source),
                    crate::word_as(0xffff_ffffu32)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0048_4f50,
                crate::forms::tesform::set_file(e, crate::word_as(this), crate::word_as(file))
            );
        }
        let mut index = 0u32;
        let mut node = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(this)
            )
        );
        let mut previous = 0u32;
        let file = typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(
                e,
                crate::word_as(source),
                crate::word_as(0xffff_ffffu32)
            )
        );
        while node != 0 && !list_is_empty(e, node) {
            let object = list_item(e, node);
            let mut id = e.mem.u32(object.wrapping_add(8));
            let variable_id = e.mem.u32(object.wrapping_add(0xc));
            let resolved = if id != 0 {
                id = e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), id);
                    typed_call!(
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
                let form = typed_call!(
                    crate::forms::FAMILY,
                    0x0048_39c0,
                    crate::forms::tesform::form_by_id(e, crate::word_as(id))
                );
                e.mem.set_u32(object.wrapping_add(8), form);
                form != 0
            } else {
                variable_id != 0
            };
            if resolved {
                previous = node;
                node = list_next(e, node);
            } else {
                if previous != 0 {
                    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5330,
                        crate::ai::combat_behavior::remove_list_item_by_pointer(
                            e,
                            crate::word_as(previous),
                            crate::word_as(slot)
                        )
                    );
                    node = list_next(e, previous);
                } else {
                    typed_call!(
                        crate::sky::FAMILY,
                        0x0063_f7b0,
                        crate::sky::runs::pop_first_node(e, crate::word_as(node))
                    );
                }
                let name = script_type_name(e, this);
                let script_id = form_id_of(e, this.addr());
                if id != 0 {
                    e.call(
                        SCRIPT_LOG,
                        &args![FORMAT_REFERENCED_OBJECT_NOT_FOUND, id, script_id, name],
                    );
                } else {
                    e.call(
                        SCRIPT_LOG,
                        &args![FORMAT_REFERENCED_OBJECT_INVALID, index, script_id, name],
                    );
                }
                e.set(header_of(this), ScriptHeader::dataSize, 0u32);
            }
            index += 1;
        }
        let expected = e.get(header_of(this), ScriptHeader::refObjectCount);
        if index != expected && e.get(header_of(this), ScriptHeader::dataSize) != 0 {
            let name = script_type_name(e, this);
            let script_id = form_id_of(e, this.addr());
            e.call(
                SCRIPT_LOG,
                &args![
                    FORMAT_REFERENCE_LIST_CORRUPT,
                    script_id,
                    name,
                    expected,
                    index
                ],
            );
            e.set(header_of(this), ScriptHeader::dataSize, 0u32);
        }
        if e.get(this, Script::m_data) != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(this))
            );
        }
        let header = typed_call!(
            crate::scripts::FAMILY,
            0x0050_0940,
            crate::scripts::run::plus_18(e, crate::word_as(this))
        );
        if e.mem.u8(header.wrapping_add(0x10)) != 0 {
            let setting = e
                .call(QUEST_DELAY_ACCESSOR, &args![QUEST_DELAY_SETTING])
                .u32();
            if e.mem.f32(setting) > 0.0 {
                let setting = e
                    .call(QUEST_DELAY_ACCESSOR, &args![QUEST_DELAY_SETTING])
                    .u32();
                let mut step = e.mem.f32(setting);
                if e.global::<u32>(QUEST_DELAY_COUNTER) == 0 {
                    let divisor = e.global::<f64>(QUEST_DELAY_DIVISOR);
                    for i in 0..8u32 {
                        step = (x87_step(f64::from(step)) / divisor).single();
                        e.mem.set_f32(QUEST_DELAY_TABLE + i * 4, step);
                    }
                }
                let mut bits = (e.global::<u32>(QUEST_DELAY_COUNTER) & 0xff) as i32;
                let mut table_index = 0u32;
                let owner = e.get(this, Script::pOwnerQuest);
                if owner != 0
                    && typed_call!(
                        crate::interface::FAMILY,
                        0x0079_2760,
                        crate::interface::control::lovetestermenu_run(e, crate::word_as(owner))
                    ) > 0.0
                {
                    e.set(this, Script::fQuestScriptDelay, 0.0);
                } else if bits == 0 {
                    let setting = e
                        .call(QUEST_DELAY_ACCESSOR, &args![QUEST_DELAY_SETTING])
                        .u32();
                    let value = e.mem.f32(setting);
                    e.set(
                        this,
                        Script::fQuestScriptDelay,
                        engine_core::x87::x87_quiet(value),
                    );
                } else {
                    while bits != 0 {
                        if bits & 1 != 0 {
                            let delay = f64::from(e.get(this, Script::fQuestScriptDelay));
                            let part = f64::from(e.mem.f32(QUEST_DELAY_TABLE + table_index * 4));
                            e.set(this, Script::fQuestScriptDelay, to_float(delay + part));
                        }
                        table_index += 1;
                        bits >>= 1;
                    }
                }
                let counter = e.global::<u32>(QUEST_DELAY_COUNTER);
                e.set_global::<u32>(QUEST_DELAY_COUNTER, counter.wrapping_add(1));
            }
        }
        if form_type(e, source.addr()) == 0x47 {
            e.set(this, Script::pOwnerQuest, source.addr());
        }
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4ab0,
            crate::forms::tesform::set_flag_8(e, crate::word_as(this), true)
        );
    });
}

// Typed from 005ab7d0
/// Runs `Script::InitItem` with this script as its own source.
pub fn fn_005ab7d0(e: &mut Engine, this: Ptr<Script>) {
    typed_call!(FAMILY, 0x005a_b400, script_init_item(e, this, this.cast()));
}

// Typed from 005ab7f0
pub fn fn_005ab7f0(e: &mut Engine, source: u32, destination: u32, _unused_0: u32) {
    if destination == 0 || source == 0 {
        return;
    }
    let mut node = source;
    while node != 0 && !list_is_empty(e, node) {
        let block = new_block(e, 0x10);
        let copy = if block != 0 {
            let item = list_item(e, node);
            typed_call!(
                FAMILY,
                0x005a_b8b0,
                fn_005ab8b0(e, Ptr::new(block), Ptr::new(item))
            )
            .addr()
        } else {
            0
        };
        list_add_tail(e, destination, copy);
        node = list_next(e, node);
    }
}

// Typed from 005ab8b0
pub fn fn_005ab8b0(
    e: &mut Engine,
    this: Ptr<ScriptReferencedObject>,
    source: Ptr<ScriptReferencedObject>,
) -> Ptr<ScriptReferencedObject> {
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(this))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0050_1c10,
        crate::forms::lifecycle::query(e, crate::word_as(this), crate::word_as(source))
    );
    let form = e.mem.u32(source.addr().wrapping_add(8));
    e.mem.set_u32(this.addr().wrapping_add(8), form);
    let variable_id = e.get(source, ScriptReferencedObject::uiVariableID);
    e.set(this, ScriptReferencedObject::uiVariableID, variable_id);
    this
}

// Typed from 005ab930
pub fn fn_005ab930(e: &mut Engine, source: u32, destination: u32, _unused_0: u32) {
    if destination == 0 || source == 0 {
        return;
    }
    let mut node = source;
    while node != 0 && !list_is_empty(e, node) {
        let block = new_block(e, 0x20);
        let copy = if block != 0 {
            let item = list_item(e, node);
            typed_call!(
                crate::forms::FAMILY,
                0x005e_2910,
                crate::forms::run_005e::copy_script_variable(
                    e,
                    crate::word_as(block),
                    crate::word_as(item)
                )
            )
            .addr()
        } else {
            0
        };
        list_add_tail(e, destination, copy);
        node = list_next(e, node);
    }
}

// ---- Loading and saving the script record ------------------------------------------------------

/// Chunk types of a script record, as little-endian words of their four letters.
const CHUNK_RNAM: u32 = 0x4d41_4e52;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_SCDA: u32 = 0x4144_4353;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_SLSD: u32 = 0x4453_4c53;
const CHUNK_SCVR: u32 = 0x5256_4353;
const CHUNK_SCRO: u32 = 0x4f52_4353;
const CHUNK_SCHR: u32 = 0x5248_4353;
const CHUNK_SCRV: u32 = 0x5652_4353;
/// The form type of a script record.
const FORM_TYPE_SCRIPT: u32 = 0x11;

// Typed from 005ab9f0
pub fn script_load(e: &mut Engine, this: Ptr<Script>, file: Ptr) -> bool {
    let mut current_variable = 0u32;
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    ) != FORM_TYPE_SCRIPT
    {
        return false;
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5110,
        crate::forms::tesform::load_form(e, crate::word_as(this), crate::word_as(file))
    );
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
                e.with_stack(size.max(4), |e, text| {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(text), crate::word_as(0x200u32)); registers file, text, 0x200u32);
                    e.vcall(this.addr(), SLOT_SET_EDITOR_ID, &args![text]);
                });
            }
            CHUNK_OBND => {
                e.vcall(this.addr(), SLOT_LOAD_BOUNDS, &args![file]);
            }
            CHUNK_SCHR => {
                let header = header_of(this);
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
                    typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_4220,
                        crate::extra_data::records::swap_four_words(e, crate::word_as(header))
                    );
                }
            }
            CHUNK_SLSD => {
                let block = new_block(e, 0x20);
                let variable = if block != 0 {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x005e_28b0,
                        crate::forms::run_005e::construct_script_variable(e, crate::word_as(block))
                    )
                    .addr()
                } else {
                    0
                };
                current_variable = variable;
                typed_call!(
                    crate::scripts::FAMILY,
                    0x005e_2a20,
                    crate::scripts::run_manager::script_variable_load(
                        e,
                        crate::word_as(variable),
                        crate::word_as(file)
                    )
                );
                let list = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43e0,
                    crate::scripts::commands::fn_005d43e0(e, crate::word_as(this))
                );
                list_add_tail(e, list, variable);
            }
            CHUNK_SCVR => {
                if current_variable != 0 {
                    let size = typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1660,
                        crate::forms::records::get_tes_file_m_actual_chunk_size(
                            e,
                            crate::word_as(file)
                        )
                    );
                    e.with_stack(size.max(4), |e, text| {
                        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(text), crate::word_as(0x200u32)); registers file, text, 0x200u32);
                        engine_core::typed_call!(
                            crate::magic::FAMILY,
                            0x0040_37f0,
                            crate::magic::effect_processing::bs_string_set(
                                e,
                                crate::word_as(current_variable + 0x18),
                                crate::word_as(text),
                                crate::word_as(0u32)
                            )
                        );
                    });
                }
            }
            CHUNK_SCDA => {
                let size = typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                );
                let data = new_zeroed(e, size);
                e.set(this, Script::m_data, data);
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_3d30,
                    crate::crt::mem::memset_wrapper(
                        e,
                        crate::word_as(data),
                        crate::word_as(0u32),
                        crate::word_as(size)
                    )
                );
                engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(data), crate::word_as(0u32)); registers file, data, 0u32);
            }
            CHUNK_SCRO | CHUNK_SCRV => {
                let block = new_block(e, 0x10);
                let object = if block != 0 {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0050_0910,
                        crate::forms::lifecycle::script_referenced_object_initialize(
                            e,
                            crate::word_as(block)
                        )
                    )
                    .addr()
                } else {
                    0
                };
                let value = e.with_stack(4, |e, slot| {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_27f0,
                        crate::forms::operations::tes_file_get_chunk_data(
                            e,
                            crate::word_as(file),
                            crate::word_as(slot)
                        )
                    );
                    e.mem.u32(slot.addr())
                });
                if chunk == CHUNK_SCRO {
                    e.mem.set_u32(object.wrapping_add(8), value);
                } else {
                    e.mem.set_u32(object.wrapping_add(0xc), value);
                }
                let list = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(this)
                    )
                );
                list_add_tail(e, list, object);
            }
            CHUNK_RNAM => {
                e.with_stack(4, |e, slot| {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_27f0,
                        crate::forms::operations::tes_file_get_chunk_data(
                            e,
                            crate::word_as(file),
                            crate::word_as(slot)
                        )
                    );
                });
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
    if e.get(this, Script::m_data) == 0 {
        let file_name = typed_call!(
            crate::scene::FAMILY,
            0x0089_1170,
            crate::scene::frame::member_at_20(e, crate::word_as(file))
        );
        let name = script_type_name(e, this);
        e.call(SCRIPT_LOG, &args![FORMAT_NOT_COMPILED, name, file_name]);
    }
    true
}

// Typed from 005abd70
pub fn fn_005abd70(e: &mut Engine, this: Ptr<Script>, buffer: u32) -> bool {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_3d20,
        crate::forms::tesform::save(e, crate::word_as(this), crate::word_as(buffer))
    )
}

/// Swaps the bytes of the script header when the save is big-endian (`00401500`, then
/// `00414220(header)`).
fn swap_header_if_needed(e: &mut Engine, this: Ptr<Script>) {
    if (typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4220,
            crate::extra_data::records::swap_four_words(e, crate::word_as(header_of(this)))
        );
    }
}

// Typed from 005abd90
pub fn fn_005abd90(e: &mut Engine, this: Ptr<Script>) {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    swap_header_if_needed(e, this);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5990,
        crate::forms::tesform::add_chunk_data(
            e,
            crate::word_as(CHUNK_SCHR),
            crate::word_as(header_of(this)),
            0x14u32
        )
    );
    swap_header_if_needed(e, this);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 005abe00
pub fn script_save_result_script(e: &mut Engine, this: Ptr<Script>) {
    swap_header_if_needed(e, this);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5990,
        crate::forms::tesform::add_chunk_data(
            e,
            crate::word_as(CHUNK_SCHR),
            crate::word_as(header_of(this)),
            0x14u32
        )
    );
    swap_header_if_needed(e, this);
}

// Typed from 005abe50
pub fn script_set_text(e: &mut Engine, this: Ptr<Script>, text: u32) {
    let old = e.get(this, Script::m_text);
    if old != 0 {
        delete_block(e, old);
    }
    if text == 0 {
        e.set(this, Script::m_text, 0u32);
    } else {
        let length = typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(text))
        );
        let block = new_zeroed(e, length + 1);
        e.set(this, Script::m_text, block);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(
                e,
                crate::word_as(block),
                crate::word_as(text),
                crate::word_as(length)
            )
        );
    }
}

// Typed from 005abed0
pub fn script_get_variable_name(e: &mut Engine, this: Ptr<Script>, id: u32) -> u32 {
    let mut node = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43e0,
        crate::scripts::commands::fn_005d43e0(e, crate::word_as(this))
    );
    while node != 0 && list_item(e, node) != 0 {
        let variable = list_item(e, node);
        node = list_next(e, node);
        if e.mem.u32(variable) == id {
            return typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, variable.wrapping_add(0x18))
            );
        }
    }
    let name = script_type_name(e, this);
    e.call(
        SCRIPT_LOG,
        &args![FORMAT_LOCAL_VARIABLE_NOT_FOUND, id, name],
    );
    0
}

// ---- The locals of a script instance -----------------------------------------------------------

// Typed from 005abf60
pub fn fn_005abf60(e: &mut Engine, this: Ptr<Script>) -> Ptr<ScriptLocals> {
    with_scope_guard(e, BUILD_LOCALS_SCOPE_LINE, |e| {
        let block = new_block(e, 0x14);
        let locals = if block != 0 {
            Ptr::<ScriptLocals>::new(
                typed_call!(
                    crate::scripts::FAMILY,
                    0x005a_8b80,
                    crate::scripts::tesscript::script_locals_construct(e, crate::word_as(block))
                )
                .addr(),
            )
        } else {
            Ptr::NULL
        };
        let variables = typed_call!(FAMILY, 0x005a_c020, fn_005ac020(e, this));
        e.set(locals, ScriptLocals::m_pLocalList, variables);
        e.set(locals, ScriptLocals::m_pMasterScript, this.addr());
        locals
    })
}

// Typed from 005ac020
pub fn fn_005ac020(e: &mut Engine, this: Ptr<Script>) -> u32 {
    with_scope_guard(e, COPY_VARIABLES_SCOPE_LINE, |e| {
        let list = new_list(e);
        let mut node = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43e0,
            crate::scripts::commands::fn_005d43e0(e, crate::word_as(this))
        );
        while node != 0 && list_item(e, node) != 0 {
            let variable = list_item(e, node);
            node = list_next(e, node);
            let block = new_block(e, 0x18);
            let copy = if block != 0 {
                typed_call!(
                    FAMILY,
                    0x005a_c150,
                    fn_005ac150(e, Ptr::new(block), Ptr::new(variable))
                )
                .addr()
            } else {
                0
            };
            list_add_tail(e, list, copy);
        }
        list
    })
}

// Typed from 005ac150
/// Copy constructor of `SCRIPT_LOCAL` (0x18 bytes): copies the integer flag, the id and the
/// value (an x87 store, which quiets a signalling NaN).
pub fn fn_005ac150(
    e: &mut Engine,
    this: Ptr<ScriptLocal>,
    source: Ptr<ScriptLocal>,
) -> Ptr<ScriptLocal> {
    let is_integer = e.mem.u8(source.addr().wrapping_add(0x10));
    e.mem.set_u8(this.addr().wrapping_add(0x10), is_integer);
    let id = e.get(source, ScriptLocal::uiID);
    e.set(this, ScriptLocal::uiID, id);
    let value = x87_local_value(e.get(source, ScriptLocal::fValue));
    e.set(this, ScriptLocal::fValue, value);
    this
}

// ---- Compiling, running and looking up -----------------------------------------------------------------

/// `ScriptCompiler::CompilePartialScript` (`005aedb0`, `this` the compiler: `(script, reference,
/// mode, 0)`) and `TESObjectREFR::GetScriptVariables` (`005673e0(reference)`).
const COMPILE_PARTIAL_SCRIPT: u32 = 0x005a_edb0;
/// Whether the scripts are processed (a byte).
const PROCESS_SCRIPTS_BYTE: u32 = 0x0118_c685;

// Typed from 005ac400
pub fn script_compile_and_run(
    e: &mut Engine,
    this: Ptr<Script>,
    compiler: u32,
    mode: u32,
    reference: u32,
) {
    with_scope_guard(e, COMPILE_AND_RUN_SCOPE_LINE, |e| {
        let compiled = e
            .call(
                COMPILE_PARTIAL_SCRIPT,
                &args![compiler, this, reference, mode, 0u32],
            )
            .bool();
        if compiled && e.get(header_of(this), ScriptHeader::dataSize) != 0 {
            let tls = e.tls();
            if mode == 1 {
                e.mem.set_u8(tls + TLS_SYSTEM_OUTPUT, 1);
            }
            let mut variables = 0u32;
            if reference != 0 {
                variables = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_73e0,
                    crate::cell_refs::refr_ownership::script_variables(
                        e,
                        crate::word_as(reference)
                    )
                );
            }
            e.call(0x005a_c1e0, &args![this, reference, variables, 0u32, 1u32]);
            e.mem.set_u8(tls + TLS_SYSTEM_OUTPUT, 0);
        }
    });
}

// Typed from 005ac6a0
pub fn script_find_variable(e: &mut Engine, this: Ptr<Script>, name: u32, out: Ptr) -> u8 {
    let mut node = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43e0,
        crate::scripts::commands::fn_005d43e0(e, crate::word_as(this))
    );
    while node != 0 && list_item(e, node) != 0 {
        let variable = list_item(e, node);
        node = list_next(e, node);
        let variable_name = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, variable.wrapping_add(0x18))
        );
        if e.call(STRING_COMPARE, &args![variable_name, name]).u32() == 0 {
            let id = e.mem.u32(variable);
            e.mem.set_u32(out.addr(), id);
            return if e.get(Ptr::<ScriptLocal>::new(variable), ScriptLocal::bIsInteger) {
                b's'
            } else {
                b'f'
            };
        }
    }
    e.mem.set_u32(out.addr(), 0);
    0
}

// Typed from 005ac730
pub fn script_set_process_scripts(e: &mut Engine, value: u8) {
    e.set_global::<u8>(PROCESS_SCRIPTS_BYTE, value);
}

// Typed from 005ac740
pub fn script_get_process_scripts(e: &mut Engine) -> u8 {
    e.global::<u8>(PROCESS_SCRIPTS_BYTE)
}

// Typed from 005acc70
pub fn script_put_numeric_id_in_double(e: &mut Engine, id: u32, value: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(e, crate::word_as(value), crate::word_as(id), 4u32)
    );
}

// Typed from 005acc90
pub fn fn_005acc90(e: &mut Engine, id: u32, value: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(e, crate::word_as(id), crate::word_as(value), 4u32)
    );
}
