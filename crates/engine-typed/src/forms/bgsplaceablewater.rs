use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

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
