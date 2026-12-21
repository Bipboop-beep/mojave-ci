use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};
/// `TESModel::LoadModelChunk` (Xbox PDB, `004892d0`, cdecl: model, file).
const MODEL_LOAD_MODEL_CHUNK: u32 = 0x0048_92d0;

/// The vtable slot `EDID` passes the editor id to (byte offset 0x134).
const SLOT_SET_EDITOR_ID: u32 = 0x134;
/// The vtable slot `OBND` passes the file to (byte offset 0xE0).
const SLOT_LOAD_BOUND: u32 = 0xe0;

const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_MODL: u32 = 0x4c44_4f4d;
const CHUNK_MODT: u32 = 0x5444_4f4d;
const CHUNK_MODD: u32 = 0x4444_4f4d;
const CHUNK_MOSD: u32 = 0x4453_4f4d;
const CHUNK_MODS: u32 = 0x5344_4f4d;
const CHUNK_LVLD: u32 = 0x444c_564c;
const CHUNK_LVLF: u32 = 0x464c_564c;
const CHUNK_LVLG: u32 = 0x474c_564c;
const CHUNK_LVLO: u32 = 0x4f4c_564c;
const CHUNK_COED: u32 = 0x4445_4f43;

/// `EDID`: the game takes a stack buffer as large as the chunk, reads at most
/// 0x200 bytes into it and gives it to vtable slot 0x134.
fn load_editor_id(e: &mut Engine, object: u32, file: Ptr) {
    let size = typed_call!(
        crate::forms::FAMILY,
        0x0040_1660,
        crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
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
    e.vcall(object, SLOT_SET_EDITOR_ID, &args![buffer]);
    e.mem.free(buffer);
}

// Typed from 00509f80
/// The type-0x24 form's `Load` (`RET 4`: the file): false unless the record
/// is form type 0x24. Clears the 0x20-byte data block at +0x48 (`memset`),
/// runs `TESForm::LoadForm`, clears form flag bit 0 (`00484ab0` with 0), then
/// reads every chunk: `EDID` (vtable slot 0x134), `OBND` (slot 0xE0),
/// `MODL`/`MODT` (`TESModel::LoadModelChunk` on +0x30, or on 0 when `this` is
/// null), `DATA` (0x20 bytes to +0x48 through `TESForm::LoadData`, then
/// byte-swapped by `0050a120` when the file swaps). Returns true.
pub fn fn_00509f80(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let base = this.addr();
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    )
    .into_ret()
    .u8()
        != 0x24
    {
        return false;
    }
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + 0x48),
            crate::word_as(0u32),
            crate::word_as(0x20u32)
        )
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
            CHUNK_OBND => {
                e.vcall(base, SLOT_LOAD_BOUND, &args![file]);
            }
            CHUNK_DATA => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_61f0,
                    crate::forms::tesform::load_data(
                        e,
                        crate::word_as(this),
                        crate::word_as(file),
                        crate::word_as(base + 0x48),
                        crate::word_as(0x20u32)
                    )
                );
            }
            CHUNK_EDID => load_editor_id(e, base, file),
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
            _ => {}
        }
        if chunk == CHUNK_DATA
            && typed_call!(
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
                0x0050_a120,
                crate::forms::file_records::invoke_offset(e, crate::word_as(base + 0x48))
            );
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

/// The leveled entry `LVLO` left for a following `COED` chunk (`011c8e64`).
const PENDING_LEVELED_ENTRY: u32 = 0x011c_8e64;

