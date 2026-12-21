use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `TESFile::GetTESForm` (Xbox PDB name of `00472660`; `ECX` = file): the
/// form type of the record (the result is not used here).
const GET_TES_FORM: u32 = 0x0047_2660;
/// `TESForm::LoadForm` (Xbox PDB name of `00485110`; `ECX` = form, the file).
const TES_FORM_LOAD_FORM: u32 = 0x0048_5110;
/// `TESFile::GetTESChunk` (Xbox PDB name of `004726b0`; `ECX` = file): the id
/// of the current chunk, 0 at the end.
const GET_TES_CHUNK: u32 = 0x0047_26b0;
/// `004726f0` (`ECX` = file): moves to the next chunk; true when there is one.
const NEXT_CHUNK: u32 = 0x0047_26f0;
/// The current chunk size (`00401660`, `TESFile` `+0x25C`).
const CHUNK_SIZE: u32 = 0x0040_1660;
/// `TESFile::GetChunkData` (Xbox PDB overload `_ov3`, `00472890`): `thiscall`
/// (file; buffer, size).
const GET_CHUNK_DATA: u32 = 0x0047_2890;
/// `TESFile::GetChunkData` (Xbox PDB name of `004727f0`; `ECX` = file, the
/// address of a word): reads the chunk into the word.
const GET_CHUNK_WORD: u32 = 0x0047_27f0;
/// `00403570` (`ECX` = file): a 16-bit value (the result is in `AX`) that the
/// texture swap unpacking takes as its last argument.
const FILE_WORD: u32 = 0x0040_3570;
/// The component loader `00487050` (`cdecl`: component, file).
const LOAD_FULL_NAME: u32 = 0x0048_7050;
/// `TESModel::LoadModelChunk` (Xbox PDB name of `004892d0`; `cdecl`: model,
/// file).
const LOAD_MODEL_CHUNK: u32 = 0x0048_92d0;
/// `TESModelTextureSwap::UnpackTextureSwapChunkData` (Xbox PDB name of
/// `0048a7b0`; `ECX` = the model at `+0x30`, buffer, size, a 16-bit value).
const UNPACK_TEXTURE_SWAP: u32 = 0x0048_a7b0;
/// `BGSDestructibleObjectForm::LoadChunk` (Xbox PDB name of `004781e0`;
/// `cdecl`: destructible component, file).
const LOAD_DESTRUCTIBLE_CHUNK: u32 = 0x0047_81e0;
/// `TESForm::LoadData` (Xbox PDB name of `004861f0`; `ECX` = form, file,
/// destination, a flag).
const TES_FORM_LOAD_DATA: u32 = 0x0048_61f0;
/// `004fbf00` (`ECX` = the object at `this - 0x14`, one word): takes the
/// `SNAM` value.
const SET_SOUND: u32 = 0x004f_bf00;

/// Chunk ids, as the little-endian words of their four letters.
const CHUNK_MODL: u32 = 0x4c44_4f4d;
const CHUNK_MODD: u32 = 0x4444_4f4d;
const CHUNK_MOSD: u32 = 0x4453_4f4d;
const CHUNK_MODT: u32 = 0x5444_4f4d;
const CHUNK_MODS: u32 = 0x5344_4f4d;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_DSTD: u32 = 0x4454_5344;
const CHUNK_DEST: u32 = 0x5453_4544;
const CHUNK_FULL: u32 = 0x4c4c_5546;
const CHUNK_SNAM: u32 = 0x4d41_4e53;

/// The object's virtual slot called with the file for an `OBND` chunk.
const SLOT_LOAD_BOUNDS: u32 = 0xe0;
/// The object's virtual slot called with the text of an `EDID` chunk.
const SLOT_SET_EDITOR_ID: u32 = 0x134;

/// How far below `this` the object the chunk readers work on starts.
const OBJECT_OFFSET: u32 = 0x14;
/// `this + 0x30`: the model component the model and texture swap chunks go to.
const MODEL_OFFSET: u32 = 0x30;
/// `this - 8`: the destructible component the destruction chunks go to.
const DESTRUCTIBLE_BACKWARD: u32 = 8;
/// `this + 0x5c`: where the `DATA` chunk is read to.
const DATA_OFFSET: u32 = 0x5c;
/// The most an `EDID` chunk is read with.
const EDITOR_ID_MAXIMUM: u32 = 0x200;

