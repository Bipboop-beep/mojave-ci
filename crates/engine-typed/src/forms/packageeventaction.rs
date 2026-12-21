use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `PackageEventAction` (Xbox PDB), 0x10 bytes.
    pub struct PackageEventAction: 0x10 {
        /// `pIdle` (Xbox PDB): `TESIdleForm*`; a form id until `InitItem`.
        0x00 pIdle: u32,
        /// `pResultScript` (Xbox PDB): `Script*`.
        0x04 pResultScript: u32,
        /// `pTopic` (Xbox PDB): `TESTopic*`; a form id until `InitItem`.
        0x08 pTopic: u32,
    }
}

/// `00401000` (cdecl: size): allocates.
const ALLOCATE: u32 = 0x0040_1000;
/// `Script::Script` (Xbox PDB name of `005aa0f0`; `ECX` = memory).
const SCRIPT_CONSTRUCT: u32 = 0x005a_a0f0;
/// The size of a `Script` (0x54).
const SCRIPT_SIZE: u32 = 0x54;
/// `TESFile::GetTESChunk` (Xbox PDB name of `004726b0`; `ECX` = file).
const GET_TES_CHUNK: u32 = 0x0047_26b0;
/// `004726f0` (`ECX` = file): moves to the next chunk.
const NEXT_CHUNK: u32 = 0x0047_26f0;
/// `TESFile::GetChunkData` (Xbox PDB name of `004727f0`; `ECX` = file, the
/// address of a word).
const GET_CHUNK_WORD: u32 = 0x0047_27f0;
/// `TESFile::GetChunkData` (Xbox PDB overload `_ov3`, `00472890`; `ECX` =
/// file; buffer, size).
const GET_CHUNK_DATA: u32 = 0x0047_2890;
/// `00401660` (`ECX` = file): the current chunk's size.
const CHUNK_SIZE: u32 = 0x0040_1660;
/// `00401680` (`ECX` = file): whether the data read needs its byte order
/// swapped.
const FILE_NEEDS_SWAP: u32 = 0x0040_1680;
/// `00403d30` (cdecl: destination, byte, count): fills memory.
const FILL_MEMORY: u32 = 0x0040_3d30;
/// `BSSimpleList<SCRIPT_REFERENCED_OBJECT_P>::AddTail` (Xbox PDB name of
/// `00500910`; `ECX` = memory): constructs a referenced-object entry there.
const REFERENCED_OBJECT_CONSTRUCT: u32 = 0x0050_0910;
/// `005d43c0` (`ECX` = script): its referenced-object list.
const SCRIPT_REFERENCED_OBJECTS: u32 = 0x005d_43c0;
/// `005d43e0` (`ECX` = script): its variable list.
const SCRIPT_VARIABLES: u32 = 0x005d_43e0;
/// `00905820` (`ECX` = list, the address of the entry; `RET 4`): appends.
const LIST_APPEND: u32 = 0x0090_5820;
/// `005e28b0` (`ECX` = memory): constructs a 0x20-byte script variable.
const VARIABLE_CONSTRUCT: u32 = 0x005e_28b0;
/// `ScriptVariable::Load` (Xbox PDB name of `005e2a20`; `ECX` = variable,
/// the file; `RET 4`).
const VARIABLE_LOAD: u32 = 0x005e_2a20;
/// The variable being loaded (`011d66ac`, a pointer global).
const CURRENT_VARIABLE: u32 = 0x011d_66ac;
/// `004037f0` (`ECX` = string; characters, a word; `RET 8`): sets the
/// string.
const STRING_SET: u32 = 0x0040_37f0;
/// `00500940` (`ECX` = script): its script data header.
const SCRIPT_HEADER: u32 = 0x0050_0940;
/// `00414220` (`ECX` = header): its byte swap.
const HEADER_SWAP: u32 = 0x0041_4220;
/// `Script::SetCompileData` (Xbox PDB name of `005aae70`; `ECX` = script;
/// size, data; `RET 8`).
const SET_COMPILE_DATA: u32 = 0x005a_ae70;
/// `00484ab0` (`ECX` = form, a word; `RET 4`).
const FORM_SET_484AB0: u32 = 0x0048_4ab0;
/// The chunk tags.
const CHUNK_SCRO: u32 = 0x4f52_4353;
const CHUNK_INAM: u32 = 0x4d41_4e49;
const CHUNK_SCDA: u32 = 0x4144_4353;
const CHUNK_SLSD: u32 = 0x4453_4c53;
const CHUNK_TNAM: u32 = 0x4d41_4e54;
const CHUNK_SCHR: u32 = 0x5248_4353;
const CHUNK_SCVR: u32 = 0x5256_4353;
const CHUNK_SCRV: u32 = 0x5652_4353;
/// The most a variable name (`SCVR` without `SLSD`) is read (0x200 bytes).
const NAME_MAXIMUM: u32 = 0x200;
/// `TESForm::GetFile` (Xbox PDB name of `00484e60`; `ECX` = form, an index).
const GET_FILE: u32 = 0x0048_4e60;
/// `TESForm::AddCompileIndex` (Xbox PDB name of `00485d50`; cdecl: address
/// of a form id, file).
const ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
/// `004839c0` (cdecl: form id): the form with that id.
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// `__RTDynamicCast` (`00ec43fb`, cdecl, five words).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The `TESForm` type descriptor (`01183028`).
const TYPE_TES_FORM: u32 = 0x0118_3028;
/// The `TESIdleForm` type descriptor (`01186a18`).
const TYPE_TES_IDLE_FORM: u32 = 0x0118_6a18;
/// The `TESTopic` type descriptor (`01184720`).
const TYPE_TES_TOPIC: u32 = 0x0118_4720;
/// `00474cb0` (`ECX` = owner): whether to name it by its slot `0x130`.
const OWNER_NAMED: u32 = 0x0047_4cb0;
/// `005b5e40` (cdecl: format, arguments...): writes a warning line.
const LOG_WARNING: u32 = 0x005b_5e40;
/// The warnings for an idle and a topic that are not found, with the owner
/// by name (`01068c18`, `01068b98`) or by id (`01068bd8`, `01068b58`).
const FORMAT_NO_IDLE_NAMED: u32 = 0x0106_8c18;
const FORMAT_NO_IDLE: u32 = 0x0106_8bd8;
const FORMAT_NO_TOPIC_NAMED: u32 = 0x0106_8b98;
const FORMAT_NO_TOPIC: u32 = 0x0106_8b58;
/// `"MASTERFILE: Errors were encountered during InitItem for result script
/// on eventaction for package '%s' (%08X)..."` (`01068ac0`).
const FORMAT_SCRIPT_ERRORS: u32 = 0x0106_8ac0;
/// `0046e8a0` (no arguments): the count of warnings so far.
const WARNING_COUNT: u32 = 0x0046_e8a0;
/// `MessageHandler::IncDisableWarningCount` (Xbox PDB name of `0043b2b0`;
/// cdecl, a word).
const DISABLE_WARNINGS: u32 = 0x0043_b2b0;
/// `004fffe0` (cdecl, a word): sets the count of warnings.
const SET_WARNING_COUNT: u32 = 0x004f_ffe0;
/// `TESForm::SetTemporary` (Xbox PDB name of `00484490`; `ECX` = form).
const SET_TEMPORARY: u32 = 0x0048_4490;
/// `Script::InitItem` (Xbox PDB name of `005ab400`; `ECX` = script, the
/// owner; `RET 4`).
const SCRIPT_INIT_ITEM: u32 = 0x005a_b400;

