use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `TESFile::GetTESForm` (`00472660`, engine map): the current record's
/// form type byte.
const GET_TES_FORM: u32 = 0x0047_2660;
/// `TESForm::LoadForm` (`00485110`, engine map).
const TES_FORM_LOAD_FORM: u32 = 0x0048_5110;
/// `TESFile::GetTESChunk` (`004726b0`, engine map): 0 at the end.
const GET_TES_CHUNK: u32 = 0x0047_26b0;
/// `004726f0`: moves to the next chunk; false when there is none.
const NEXT_CHUNK: u32 = 0x0047_26f0;
/// `TESFile::GetChunkData` (`004727f0`, engine map): one word.
const GET_CHUNK_WORD: u32 = 0x0047_27f0;
/// `TESFile::GetChunkData_ov3` (`00472890`, engine map): buffer and size.
const GET_CHUNK_DATA: u32 = 0x0047_2890;
/// `00401660`: the current chunk's size.
const CHUNK_SIZE: u32 = 0x0040_1660;
/// `00403570`: the word `UnpackTextureSwapChunkData` takes (`ECX` = the
/// file, `AX`).
const FILE_WORD: u32 = 0x0040_3570;
/// `TESModel::LoadModelChunk` (`004892d0`, engine map): cdecl, model and
/// file.
const LOAD_MODEL_CHUNK: u32 = 0x0048_92d0;
/// `TESModelTextureSwap::UnpackTextureSwapChunkData` (`0048a7b0`, engine
/// map).
const UNPACK_TEXTURE_SWAP: u32 = 0x0048_a7b0;
/// The record type `fn_00511b20` accepts.
const FORM_TYPE_ARMA_RECORD: u32 = 0x4d;

const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_MODL: u32 = 0x4c44_4f4d;
const CHUNK_MODD: u32 = 0x4444_4f4d;
const CHUNK_MOSD: u32 = 0x4453_4f4d;
const CHUNK_MODT: u32 = 0x5444_4f4d;
const CHUNK_MODS: u32 = 0x5344_4f4d;

// Typed from 00511b20
/// The `TESObjectARMA` record reader (`file`, one stack word): false unless
/// the record's type (`TESFile::GetTESForm`) is 0x4D; then
/// `TESForm::LoadForm` and each chunk until none is left: `EDID` (at most
/// 0x200 bytes) to vtable slot 0x134; `OBND` to slot 0xE0 with the file;
/// `MODL`, `MODD`, `MOSD`, `MODT` to `TESModel::LoadModelChunk` on +0x18
/// (null when `this` is); `MODS` read whole into a stack buffer and
/// unpacked as a texture swap on +0x18 with `00403570`'s word; `DATA`, one
/// word, into +0x38. Returns true.
pub fn fn_00511b20(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let base = this.addr();
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    )
    .into_ret()
    .u8() as u32
        != FORM_TYPE_ARMA_RECORD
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
                let reserved = size.wrapping_add(15) & !15;
                e.with_stack(reserved, |e, buffer| {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(buffer),
                            crate::word_as(0x200u32)
                        )
                    );
                    e.vcall(base, 0x134, &args![buffer]);
                });
            }
            CHUNK_OBND => {
                e.vcall(base, 0xe0, &args![file]);
            }
            CHUNK_MODL | CHUNK_MODD | CHUNK_MOSD | CHUNK_MODT => {
                let model = if base == 0 { 0 } else { base + 0x18 };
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
                            crate::word_as(base + 0x18),
                            crate::word_as(buffer),
                            crate::word_as(size),
                            crate::word_as(u32::from(word))
                        )
                    );
                });
            }
            CHUNK_DATA => {
                let value = e.with_stack(4, |e, local| {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_27f0,
                        crate::forms::operations::tes_file_get_chunk_data(
                            e,
                            crate::word_as(file),
                            crate::word_as(local)
                        )
                    );
                    e.mem.u32(local.addr())
                });
                e.mem.set_u32(base + 0x38, value);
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
    vec![entry!(0x0051_1b20, fn_00511b20(Ptr, Ptr) -> bool)]
}
