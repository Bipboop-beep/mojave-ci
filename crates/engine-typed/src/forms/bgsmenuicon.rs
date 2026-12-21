use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `TESFile::GetTESForm` (engine map): the current record's form type.
const GET_TES_FORM: u32 = 0x0047_2660;
/// `TESForm::LoadForm` (engine map): `__thiscall` on the form, the file.
const TES_FORM_LOAD_FORM: u32 = 0x0048_5110;
/// `TESFile::GetTESChunk` (engine map): the current chunk's signature.
const GET_TES_CHUNK: u32 = 0x0047_26b0;
/// The current chunk's size (the word at `file + 0x25c`).
const CHUNK_SIZE: u32 = 0x0040_1660;
/// `TESFile::GetChunkData_ov3` (engine map): destination, byte count.
const GET_CHUNK_DATA: u32 = 0x0047_2890;
/// Moves to the next chunk; false at the end of the record.
const NEXT_CHUNK: u32 = 0x0047_26f0;
/// `TESTexture::LoadTextureChunk` (engine map), cdecl: texture, file.
const LOAD_TEXTURE_CHUNK: u32 = 0x0048_e3d0;
/// The form type `GetTESForm` must answer for this record.
const FORM_TYPE_MENU_ICON: u8 = 5;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_ICON: u32 = 0x4e4f_4349;
/// The form's virtual slot called with the text of an `EDID` chunk.
const SLOT_SET_EDITOR_ID: u32 = 0x134;
/// The form's virtual slot called with the file for an `OBND` chunk.
const SLOT_LOAD_BOUNDS: u32 = 0xe0;
/// The most an `EDID` chunk is read with.
const EDITOR_ID_MAXIMUM: u32 = 0x200;
/// `this + 0x18`: the texture component (its vtable is stored there by the
/// constructor).
const TEXTURE_OFFSET: u32 = 0x18;

// Typed from 00590350
/// The `Load` slot (+0x20) of the vtable at `01033654` that
/// `BGSMenuIcon::BGSMenuIcon` stores: `__thiscall`, `RET 4`, `file`. When
/// the record's form type (`TESFile::GetTESForm`) is not 5 it answers false.
/// Otherwise it reads the form header (`TESForm::LoadForm`) and then every
/// chunk of the record, and answers true:
/// - `EDID`: read into a stack buffer of the chunk's size (`_alloca_probe_16`,
///   at most 0x200 bytes read) and passed to virtual slot 0x134;
/// - `OBND`: virtual slot 0xe0 with the file;
/// - `ICON`: `TESTexture::LoadTextureChunk` on the texture at `this + 0x18`
///   (null when `this` is null).
///
/// Other chunks are skipped. The stack cookie check is not translated.
pub fn fn_00590350(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let object = this.addr();
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    )
    .into_ret()
    .u8()
        != FORM_TYPE_MENU_ICON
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
            CHUNK_ICON => {
                let texture = if object == 0 {
                    0
                } else {
                    object + TEXTURE_OFFSET
                };
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_e3d0,
                    crate::forms::record_loaders::load_texture(
                        e,
                        crate::word_as(texture),
                        crate::word_as(file)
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

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0059_0350, fn_00590350(Ptr, Ptr) -> bool)]
}