/// `_alloca_probe_16`: a stack buffer of `size` rounded up to 16 bytes.
fn alloca_size(size: u32) -> u32 {
    size.wrapping_add(15) & !15
}

/// A referenced-object entry (`SCRO` at +8, `SCRV` at +0xc of the 0x10-byte
/// entry): the chunk's word is stored at `offset` and the entry appended to
/// the script's referenced objects.
fn read_referenced_object(e: &mut Engine, this: Ptr<PackageEventAction>, file: Ptr, offset: u32) {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x10u32))
    )
    .into_ret()
    .u32();
    let entry = if block != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0050_0910,
            crate::forms::lifecycle::script_referenced_object_initialize(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    e.with_stack(8, |e, slots| {
        e.mem.set_u32(slots.addr(), entry);
        typed_call!(
            crate::forms::FAMILY,
            0x0047_27f0,
            crate::forms::operations::tes_file_get_chunk_data(
                e,
                crate::word_as(file),
                crate::word_as(slots.addr() + 4)
            )
        );
        let value = e.mem.u32(slots.addr() + 4);
        e.mem.set_u32(entry.wrapping_add(offset), value);
        let script = e.get(this, PackageEventAction::pResultScript);
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(script)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::ai::FAMILY,
            0x0090_5820,
            crate::ai::actor_state::highprocess_update_operator_new(
                e,
                crate::word_as(list),
                crate::word_as(slots)
            )
        );
    });
}

