use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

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
/// `00403570` (`ECX` = file): a 16-bit value (the result is in `AX`) that the
/// texture swap unpacking takes as its last argument.
const FILE_WORD: u32 = 0x0040_3570;
/// `TESModel::LoadModelChunk` (Xbox PDB name of `004892d0`; `cdecl`: model,
/// file).
const LOAD_MODEL_CHUNK: u32 = 0x0048_92d0;
/// `TESModelTextureSwap::UnpackTextureSwapChunkData` (Xbox PDB name of
/// `0048a7b0`; `ECX` = the model at `+0x30`, buffer, size, a 16-bit value).
const UNPACK_TEXTURE_SWAP: u32 = 0x0048_a7b0;

/// Chunk ids, as the little-endian words of their four letters.
const CHUNK_MODL: u32 = 0x4c44_4f4d;
const CHUNK_MODD: u32 = 0x4444_4f4d;
const CHUNK_MOSD: u32 = 0x4453_4f4d;
const CHUNK_MODT: u32 = 0x5444_4f4d;
const CHUNK_MODS: u32 = 0x5344_4f4d;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_EDID: u32 = 0x4449_4445;

/// The object's virtual slot called with the file for an `OBND` chunk.
const SLOT_LOAD_BOUNDS: u32 = 0xe0;
/// The object's virtual slot called with the text of an `EDID` chunk.
const SLOT_SET_EDITOR_ID: u32 = 0x134;

/// `this + 0x30`: the model component the model and texture swap chunks go to.
const MODEL_OFFSET: u32 = 0x30;
/// The most an `EDID` chunk is read with.
const EDITOR_ID_MAXIMUM: u32 = 0x200;

// Typed from 004fe390
/// `BGSStaticCollection::Load` (Xbox PDB; `thiscall`, `RET 4`, `file`), answers
/// true. It reads the form header (`TESForm::LoadForm`) and then every chunk of
/// the record:
/// - `MODL`, `MODD`, `MOSD`, `MODT`: `TESModel::LoadModelChunk` on `this + 0x30`
///   (null when `this` is null);
/// - `MODS`: the chunk is read into a stack buffer of its size and unpacked as a
///   texture swap on `this + 0x30`;
/// - `OBND`: virtual slot `0xe0` with the file;
/// - `EDID`: read into a stack buffer (at most 0x200 bytes) and passed to
///   virtual slot `0x134`.
///
/// Other chunks are skipped. The stack cookie check is not translated.
pub fn bgs_static_collection_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let object = this.addr();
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
            CHUNK_MODL | CHUNK_MODD | CHUNK_MOSD | CHUNK_MODT => {
                let model = if object == 0 {
                    0
                } else {
                    object + MODEL_OFFSET
                };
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

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x004f_e390, bgs_static_collection_load(Ptr, Ptr) -> bool)]
}
