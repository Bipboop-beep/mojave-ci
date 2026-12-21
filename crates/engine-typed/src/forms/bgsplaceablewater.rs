use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `00484ab0` (`TESForm`, thiscall, `RET 4`): sets or clears a form flag bit.
const FORM_SET_FLAG: u32 = 0x0048_4ab0;
/// `TESFile::GetTESForm` (Xbox PDB, `00472660`): the current record's form type.
const FILE_GET_FORM_TYPE: u32 = 0x0047_2660;
/// `TESForm::LoadForm` (Xbox PDB, `00485110`, thiscall, `RET 4`).
const FORM_LOAD_FORM: u32 = 0x0048_5110;
/// `TESFile::GetTESChunk` (Xbox PDB, `004726b0`): the current chunk's tag, 0 at the end.
const FILE_GET_CHUNK: u32 = 0x0047_26b0;
/// `004726f0` (thiscall): steps to the next chunk; false at the end.
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
/// `00401660` (thiscall): the file's word at +0x25C, the current chunk's size.
const FILE_CHUNK_SIZE: u32 = 0x0040_1660;
/// `TESFile::GetChunkData_ov3` (Xbox PDB, `00472890`, thiscall, `RET 8`).
const FILE_GET_CHUNK_DATA: u32 = 0x0047_2890;
/// `00401680` (thiscall): the file's byte at +0x299 (the data is byte-swapped).
const FILE_SWAPS: u32 = 0x0040_1680;
/// `00403570` (thiscall): the file's 16-bit word at +0x254 (the record's version).
const FILE_VERSION: u32 = 0x0040_3570;
/// `TESModel::LoadModelChunk` (Xbox PDB, `004892d0`, cdecl: model, file).
const MODEL_LOAD_MODEL_CHUNK: u32 = 0x0048_92d0;
/// `004fc790` (thiscall): clears the 8-byte `DATA` block (a 16-bit word at +0,
/// a word at +4).
const DATA_BLOCK_INIT: u32 = 0x004f_c790;
/// `TESForm::LoadData` (Xbox PDB, `004861f0`, thiscall, `RET 0xC`: file, buffer, size).
const FORM_LOAD_DATA: u32 = 0x0048_61f0;
/// `00535aa0` (thiscall): byte-swaps the 8-byte `DATA` block.
const DATA_BLOCK_SWAP: u32 = 0x0053_5aa0;
/// `00462230` (thiscall): byte-swaps the two words of the `DNAM` block.
const DNAM_SWAP: u32 = 0x0046_2230;

/// The vtable slot the load calls first (byte offset 0x18, no arguments).
const SLOT_CLEAR: u32 = 0x18;
/// The vtable slot `EDID` passes the editor id to (byte offset 0x134).
const SLOT_SET_EDITOR_ID: u32 = 0x134;
/// The vtable slot `OBND` passes the file to (byte offset 0xE0).
const SLOT_LOAD_BOUND: u32 = 0xe0;

const FORM_TYPE_PLACEABLE_WATER: u32 = 0x23;
const CHUNK_MODL: u32 = 0x4c44_4f4d;
const CHUNK_MODT: u32 = 0x5444_4f4d;
const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_DNAM: u32 = 0x4d41_4e44;