// Typed from 004fbc70
/// `BGSMovableStatic::Load` (Xbox PDB; `thiscall`, `RET 4`, `file`), answers
/// true. The code addresses the object relative to `this`: the object the
/// readers are given starts at `this - 0x14`, and a `this` of exactly `0x14`
/// counts as a null object for the model and destruction components. It reads
/// the form header (`TESFile::GetTESForm` is called and its result dropped,
/// `TESForm::LoadForm`), then every chunk of the record:
/// - `MODL`, `MODD`, `MOSD`, `MODT`: `TESModel::LoadModelChunk` on `this + 0x30`;
/// - `MODS`: the chunk is read into a stack buffer of its size and unpacked as
///   a texture swap on `this + 0x30`;
/// - `OBND`: virtual slot `0xe0` with the file;
/// - `EDID`: read into a stack buffer (at most 0x200 bytes) and passed to
///   virtual slot `0x134`;
/// - `FULL`: `00487050` on `this - 0x14`;
/// - `DEST`, `DSTD`: `BGSDestructibleObjectForm::LoadChunk` on `this - 8`;
/// - `DATA`: `TESForm::LoadData` with the destination `this + 0x5c`;
/// - `SNAM`: the chunk word handed to `004fbf00` on `this - 0x14`.
///
/// The stack cookie check is not translated.
pub fn bgs_movable_static_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let object = this.addr();
    let base = object.wrapping_sub(OBJECT_OFFSET);
    // `this - 0x14` null: the model and destruction components are null.
    let model = if base == 0 { 0 } else { object + MODEL_OFFSET };
    let destructible = if base == 0 {
        0
    } else {
        object.wrapping_sub(DESTRUCTIBLE_BACKWARD)
    };
    typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    );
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
        )
        .into_ret()
        .u32();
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
                )
                .into_ret()
                .u32();
                // `_alloca_probe_16`: the buffer is the size rounded up to 16 bytes.
                let reserved = size.wrapping_add(15) & !15;
                e.with_stack(reserved, |e, buffer| {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(buffer),
                            crate::word_as(EDITOR_ID_MAXIMUM)
                        )
                    );
                    e.vcall(object, SLOT_SET_EDITOR_ID, &args![buffer]);
                });
            }
            CHUNK_OBND => {
                e.vcall(object, SLOT_LOAD_BOUNDS, &args![file]);
            }
            CHUNK_FULL => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_7050,
                    crate::forms::form_components::load_full_name(
                        e,
                        crate::word_as(base),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_MODL | CHUNK_MODD | CHUNK_MOSD | CHUNK_MODT => {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_92d0,
                    crate::forms::models::load_model(
                        e,
                        crate::word_as(model),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_MODS => {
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
                let reserved = size.wrapping_add(15) & !15;
                e.with_stack(reserved, |e, buffer| {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(buffer),
                            crate::word_as(size)
                        )
                    );
                    let word = typed_call!(
                        crate::magic::FAMILY,
                        0x0040_3570,
                        crate::magic::alchemy_item::form_version(e, crate::word_as(file))
                    )
                    .into_ret()
                    .u16();
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_a7b0,
                        crate::forms::texture_swaps::unpack(
                            e,
                            crate::word_as(object + MODEL_OFFSET),
                            crate::word_as(buffer),
                            crate::word_as(size),
                            crate::word_as(u32::from(word))
                        )
                    );
                });
            }
            CHUNK_DEST | CHUNK_DSTD => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_81e0,
                    crate::forms::impact_records::bgs_destructible_object_form_load_chunk(
                        e,
                        crate::word_as(destructible),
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
                        crate::word_as(object + DATA_OFFSET),
                        crate::word_as(1u32)
                    )
                );
            }
            CHUNK_SNAM => {
                let value = e.with_stack(4, |e, word| {
                    e.mem.set_u32(word.addr(), 0);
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
                typed_call!(
                    crate::forms::FAMILY,
                    0x004f_bf00,
                    crate::forms::fields::bgsmovablestatic_write_u32_at_6c(
                        e,
                        crate::word_as(base),
                        crate::word_as(value)
                    )
                );
            }
            _ => {}
        }
        if !typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        )
        .into_ret()
        .bool()
        {
            break;
        }
    }
    true
}

