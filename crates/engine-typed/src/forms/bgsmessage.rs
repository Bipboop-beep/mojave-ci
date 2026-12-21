use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

const FORM_SET_FLAG: u32 = 0x0048_4ab0;
const ICON_SET: u32 = 0x0086_cf00;

/// `TESFile` chunk reading (see `bgsaddonnode.rs`).
const FILE_FORM_TYPE: u32 = 0x0047_2660;
const FILE_CHUNK_TYPE: u32 = 0x0047_26b0;
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
const FILE_CHUNK_SIZE: u32 = 0x0040_1660;
const FILE_CHUNK_DATA: u32 = 0x0047_27f0;
const FILE_CHUNK_DATA_SIZED: u32 = 0x0047_2890;

const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_FULL: u32 = 0x4c4c_5546;
const CHUNK_DESC: u32 = 0x4353_4544;
const CHUNK_INAM: u32 = 0x4d41_4e49;
const CHUNK_DNAM: u32 = 0x4d41_4e44;
const CHUNK_TNAM: u32 = 0x4d41_4e54;
const CHUNK_ITXT: u32 = 0x5458_5449;
const CHUNK_CTDA: u32 = 0x4144_5443;

// Typed from 00590880
/// `BGSMessage::Load` (Xbox PDB): reads the form type (not checked),
/// `TESForm::LoadForm`, `00484ab0(0)` and each chunk: `EDID` (vtable
/// +0x134), `OBND` (vtable +0xE0), `FULL` (+0x18, `00487050`), `DESC`
/// (+0x24, `00482d50`), `INAM` (the icon's form id, `0086cf00`), `DNAM`
/// (+0x38), `TNAM` (+0x3C), `ITXT` (a new menu item, 0x10 bytes built by
/// `00590b60`, its text set by `004037f0`, added by `005911d0`) and `CTDA`
/// (a condition for the last item, `00680960` on its +8; none before the
/// first item). Returns true.
pub fn bgs_message_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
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
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), crate::word_as(0u32))
    );
    let or_null = |offset: u32| if this.is_null() { 0 } else { base + offset };
    let mut item = 0u32;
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
            CHUNK_FULL => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_7050,
                    crate::forms::form_components::load_full_name(
                        e,
                        crate::word_as(or_null(0x18)),
                        crate::word_as(file)
                    )
                );
            }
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
                // `__alloca_probe_16` (`00ec5ec0`): the buffer on the stack.
                e.with_stack((size.wrapping_add(15) & !15).max(16), |e, text| {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(text),
                            crate::word_as(0x200u32)
                        )
                    );
                    e.vcall(base, 0x134, &args![text]);
                });
            }
            CHUNK_CTDA => {
                if item != 0 {
                    typed_call!(
                        crate::scripts::FAMILY,
                        0x0068_0960,
                        crate::scripts::condition::condition_load(
                            e,
                            crate::word_as(item + 8),
                            crate::word_as(file)
                        )
                    );
                }
            }
            CHUNK_DESC => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_2d50,
                    crate::forms::methods::tes_description_load_description_data(
                        e,
                        crate::word_as(or_null(0x24)),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_OBND => {
                e.vcall(base, 0xe0, &args![file]);
            }
            CHUNK_TNAM => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_27f0,
                    crate::forms::operations::tes_file_get_chunk_data(
                        e,
                        crate::word_as(file),
                        crate::word_as(base + 0x3c)
                    )
                );
            }
            CHUNK_DNAM => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_27f0,
                    crate::forms::operations::tes_file_get_chunk_data(
                        e,
                        crate::word_as(file),
                        crate::word_as(base + 0x38)
                    )
                );
            }
            CHUNK_INAM => {
                let id = e.with_stack(4, |e, slot| {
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
                typed_call!(
                    crate::main_unit::FAMILY,
                    0x0086_cf00,
                    crate::main_unit::unit::fn_0086cf00(
                        e,
                        crate::word_as(this),
                        crate::word_as(id)
                    )
                );
            }
            CHUNK_ITXT => {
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
                // `__alloca_probe_16` (`00ec5ec0`): the buffer on the stack.
                item = e.with_stack((size.wrapping_add(15) & !15).max(16), |e, text| {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(text),
                            crate::word_as(0u32)
                        )
                    );
                    let block = typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1000,
                        crate::crt::crt_a::operator_new(e, crate::word_as(0x10u32))
                    )
                    .into_ret()
                    .u32();
                    let new_item = if block == 0 {
                        0
                    } else {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0059_0b60,
                            crate::forms::lifecycle::bgsmessage_load(e, crate::word_as(block))
                        )
                        .addr()
                    };
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0040_37f0,
                        crate::magic::effect_processing::bs_string_set(
                            e,
                            crate::word_as(new_item),
                            crate::word_as(text),
                            crate::word_as(0u32)
                        )
                    );
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0059_11d0,
                        crate::forms::fallout_shared::add_message_item(
                            e,
                            crate::word_as(this),
                            crate::word_as(new_item)
                        )
                    );
                    new_item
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
    vec![entry!(0x0059_0880, bgs_message_load(Ptr, Ptr) -> bool)]
}