/// Deletes the result script (its virtual slot `0x10` with 1) when there is
/// one, and clears the field.
fn drop_script(e: &mut Engine, this: Ptr<PackageEventAction>) {
    let script = e.get(this, PackageEventAction::pResultScript);
    if script != 0 {
        e.vcall(script, 0x10, &args![1u32]);
    }
    e.set(this, PackageEventAction::pResultScript, 0);
}

// Typed from 0067dd20
/// `PackageEventAction::Load` (Xbox PDB; the file; `RET 4`): clears the idle
/// and the topic, deletes an old result script, and makes a new one (0x54
/// bytes, `Script::Script`; 0 when the allocation fails). Then chunk after
/// chunk (`004726f0` between them; the loop ends only at `TNAM`, not when
/// there is no next chunk):
/// - `INAM`: the idle's form id; `TNAM`: the topic's, and the end;
/// - `SCHR`: the script data header (`00500940`), byte-swapped (`00414220`)
///   when the file needs it;
/// - `SCDA`: the compiled data, read into a stack buffer of the chunk's
///   size (cleared first), handed to `Script::SetCompileData`;
/// - `SCRO` and `SCRV`: a referenced-object entry (`00500910` on 0x10
///   bytes) with the chunk's word at +8 or +0xc, appended to the script's
///   list (`005d43c0`, `00905820`);
/// - `SLSD` and `SCVR`: when the current chunk (read again) is `SLSD`, a
///   new 0x20-byte variable (`005e28b0`) becomes `011d66ac`, is loaded
///   (`ScriptVariable::Load`) and appended to the script's variables
///   (`005d43e0`, `00905820` with the global's address); otherwise, with a
///   variable, its name (+0x18) is set from the chunk (at most 0x200 bytes,
///   into a stack buffer of the chunk's size).
///
/// After `TNAM`, `00484ab0` with 0 on the script and, when `00671d10` says
/// it is not kept, the script is deleted.
pub fn package_event_action_load(e: &mut Engine, this: Ptr<PackageEventAction>, file: Ptr) {
    e.set(this, PackageEventAction::pIdle, 0);
    e.set(this, PackageEventAction::pTopic, 0);
    if e.get(this, PackageEventAction::pResultScript) != 0 {
        drop_script(e, this);
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(SCRIPT_SIZE))
    )
    .into_ret()
    .u32();
    let script = if block != 0 {
        typed_call!(
            crate::scripts::FAMILY,
            0x005a_a0f0,
            crate::scripts::tesscript::script_script(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    e.set(this, PackageEventAction::pResultScript, script);
    loop {
        let mut done = false;
        let chunk = typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        )
        .into_ret()
        .u32();
        match chunk {
            CHUNK_SCRO => read_referenced_object(e, this, file, 0x8),
            CHUNK_SCRV => read_referenced_object(e, this, file, 0xc),
            CHUNK_INAM => {
                let idle = e.with_stack(4, |e, word| {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_27f0,
                        crate::forms::operations::tes_file_get_chunk_data(
                            e,
                            crate::word_as(file),
                            crate::word_as(word)
                        )
                    );
                    e.mem.u32(word.addr())
                });
                e.set(this, PackageEventAction::pIdle, idle);
            }
            CHUNK_TNAM => {
                let topic = e.with_stack(4, |e, word| {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_27f0,
                        crate::forms::operations::tes_file_get_chunk_data(
                            e,
                            crate::word_as(file),
                            crate::word_as(word)
                        )
                    );
                    e.mem.u32(word.addr())
                });
                e.set(this, PackageEventAction::pTopic, topic);
                done = true;
            }
            CHUNK_SCDA => {
                let size = typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                )
                .into_ret()
                .u32();
                e.with_stack(alloca_size(size), |e, buffer| {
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
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(buffer),
                            crate::word_as(0u32)
                        )
                    );
                    let script = e.get(this, PackageEventAction::pResultScript);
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
            CHUNK_SCHR => {
                let script = e.get(this, PackageEventAction::pResultScript);
                let header = typed_call!(
                    crate::scripts::FAMILY,
                    0x0050_0940,
                    crate::scripts::run::plus_18(e, crate::word_as(script))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(header),
                        crate::word_as(0u32)
                    )
                );
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1680,
                    crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                        e,
                        crate::word_as(file)
                    )
                )
                .into_ret()
                .bool()
                {
                    let script = e.get(this, PackageEventAction::pResultScript);
                    let header = typed_call!(
                        crate::scripts::FAMILY,
                        0x0050_0940,
                        crate::scripts::run::plus_18(e, crate::word_as(script))
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_4220,
                        crate::extra_data::records::swap_four_words(e, crate::word_as(header))
                    );
                }
            }
            CHUNK_SLSD | CHUNK_SCVR => {
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0047_26b0,
                    crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
                )
                .into_ret()
                .u32()
                    == CHUNK_SLSD
                {
                    let block = typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1000,
                        crate::crt::crt_a::operator_new(e, crate::word_as(0x20u32))
                    )
                    .into_ret()
                    .u32();
                    let variable = if block != 0 {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x005e_28b0,
                            crate::forms::run_005e::construct_script_variable(
                                e,
                                crate::word_as(block)
                            )
                        )
                        .addr()
                    } else {
                        0
                    };
                    e.mem.set_u32(CURRENT_VARIABLE, variable);
                    let current = e.mem.u32(CURRENT_VARIABLE);
                    typed_call!(
                        crate::scripts::FAMILY,
                        0x005e_2a20,
                        crate::scripts::run_manager::script_variable_load(
                            e,
                            crate::word_as(current),
                            crate::word_as(file)
                        )
                    );
                    let script = e.get(this, PackageEventAction::pResultScript);
                    let list = typed_call!(
                        crate::scripts::FAMILY,
                        0x005d_43e0,
                        crate::scripts::commands::fn_005d43e0(e, crate::word_as(script))
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5820,
                        crate::ai::actor_state::highprocess_update_operator_new(
                            e,
                            crate::word_as(list),
                            crate::word_as(CURRENT_VARIABLE)
                        )
                    );
                } else if e.mem.u32(CURRENT_VARIABLE) != 0 {
                    let size = typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1660,
                        crate::forms::records::get_tes_file_m_actual_chunk_size(
                            e,
                            crate::word_as(file)
                        )
                    )
                    .into_ret()
                    .u32();
                    e.with_stack(alloca_size(size), |e, buffer| {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0047_2890,
                            crate::forms::plugin_loading::read_sized_chunk(
                                e,
                                crate::word_as(file),
                                crate::word_as(buffer),
                                crate::word_as(NAME_MAXIMUM)
                            )
                        );
                        let current = e.mem.u32(CURRENT_VARIABLE);
                        typed_call!(
                            crate::magic::FAMILY,
                            0x0040_37f0,
                            crate::magic::effect_processing::bs_string_set(
                                e,
                                crate::word_as(current + 0x18),
                                crate::word_as(buffer),
                                crate::word_as(0u32)
                            )
                        );
                    });
                }
            }
            _ => {}
        }
        if done {
            break;
        }
        typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        );
    }
    let script = e.get(this, PackageEventAction::pResultScript);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(script), crate::word_as(0u32))
    );
    let script = e.get(this, PackageEventAction::pResultScript);
    if typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, script)) == 0 {
        drop_script(e, this);
    }
}

