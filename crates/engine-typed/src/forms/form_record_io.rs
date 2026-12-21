use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// Record tags (`u32::from_le_bytes` of the four characters) the loader `0051b280` tells apart.
const MODL: u32 = u32::from_le_bytes(*b"MODL");
const MODD: u32 = u32::from_le_bytes(*b"MODD");
const MOSD: u32 = u32::from_le_bytes(*b"MOSD");
const MODT: u32 = u32::from_le_bytes(*b"MODT");
const MODS: u32 = u32::from_le_bytes(*b"MODS");
const OBND: u32 = u32::from_le_bytes(*b"OBND");
const EDID: u32 = u32::from_le_bytes(*b"EDID");
const BRUS: u32 = u32::from_le_bytes(*b"BRUS");
const RNAM: u32 = u32::from_le_bytes(*b"RNAM");

// Typed from 0051b280
/// Record loader of the form `0051b140` constructs (form type 0x20; the engine map gives the
/// function no name, so the class is unconfirmed). `this` is the form and `file` the `TESFile`
/// positioned on its record. Always answers true.
///
/// It asks the file for the record's form type (`00472660`, the answer is not used), runs
/// `TESForm::LoadForm` (`00485110`) and then walks the record's chunks (`TESFile::GetTESChunk`
/// `004726b0` / `NextChunk` `004726f0`):
///
/// - `MODL`, `MODD`, `MOSD`, `MODT`: `TESModel::LoadModelChunk` (`004892d0`) on the model at
///   `+0x30` (null for a null form);
/// - `MODS`: reads the chunk and unpacks its texture swaps into the model at `+0x30`
///   (`0048a7b0` with the buffer, its size and the file's `AX` word at `00403570`);
/// - `OBND`: virtual slot `+0xe0` with the file;
/// - `EDID`: reads the chunk (limit 0x200) into a buffer and runs virtual slot `+0x134` on it;
/// - `BRUS`: reads a word with `TESFile::GetChunkData` and stores it as a byte at `+0x50`,
///   0xff when it is above 10;
/// - `RNAM`: reads a word into `+0x54`.
///
/// The buffers the game takes from the stack (`__alloca_probe_16`) are heap blocks here.
pub fn fn_0051b280(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let base = this.addr();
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
            MODL | MODD | MOSD | MODT => {
                let model = if base != 0 { base + 0x30 } else { 0 };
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
            OBND => {
                e.vcall(base, 0xe0, &args![file]);
            }
            EDID => {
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
                let buffer = e.mem.alloc(size);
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
                e.mem.free(buffer);
            }
            MODS => {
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
                let buffer = e.mem.alloc(size);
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
                let swap_flags = typed_call!(
                    crate::magic::FAMILY,
                    0x0040_3570,
                    crate::magic::alchemy_item::form_version(e, crate::word_as(file))
                )
                .into_ret()
                .u32()
                    & 0xffff;
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_a7b0,
                    crate::forms::texture_swaps::unpack(
                        e,
                        crate::word_as(base + 0x30),
                        crate::word_as(buffer),
                        crate::word_as(size),
                        crate::word_as(swap_flags)
                    )
                );
                e.mem.free(buffer);
            }
            BRUS => {
                let value = e.mem.alloc(4);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_27f0,
                    crate::forms::operations::tes_file_get_chunk_data(
                        e,
                        crate::word_as(file),
                        crate::word_as(value)
                    )
                );
                let value_read = e.mem.u32(value);
                let stored = if value_read > 10 { 0xff } else { value_read };
                e.mem.set_u8(base + 0x50, stored as u8);
                e.mem.free(value);
            }
            RNAM => {
                let value = e.mem.alloc(4);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_27f0,
                    crate::forms::operations::tes_file_get_chunk_data(
                        e,
                        crate::word_as(file),
                        crate::word_as(value)
                    )
                );
                let value_read = e.mem.u32(value);
                e.mem.set_u32(base + 0x54, value_read);
                e.mem.free(value);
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

// Typed from 0051b4b0
/// No map name (`thiscall`; the form's save): `StartForm`, the model at
/// +0x30 saved with the chunk names `MODL`, `MODT`, `MODS`, a `BRUS` chunk
/// with the byte at +0x50, an `RNAM` chunk with what `0084e3a0` answers
/// for the word at +0x54 when it is set, then `CloseForm`.
pub fn fn_0051b4b0(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_a520,
        crate::forms::file_records::tes_model_texture_swap_save(
            e,
            crate::word_as(at + 0x30),
            crate::word_as(MODL),
            crate::word_as(MODT),
            crate::word_as(MODS)
        )
    );
    let byte = u32::from(e.mem.u8(at + 0x50));
    typed_call!(
        crate::forms::FAMILY,
        0x0048_58f0,
        crate::forms::tesform::add_chunk_byte(e, crate::word_as(BRUS), crate::word_as(byte))
    );
    let member = e.mem.u32(at + 0x54);
    if member != 0 {
        let value = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, member));
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5910,
            crate::forms::tesform::add_chunk_word(e, crate::word_as(RNAM), crate::word_as(value))
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0051_b280, fn_0051b280(Ptr, Ptr) -> bool),
        entry!(0x0051_b4b0, fn_0051b4b0(Ptr)),
    ]
}