// Typed from 0050a930
/// The type-0x2D (leveled list) form's `Load` (`RET 4`: the file): false
/// unless the record is form type 0x2D. `TESForm::LoadForm`, then for each
/// chunk (the tag is read again for `LVLO`/`COED`):
/// - `EDID` (slot 0x134) and `OBND` (slot 0xE0) as the other forms;
/// - `LVLO`: a cleared 12-byte entry read (byte-swapped by `00488510` when the
///   file swaps) and added through `00487a60` on the list at +0x30 with its
///   16-bit level (+0), form id (+4), 16-bit count (+8) and 0; the result is
///   kept in `011c8e64`;
/// - `COED`: when an entry is kept, a 0xC-byte block (`00401000`) constructed
///   by `ContainerItemExtra::ContainerItemExtra` (`0040e690`; null if the
///   allocation fails), loaded from the file (`0040e780`), stored at the
///   entry's +8; the kept entry is then forgotten;
/// - `LVLD`: a byte read with size 0, passed to `0042e680` on +0x30;
/// - `LVLF`: read to +0x3D with size 0; `LVLG`: a word (`TESFile::GetChunkData`)
///   to +0x40;
/// - `MODL`/`MODT`/`MODD`/`MOSD`: `TESModel::LoadModelChunk` on +0x4C (0 when
///   `this` is null); `MODS`: the chunk into a buffer its size, unpacked by
///   `TESModelTextureSwap::UnpackTextureSwapChunkData` (`0048a7b0`) on +0x4C
///   with the record version.
///
/// At the end clears form flag bit 0 and returns true.
pub fn fn_0050a930(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let base = this.addr();
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    )
    .into_ret()
    .u8()
        != 0x2d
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
        match chunk {
            CHUNK_EDID => load_editor_id(e, base, file),
            CHUNK_OBND => {
                e.vcall(base, SLOT_LOAD_BOUND, &args![file]);
            }
            CHUNK_LVLO | CHUNK_COED => {
                let tag = typed_call!(
                    crate::forms::FAMILY,
                    0x0047_26b0,
                    crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
                )
                .into_ret()
                .u32();
                if tag == CHUNK_COED {
                    let pending = e.global::<u32>(PENDING_LEVELED_ENTRY);
                    if pending != 0 {
                        let block = typed_call!(
                            crate::crt::FAMILY,
                            0x0040_1000,
                            crate::crt::crt_a::operator_new(e, crate::word_as(0xcu32))
                        )
                        .into_ret()
                        .u32();
                        let extra = if block != 0 {
                            typed_call!(
                                crate::forms::FAMILY,
                                0x0040_e690,
                                crate::forms::container_item_extra::construct(
                                    e,
                                    crate::word_as(block)
                                )
                            )
                            .into_ret()
                            .u32()
                        } else {
                            0
                        };
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0040_e780,
                            crate::forms::container_item_extra::load(
                                e,
                                crate::word_as(extra),
                                crate::word_as(file)
                            )
                        );
                        let pending = e.global::<u32>(PENDING_LEVELED_ENTRY);
                        e.mem.set_u32(pending + 8, extra);
                        e.set_global::<u32>(PENDING_LEVELED_ENTRY, 0);
                    }
                } else if tag == CHUNK_LVLO {
                    let entry = e.with_stack(0xc, |e, local| {
                        typed_call!(
                            crate::crt::FAMILY,
                            0x0040_3d30,
                            crate::crt::mem::memset_wrapper(
                                e,
                                crate::word_as(local),
                                crate::word_as(0u32),
                                crate::word_as(0xcu32)
                            )
                        );
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0047_2890,
                            crate::forms::plugin_loading::read_sized_chunk(
                                e,
                                crate::word_as(file),
                                crate::word_as(local),
                                crate::word_as(0xcu32)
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
                                crate::forms::FAMILY,
                                0x0048_8510,
                                crate::forms::leveled_list::swap_record(e, crate::word_as(local))
                            );
                        }
                        let level = u32::from(e.mem.u16(local.addr()));
                        let form = e.mem.u32(local.addr() + 4);
                        let count = u32::from(e.mem.u16(local.addr() + 8));
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0048_7a60,
                            crate::forms::leveled_list::add_object(
                                e,
                                crate::word_as(base + 0x30),
                                crate::word_as(level),
                                crate::word_as(count),
                                crate::word_as(form),
                                crate::word_as(0u32)
                            )
                        )
                        .into_ret()
                        .u32()
                    });
                    e.set_global::<u32>(PENDING_LEVELED_ENTRY, entry);
                }
            }
            CHUNK_LVLD => {
                let value = e.with_stack(4, |e, local| {
                    e.mem.set_u8(local.addr(), 0);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(local),
                            crate::word_as(0u32)
                        )
                    );
                    e.mem.u8(local.addr())
                });
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_e680,
                    crate::extra_data::more_setters::set_byte_c(
                        e,
                        crate::word_as(base + 0x30),
                        crate::word_as(u32::from(value))
                    )
                );
            }
            CHUNK_LVLF => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(base + 0x3d),
                        crate::word_as(0u32)
                    )
                );
            }
            CHUNK_LVLG => {
                let value = e.with_stack(4, |e, local| {
                    e.mem.set_u32(local.addr(), 0);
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
                e.mem.set_u32(base + 0x40, value);
            }
            CHUNK_MODL | CHUNK_MODT | CHUNK_MODD | CHUNK_MOSD => {
                let model = if base == 0 { 0 } else { base + 0x4c };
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
                let buffer = e.mem.alloc(size.max(1));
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
                let version = u32::from(
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0040_3570,
                        crate::magic::alchemy_item::form_version(e, crate::word_as(file))
                    )
                    .into_ret()
                    .u16(),
                );
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_a7b0,
                    crate::forms::texture_swaps::unpack(
                        e,
                        crate::word_as(base + 0x4c),
                        crate::word_as(buffer),
                        crate::word_as(size),
                        crate::word_as(version)
                    )
                );
                e.mem.free(buffer);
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
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), crate::word_as(0u32))
    );
    true
}