/// `InitItem`'s lookup of one form id (the idle or the topic): the id gets
/// the owner's file's compile index and is looked up and cast to
/// `target`. Found, it replaces the id. Not found, a nonzero id warns
/// (with the owner by its slot `0x130` when `00474cb0` says so, else by its
/// form id) and the field is cleared.
fn resolve(e: &mut Engine, field: u32, owner: Ptr, target: u32, named: u32, by_id: u32) {
    let id = e.mem.u32(field);
    let (found, id) = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), id);
        let file = typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(
                e,
                crate::word_as(owner),
                crate::word_as(0xffff_ffffu32)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(e, crate::word_as(slot), crate::word_as(file))
        );
        let id = e.mem.u32(slot.addr());
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        )
        .into_ret()
        .u32();
        let found = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                crate::word_as(0u32),
                crate::word_as(TYPE_TES_FORM),
                crate::word_as(target),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        (found, id)
    });
    if found != 0 {
        e.mem.set_u32(field, found);
    } else if id != 0 {
        if e.call(OWNER_NAMED, &args![owner]).u32() != 0 {
            let name = e.vcall(owner.addr(), 0x130, &[]).u32();
            e.call(LOG_WARNING, &args![named, id, name]);
        } else {
            let owner_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
            e.call(LOG_WARNING, &args![by_id, id, owner_id]);
        }
        e.mem.set_u32(field, 0);
    }
}