// Typed from 004fc540
/// The water's `Load` (`RET 4`: the file): false unless the record is form
/// type 0x23. Then the slot-0x18 call, `TESForm::LoadForm`, form flag bit 0
/// cleared (`00484ab0` with 0), and every chunk: `EDID` (a buffer the size of
/// the chunk, at most 0x200 bytes read, to vtable slot 0x134), `OBND` (slot
/// 0xE0 with the file), `MODL`/`MODT` (`TESModel::LoadModelChunk` on the
/// component at +0x30, or on 0 when `this` is null), `DATA` (8 bytes: a
/// cleared block loaded with `TESForm::LoadData`, swapped when the file
/// swaps; its word at +4 goes to +0x4C, +0x48 is cleared, flag bits 0x1, 0x4,
/// 0x8, 0x40, 0x200 and 0x800 are set and 0x4000_0000 cleared), `DNAM` (the
/// 8 bytes at +0x48; 0x4000_0000 cleared when the record version is below 9;
/// swapped when the file swaps). Returns true at the end of the chunks.
pub fn fn_004fc540(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let base = this.addr();
    if u32::from(
        typed_call!(
            crate::forms::FAMILY,
            0x0047_2660,
            crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
        )
        .into_ret()
        .u8(),
    ) != FORM_TYPE_PLACEABLE_WATER
    {
        return false;
    }
    e.vcall(base, SLOT_CLEAR, &[]);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5110,
        crate::forms::tesform::load_form(e, crate::word_as(this), crate::word_as(file))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), crate::word_as(0u32))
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
                // The game takes a stack buffer as large as the chunk and
                // reads at most 0x200 bytes into it.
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
                let buffer = e.mem.alloc(size.max(1));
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
                e.vcall(base, SLOT_SET_EDITOR_ID, &args![buffer]);
                e.mem.free(buffer);
            }
            CHUNK_OBND => {
                e.vcall(base, SLOT_LOAD_BOUND, &args![file]);
            }
            CHUNK_MODL | CHUNK_MODT => {
                let model = if base == 0 { 0 } else { base + 0x30 };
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
            CHUNK_DATA => {
                let value = e.with_stack(8, |e, block| {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004f_c790,
                        crate::forms::lifecycle::bgsplaceablewater_clear_field_4(
                            e,
                            crate::word_as(block)
                        )
                    );
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0048_61f0,
                        crate::forms::tesform::load_data(
                            e,
                            crate::word_as(this),
                            crate::word_as(file),
                            crate::word_as(block),
                            crate::word_as(8u32)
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
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0053_5aa0,
                            crate::cell_refs::tesland::fn_00535aa0(e, crate::word_as(block))
                        );
                    }
                    e.mem.u32(block.addr() + 4)
                });
                e.mem.set_u32(base + 0x4c, value);
                e.mem.set_u32(base + 0x48, 0);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x004f_c360,
                    crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits(
                        e,
                        crate::word_as(this),
                        crate::word_as(1u8)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x004f_c380,
                    crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits_2(
                        e,
                        crate::word_as(this),
                        crate::word_as(1u8)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x004f_c3a0,
                    crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits_3(
                        e,
                        crate::word_as(this),
                        crate::word_as(1u8)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x004f_c3c0,
                    crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits_4(
                        e,
                        crate::word_as(this),
                        crate::word_as(1u8)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x004f_c3e0,
                    crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits_5(
                        e,
                        crate::word_as(this),
                        crate::word_as(1u8)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x004f_c400,
                    crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits_6(
                        e,
                        crate::word_as(this),
                        crate::word_as(1u8)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x004f_c450,
                    crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits_7(
                        e,
                        crate::word_as(this),
                        crate::word_as(0u8)
                    )
                );
            }
            CHUNK_DNAM => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(base + 0x48),
                        crate::word_as(8u32)
                    )
                );
                if typed_call!(
                    crate::magic::FAMILY,
                    0x0040_3570,
                    crate::magic::alchemy_item::form_version(e, crate::word_as(file))
                )
                .into_ret()
                .u16()
                    < 9
                {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x004f_c450,
                        crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits_7(
                            e,
                            crate::word_as(this),
                            crate::word_as(0u8)
                        )
                    );
                }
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
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0046_2230,
                        crate::forms::lifecycle::tesdatahandler_invoke_swap_word(
                            e,
                            crate::word_as(base + 0x48)
                        )
                    );
                }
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
    vec![entry!(0x004f_c540, fn_004fc540(Ptr, Ptr) -> bool)]
}