// Typed from 0050a2a0
/// Whether `other` differs (`RET 4`, `AL`): true unless it casts (`__RTDynamicCast` from
/// `01183028` to `0118a260`), `TESForm::CompareAllComponents` finds no difference and every
/// pair of the vtable getters answers the same: the bytes of slots 0x180, 0x188, 0x190, the
/// 16-bit value of 0x1A0, the word of 0x1A8, the floats of 0x1B0, 0x1B8, 0x1C0, 0x1C8
/// (`FUCOMPP`, a NaN differs) and the bytes of 0x1D0, 0x1D8, 0x1E0.
pub fn fn_0050a2a0(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let ours = this.addr();
    let theirs = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            crate::word_as(0u32),
            crate::word_as(0x0118_3028u32),
            crate::word_as(0x0118_a260u32),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    if theirs == 0 {
        return true;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(theirs)
        )
    )
    .into_ret()
    .bool()
    {
        return true;
    }
    for slot in [0x180u32, 0x188, 0x190] {
        let mine = e.vcall(ours, slot, &args![]).u8();
        if mine != e.vcall(theirs, slot, &args![]).u8() {
            return true;
        }
    }
    let mine = e.vcall(ours, 0x1a0, &args![]).u16();
    if mine != e.vcall(theirs, 0x1a0, &args![]).u16() {
        return true;
    }
    let mine = e.vcall(ours, 0x1a8, &args![]).u32();
    if mine != e.vcall(theirs, 0x1a8, &args![]).u32() {
        return true;
    }
    for slot in [0x1b0u32, 0x1b8, 0x1c0, 0x1c8] {
        let mine = e.vcall(ours, slot, &args![]).f64();
        let other_value = e.vcall(theirs, slot, &args![]).f64();
        // FUCOMPP, `TEST AH,0x44`, `JNP`: equal only when ordered and equal.
        if mine.partial_cmp(&other_value) != Some(std::cmp::Ordering::Equal) {
            return true;
        }
    }
    for slot in [0x1d0u32, 0x1d8, 0x1e0] {
        let mine = e.vcall(ours, slot, &args![]).u8();
        if mine != e.vcall(theirs, slot, &args![]).u8() {
            return true;
        }
    }
    false
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0050_9f80, fn_00509f80(Ptr, Ptr) -> bool),
        entry!(0x0050_a2a0, fn_0050a2a0(Ptr, u32) -> bool),
        entry!(0x0050_a930, fn_0050a930(Ptr, Ptr) -> bool),
    ]
}