// Typed from 0067e190
/// `PackageEventAction::InitItem` (Xbox PDB; the owning package; `RET 4`):
/// resolves the idle (`TESIdleForm`) and the topic (`TESTopic`) form ids.
/// With a result script: the warning count (`0046e8a0`) is kept, warnings
/// are disabled (`0043b2b0` with 1), the count set to 0 (`004fffe0`), the
/// script made temporary and initialised (`Script::InitItem` with the
/// owner), the byte at +0x10 of its header (`00500940`) cleared, warnings
/// enabled again, and the count restored; when the script's initialisation
/// left warnings, one more names the package (its slot `0x130`) and its
/// form id.
pub fn package_event_action_init_item(e: &mut Engine, this: Ptr<PackageEventAction>, owner: Ptr) {
    let base = this.addr();
    resolve(
        e,
        base,
        owner,
        TYPE_TES_IDLE_FORM,
        FORMAT_NO_IDLE_NAMED,
        FORMAT_NO_IDLE,
    );
    resolve(
        e,
        base + 0x8,
        owner,
        TYPE_TES_TOPIC,
        FORMAT_NO_TOPIC_NAMED,
        FORMAT_NO_TOPIC,
    );
    if e.get(this, PackageEventAction::pResultScript) == 0 {
        return;
    }
    let kept = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_e8a0,
        crate::forms::inventory_updates::tesdatahandler_get_offset(e)
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_b2b0,
        crate::cell_refs::methods::message_handler_inc_disable_warning_count(
            e,
            crate::word_as(1u32)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_ffe0,
        crate::forms::terminal::set_thread_word(e, crate::word_as(0u32))
    );
    let script = e.get(this, PackageEventAction::pResultScript);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4490,
        crate::forms::tesform::set_temporary(e, crate::word_as(script))
    );
    let script = e.get(this, PackageEventAction::pResultScript);
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_b400,
        crate::scripts::tesscript::script_init_item(
            e,
            crate::word_as(script),
            crate::word_as(owner)
        )
    );
    let script = e.get(this, PackageEventAction::pResultScript);
    let header = typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(script))
    )
    .into_ret()
    .u32();
    e.mem.set_u8(header + 0x10, 0);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_b2b0,
        crate::cell_refs::methods::message_handler_inc_disable_warning_count(
            e,
            crate::word_as(0u32)
        )
    );
    let errors = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_e8a0,
        crate::forms::inventory_updates::tesdatahandler_get_offset(e)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_ffe0,
        crate::forms::terminal::set_thread_word(e, crate::word_as(kept))
    );
    if errors != 0 {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
        let name = e.vcall(owner.addr(), 0x130, &[]).u32();
        e.call(LOG_WARNING, &args![FORMAT_SCRIPT_ERRORS, name, id]);
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0067_dd20,
            package_event_action_load(Ptr<PackageEventAction>, Ptr)
        ),
        entry!(
            0x0067_e190,
            package_event_action_init_item(Ptr<PackageEventAction>, Ptr)
        ),
    ]
}