/// `004013e0` (thiscall, bool): when true, `InitItem` does nothing.
const FORM_TEST_4013E0: u32 = 0x0040_13e0;
/// `BGSDestructibleObjectForm::InitItem` (Xbox PDB; thiscall(form)).
const DESTRUCTIBLE_INIT_ITEM: u32 = 0x0047_8be0;
/// `TESModelTextureSwap::InitItem` (Xbox PDB; thiscall(form)).
const TEXTURE_SWAP_INIT_ITEM: u32 = 0x0048_aa80;
/// `TESForm::GetFile` (Xbox PDB; thiscall(index)).
const TES_FORM_GET_FILE: u32 = 0x0048_4e60;
/// `TESForm::AddCompileIndex` (Xbox PDB; cdecl(form id address, file)).
const TES_FORM_ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
/// The form lookup by id (`004839c0`, cdecl(id)).
const LOOKUP_FORM_BY_ID: u32 = 0x0048_39c0;
/// `__RTDynamicCast` (cdecl(object, offset, source type, target type, is
/// reference)) and its two type descriptors here (not read here).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const CAST_SOURCE_TYPE: u32 = 0x0118_3028;
const CAST_TARGET_TYPE: u32 = 0x0118_32fc;
/// The form's virtual slot giving its editor id (no words).
const SLOT_GET_EDITOR_ID: u32 = 0x130;
/// The warning printer (`005b5e40`, cdecl(format, ...)).
const WARNING: u32 = 0x005b_5e40;
/// `"MASTERFILE: Could not find looping sound (%08X) for movable static
/// '%s' (%08X)."`.
const LOOPING_SOUND_WARNING: u32 = 0x0102_4e98;
/// `00484ab0` (`tesform.cpp`, thiscall(flag)).
const TES_FORM_SET_FLAG_484AB0: u32 = 0x0048_4ab0;
/// The looping sound's form id, then the sound, at `this + 0x58`.
const LOOPING_SOUND: u32 = 0x58;

// Typed from 004fbb70
/// `BGSMovableStatic::InitItem` (Xbox PDB): nothing when `004013e0` says
/// so; else the destructible form (`this - 8`) and the texture swap
/// (`this + 0x30`) are initialised with the form (`this`, null when `this`
/// is exactly 0x14, the code's base adjustment), the looping-sound form id
/// at `+0x58` (when not 0) is resolved like `BGSTalkingActivator`'s voice
/// type (compile index, lookup, `__RTDynamicCast`) with a `MASTERFILE`
/// warning when that gives null, and `00484ab0(1)` ends it.
pub fn bgs_movable_static_init_item(e: &mut Engine, this: Ptr) {
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let base = this.addr();
    let form = if base == OBJECT_OFFSET { 0 } else { base };
    typed_call!(
        crate::forms::FAMILY,
        0x0047_8be0,
        crate::forms::impact_records::bgs_destructible_object_form_init_item(
            e,
            crate::word_as(base.wrapping_sub(DESTRUCTIBLE_BACKWARD)),
            crate::word_as(form)
        )
    );
    let form = if base == OBJECT_OFFSET { 0 } else { base };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_aa80,
        crate::forms::texture_swaps::resolve(
            e,
            crate::word_as(base.wrapping_add(MODEL_OFFSET)),
            crate::word_as(form)
        )
    );
    let sound_id = e.mem.u32(base.wrapping_add(LOOPING_SOUND));
    if sound_id != 0 {
        e.with_stack(4, |e, id| {
            e.mem.set_u32(id.addr(), sound_id);
            let file = typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(u32::MAX))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(
                    e,
                    crate::word_as(id),
                    crate::word_as(file)
                )
            );
            let id_value = e.mem.u32(id.addr());
            let found = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id_value))
            )
            .into_ret()
            .u32();
            let sound = typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(found),
                    crate::word_as(0u32),
                    crate::word_as(CAST_SOURCE_TYPE),
                    crate::word_as(CAST_TARGET_TYPE),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            e.mem.set_u32(base.wrapping_add(LOOPING_SOUND), sound);
            if e.mem.u32(base.wrapping_add(LOOPING_SOUND)) == 0 {
                let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
                let name = e.vcall(base, SLOT_GET_EDITOR_ID, &args![]).u32();
                let id_value = e.mem.u32(id.addr());
                e.call(
                    WARNING,
                    &args![LOOPING_SOUND_WARNING, id_value, name, form_id],
                );
            }
        });
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), crate::word_as(1u32))
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004f_bb70, bgs_movable_static_init_item(Ptr)),
        entry!(0x004f_bc70, bgs_movable_static_load(Ptr, Ptr) -> bool),
    ]
}
