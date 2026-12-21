use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `008454f0` (unnamed in the engine map; `thiscall`, `RET 4`): the
/// arrays' release with its byte (free the buffer when set).
const ARRAY_RELEASE_008454F0: u32 = 0x0084_54f0;
/// The virtual slot (byte offset) of the arrays' buffer allocation (the
/// `005ef330` / `005ef510` overrides).
const SLOT_ALLOCATE: u32 = 0x04;
/// `005ef9a0` (unnamed in the engine map; `thiscall`, `RET 8`: first,
/// count): constructs `LookIK_Head_DATA` elements in place.
const LOOK_IK_CONSTRUCT_005EF9A0: u32 = 0x005e_f9a0;
/// `005efa80` (unnamed in the engine map; `thiscall`, `RET 8`: capacity,
/// count): moves the `LookIK_Head_DATA` buffer to a new capacity.
const LOOK_IK_RESERVE_005EFA80: u32 = 0x005e_fa80;
/// `005efbc0` (unnamed in the engine map; `thiscall`, `RET 8`: first,
/// count): constructs `GrabIK_Arm_DATA` elements in place.
const GRAB_IK_CONSTRUCT_005EFBC0: u32 = 0x005e_fbc0;
/// `005efc90` (unnamed in the engine map; `thiscall`, `RET 8`: capacity,
/// count): moves the `GrabIK_Arm_DATA` buffer to a new capacity.
const GRAB_IK_RESERVE_005EFC90: u32 = 0x005e_fc90;
/// `0072ba80` (unnamed in the engine map; `thiscall`, `RET 8`: first,
/// count): the step run on the elements dropped by a shrink.
const ARRAY_DROP_0072BA80: u32 = 0x0072_ba80;

/// One `BSSimpleArray` instance's element size and its two element helpers.
struct ArrayKind {
    element: u32,
    construct: u32,
    reserve: u32,
}

const LOOK_IK: ArrayKind = ArrayKind {
    element: 0x28,
    construct: LOOK_IK_CONSTRUCT_005EF9A0,
    reserve: LOOK_IK_RESERVE_005EFA80,
};

const GRAB_IK: ArrayKind = ArrayKind {
    element: 6,
    construct: GRAB_IK_CONSTRUCT_005EFBC0,
    reserve: GRAB_IK_RESERVE_005EFC90,
};

/// The shared body of `005efb30` and `005efd40` (`BSSimpleArray`'s
/// initialization with a reserve and a size; buffer +4, size +8,
/// capacity +0xC).
fn array_initialize(e: &mut Engine, this: Ptr, reserve: u32, size: u32, kind: &ArrayKind) {
    let base = this.addr();
    e.mem.set_u32(base + 4, 0);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 0xc, 0);
    let mut reserve = reserve;
    if size > reserve {
        reserve = size;
    }
    if reserve > 0 {
        let buffer = e.vcall(base, SLOT_ALLOCATE, &args![reserve]).u32();
        e.mem.set_u32(base + 4, buffer);
        e.mem.set_u32(base + 0xc, reserve);
    }
    if size > 0 {
        let buffer = e.mem.u32(base + 4);
        e.call(kind.construct, &args![this, buffer, size]);
        e.mem.set_u32(base + 8, size);
    }
}

/// The shared body of `005ef1f0` and `005ef3d0` (`BSSimpleArray::SetSize`).
fn array_set_size(e: &mut Engine, this: Ptr, size: u32, free_extra: u8, kind: &ArrayKind) {
    let base = this.addr();
    if size == 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0084_54f0,
            crate::dispatch::refs::array_clear(
                e,
                crate::word_as(this),
                crate::word_as(u32::from(free_extra))
            )
        );
        return;
    }
    if size > e.mem.u32(base + 0xc) {
        if e.mem.u32(base + 0xc) == 0 {
            let buffer = e.vcall(base, SLOT_ALLOCATE, &args![size]).u32();
            e.mem.set_u32(base + 4, buffer);
            e.mem.set_u32(base + 0xc, size);
        } else {
            let count = e.mem.u32(base + 8);
            e.call(kind.reserve, &args![this, size, count]);
            e.mem.set_u32(base + 0xc, size);
        }
        let count = e.mem.u32(base + 8);
        let first = count
            .wrapping_mul(kind.element)
            .wrapping_add(e.mem.u32(base + 4));
        e.call(
            kind.construct,
            &args![this, first, size.wrapping_sub(count)],
        );
        e.mem.set_u32(base + 8, size);
    } else if size < e.mem.u32(base + 8) {
        let count = e.mem.u32(base + 8);
        let first = size
            .wrapping_mul(kind.element)
            .wrapping_add(e.mem.u32(base + 4));
        typed_call!(
            crate::interface::FAMILY,
            0x0072_ba80,
            crate::interface::fields::recipemenu_empty_callback(
                e,
                crate::word_as(this),
                crate::word_as(first),
                crate::word_as(count.wrapping_sub(size))
            )
        );
        e.mem.set_u32(base + 8, size);
        if free_extra != 0 && size <= e.mem.u32(base + 0xc) >> 2 {
            e.call(kind.reserve, &args![this, size, size]);
            e.mem.set_u32(base + 0xc, size);
        }
    } else {
        let count = e.mem.u32(base + 8);
        let first = count
            .wrapping_mul(kind.element)
            .wrapping_add(e.mem.u32(base + 4));
        e.call(
            kind.construct,
            &args![this, first, size.wrapping_sub(count)],
        );
        e.mem.set_u32(base + 8, size);
    }
}

// Typed from 005efb30
/// `BSSimpleArray<LookIK_Head_DATA,1024>` initialization (unnamed in the
/// engine map; `RET 8`): clears buffer, size and capacity; the reserve is
/// raised to `size` when smaller (unsigned); a non-zero reserve allocates
/// the buffer through vtable slot +4 and sets the capacity; a non-zero
/// size constructs that many elements (`005ef9a0`) and sets the size.
pub fn fn_005efb30(e: &mut Engine, this: Ptr, reserve: u32, size: u32) {
    array_initialize(e, this, reserve, size, &LOOK_IK);
}

// Typed from 005efd40
/// `BSSimpleArray<GrabIK_Arm_DATA,1024>` initialization (unnamed in the
/// engine map; `RET 8`), as `005efb30` with the element helper `005efbc0`.
pub fn fn_005efd40(e: &mut Engine, this: Ptr, reserve: u32, size: u32) {
    array_initialize(e, this, reserve, size, &GRAB_IK);
}

// Typed from 005ef1f0
/// `BSSimpleArray<LookIK_Head_DATA,1024>::SetSize` (unnamed in the engine
/// map; `RET 8`): size 0 releases (`008454f0` with `free_extra`). Above the
/// capacity, the buffer is allocated (no capacity yet, vtable slot +4) or
/// moved (`005efa80(size, count)`), the capacity becomes `size`, and the
/// new elements are constructed (`005ef9a0`). Below the current size, the
/// dropped elements go through `0072ba80`, and with `free_extra` set and
/// the new size at most a quarter of the capacity the buffer shrinks to it
/// (`005efa80(size, size)`). Otherwise the elements from the current size
/// up are constructed. The size becomes `size` in every non-zero case.
pub fn fn_005ef1f0(e: &mut Engine, this: Ptr, size: u32, free_extra: u8) {
    array_set_size(e, this, size, free_extra, &LOOK_IK);
}

// Typed from 005ef3d0
/// `BSSimpleArray<GrabIK_Arm_DATA,1024>::SetSize` (unnamed in the engine
/// map; `RET 8`), as `005ef1f0` with 6-byte elements and the helpers
/// `005efbc0` / `005efc90`.
pub fn fn_005ef3d0(e: &mut Engine, this: Ptr, size: u32, free_extra: u8) {
    array_set_size(e, this, size, free_extra, &GRAB_IK);
}

/// `TESFile::GetTESForm` (`00472660`, engine map): the current record's type.
const GET_TES_FORM: u32 = 0x0047_2660;
/// `TESForm::LoadForm` (`00485110`, engine map; `thiscall`, `RET 4`).
const TES_FORM_LOAD_FORM: u32 = 0x0048_5110;
/// `TESFile::GetTESChunk` (`004726b0`, Xbox PDB).
const GET_TES_CHUNK: u32 = 0x0047_26b0;
/// `00401660` (unnamed in the engine map): the file's current chunk size.
const CHUNK_SIZE_00401660: u32 = 0x0040_1660;
/// `TESFile::GetChunkData_ov3` (`00472890`, Xbox PDB; buffer and size).
const GET_CHUNK_DATA: u32 = 0x0047_2890;
/// `TESFile::GetChunkData` (`004727f0`, engine map; `thiscall`, `RET 4`).
const GET_CHUNK_DATA_WORD: u32 = 0x0047_27f0;
/// `004726f0` (unnamed in the engine map): moves to the next chunk (false at the end).
const ADVANCE_004726F0: u32 = 0x0047_26f0;
/// `00401680` (unnamed in the engine map): the file's byte at +0x299.
const FILE_FLAG_00401680: u32 = 0x0040_1680;
/// The form's virtual slot (byte offset) given the editor id.
const SLOT_SET_EDITOR_ID: u32 = 0x134;
/// The form's virtual slot (byte offset) that reads the bounds chunk.
const SLOT_LOAD_BOUNDS: u32 = 0xe0;
/// `TESModel::LoadModelChunk` (`004892d0`, engine map; cdecl, the model and the file).
const LOAD_MODEL_CHUNK: u32 = 0x0048_92d0;
/// `005ee510` (unnamed in the engine map): fixes up the `DATA` record read
/// when the file's byte is set.
const FIX_DATA_005EE510: u32 = 0x005e_e510;
/// `BSSimpleArray<unsigned short,1024>::SetSize` (`005eee80`, engine map; `RET 8`).
const SHORT_ARRAY_SET_SIZE: u32 = 0x005e_ee80;
/// `005ef010` (unnamed in the engine map; `thiscall`, `RET 8`): the
/// `SetSize` of the array at +0xC0.
const ARRAY_SET_SIZE_005EF010: u32 = 0x005e_f010;
/// `005ee380` (unnamed in the engine map): fixes up the `RAFD` block.
const FIX_FEEDBACK_005EE380: u32 = 0x005e_e380;
/// `005ee580` (unnamed in the engine map): fixes up the `RAPS` block.
const FIX_POSE_005EE580: u32 = 0x005e_e580;
/// `005eeda0` (unnamed in the engine map; `thiscall`, `RET 4`): the address
/// of an element of the array at +0x80.
const SHORT_ARRAY_AT_005EEDA0: u32 = 0x005e_eda0;
/// `00407a90` (unnamed in the engine map; cdecl, an address and a byte):
/// fixes up one 16-bit element.
const FIX_SHORT_00407A90: u32 = 0x0040_7a90;
/// `004037f0` (unnamed in the engine map; `thiscall`, `RET 8`): sets a
/// string from a C string and a length.
const STRING_SET: u32 = 0x0040_37f0;

// Typed from 005ee640
/// `BGSRagdoll::Load` (Xbox PDB; `thiscall`, `RET 4`): false unless the
/// record's type (`TESFile::GetTESForm`) is 0x63. Then `TESForm::LoadForm`
/// and, chunk by chunk until a zero chunk type or the last chunk:
/// `EDID` (read 0x200 bytes into a stack buffer of the chunk's size, the
/// exe's `_alloca`; here the engine's stack block; given to slot +0x134),
/// `OBND` (slot +0xE0 with the file), `MODL`/`MODT` (`LoadModelChunk` on
/// the model at +0x18, or null for a null `this`), `DATA` (14 bytes, fixed
/// up by `005ee510` when the file's byte is set: four 16-bit sizes for the
/// arrays at +0x80, +0xC0, +0xE4 and +0x108, each `SetSize(n, 1)`, and five
/// bytes to +0x40, +0x90, +0xD0, +0xF4 and +0x118), `XNAM` (a word to +0x144),
/// `TNAM` (a word to +0x140), `RAFD` (0x3C bytes to +0x44, fixed up by
/// `005ee380`), `RAFB` (the 16-bit elements of the array at +0x80, each
/// fixed up by `00407a90`), `RAPS` (0x18 bytes to +0x124, fixed up by
/// `005ee580`) and `ANAM` (a stack buffer of the chunk's size, read with
/// size 0 into the string at +0x11C). Returns true.
pub fn bgs_ragdoll_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    )
    .into_ret()
    .u32()
        != 0x63
    {
        return false;
    }
    let base = this.addr();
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
            // EDID
            0x4449_4445 => {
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
                e.with_stack(size, |e, buffer| {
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
                });
            }
            // OBND
            0x444e_424f => {
                e.vcall(base, SLOT_LOAD_BOUNDS, &args![file]);
            }
            // MODL, MODT
            0x4c44_4f4d | 0x5444_4f4d => {
                let model = if this.is_null() { 0 } else { base + 0x18 };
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
            // DATA
            0x4154_4144 => {
                e.with_stack(0x10, |e, data| {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(data),
                            crate::word_as(0xeu32)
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
                    .u8()
                        != 0
                    {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x005e_e510,
                            crate::forms::component_queries::data_invoke_argument(
                                e,
                                crate::word_as(data)
                            )
                        );
                    }
                    let d = data.addr();
                    let count = u32::from(e.mem.u16(d));
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x005e_ee80,
                        crate::pathing::navmesh_loadsave::unsigned_short_set_size(
                            e,
                            crate::word_as(base + 0x80),
                            crate::word_as(count),
                            crate::word_as(1u32)
                        )
                    );
                    let count = u32::from(e.mem.u16(d + 2));
                    typed_call!(
                        crate::forms::FAMILY,
                        0x005e_f010,
                        crate::forms::unplaced_a_005::recipes_ragdoll::leg_array_set_size(
                            e,
                            crate::word_as(base + 0xc0),
                            crate::word_as(count),
                            crate::word_as(1u32)
                        )
                    );
                    let count = u32::from(e.mem.u16(d + 4));
                    typed_call!(
                        crate::forms::FAMILY,
                        0x005e_f1f0,
                        crate::forms::bgsragdoll::fn_005ef1f0(
                            e,
                            crate::word_as(Ptr::<()>::new(base + 0xe4)),
                            crate::word_as(count),
                            crate::word_as(1)
                        )
                    );
                    let count = u32::from(e.mem.u16(d + 6));
                    typed_call!(
                        crate::forms::FAMILY,
                        0x005e_f3d0,
                        crate::forms::bgsragdoll::fn_005ef3d0(
                            e,
                            crate::word_as(Ptr::<()>::new(base + 0x108)),
                            crate::word_as(count),
                            crate::word_as(1)
                        )
                    );
                    for (index, offset) in [0x40u32, 0x90, 0xd0, 0xf4, 0x118].iter().enumerate() {
                        let byte = e.mem.u8(d + 8 + index as u32);
                        e.mem.set_u8(base + offset, byte);
                    }
                });
            }
            // XNAM, TNAM
            0x4d41_4e58 | 0x4d41_4e54 => {
                let offset = if chunk == 0x4d41_4e58 { 0x144 } else { 0x140 };
                let word = e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), 0);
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
                e.mem.set_u32(base + offset, word);
            }
            // RAFD
            0x4446_4152 => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(base + 0x44),
                        crate::word_as(0x3cu32)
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
                .u8()
                    != 0
                {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x005e_e380,
                        crate::forms::component_queries::bgsragdoll_invoke_argument(
                            e,
                            crate::word_as(base + 0x44)
                        )
                    );
                }
            }
            // RAFB
            0x4246_4152 => {
                let bytes =
                    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, base + 0x80)) << 1;
                let first = typed_call!(
                    crate::forms::FAMILY,
                    0x005e_eda0,
                    crate::forms::unplaced_a_005::recipes_ragdoll::simple_array_elem_2(
                        e,
                        crate::word_as(base + 0x80),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(first),
                        crate::word_as(bytes)
                    )
                );
                let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, base + 0x80));
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1680,
                    crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                        e,
                        crate::word_as(file)
                    )
                )
                .into_ret()
                .u8()
                    != 0
                {
                    let mut index: u32 = 0;
                    while index < count {
                        let element = typed_call!(
                            crate::forms::FAMILY,
                            0x005e_eda0,
                            crate::forms::unplaced_a_005::recipes_ragdoll::simple_array_elem_2(
                                e,
                                crate::word_as(base + 0x80),
                                crate::word_as(index)
                            )
                        )
                        .into_ret()
                        .u32();
                        typed_call!(
                            crate::magic::FAMILY,
                            0x0040_7a90,
                            crate::magic::effect_setting::swap_half(
                                e,
                                crate::word_as(element),
                                crate::word_as(0u32)
                            )
                        );
                        index = index.wrapping_add(1);
                    }
                }
            }
            // RAPS
            0x5350_4152 => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(base + 0x124),
                        crate::word_as(0x18u32)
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
                .u8()
                    != 0
                {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x005e_e580,
                        crate::forms::component_queries::raps_invoke_argument(
                            e,
                            crate::word_as(base + 0x124)
                        )
                    );
                }
            }
            // ANAM
            0x4d41_4e41 => {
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
                e.with_stack(size, |e, buffer| {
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
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0040_37f0,
                        crate::magic::effect_processing::bs_string_set(
                            e,
                            crate::word_as(base + 0x11c),
                            crate::word_as(buffer),
                            crate::word_as(0u32)
                        )
                    );
                });
            }
            _ => {}
        }
        if typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        )
        .into_ret()
        .u8()
            == 0
        {
            break;
        }
    }
    true
}

/// `TESForm::StartForm`, `TESForm::CloseForm` (Xbox PDB, `004855a0`,
/// `00485680`).
const START_FORM: u32 = 0x0048_55a0;
const CLOSE_FORM: u32 = 0x0048_5680;
/// `TESModel::Save` (Xbox PDB, `004891d0`; `RET 8`: two signatures).
const MODEL_SAVE: u32 = 0x0048_91d0;
/// Chunk writers (cdecl): a word (`00485910`), data
/// (`TESForm::__AddChunkData`, `00485990`: signature, data, size), 16-bit
/// values (`00485730`: signature, data, count), bytes
/// (`TESForm::AddChunkArray`, `004856f0`: signature, data, size).
const ADD_CHUNK_WORD: u32 = 0x0048_5910;
const ADD_CHUNK_DATA: u32 = 0x0048_5990;
const ADD_CHUNK_SHORTS: u32 = 0x0048_5730;
const ADD_CHUNK_ARRAY: u32 = 0x0048_56f0;
/// Whether the data written needs byte swapping (`00401500`, no arguments).
const SAVE_SWAPS: u32 = 0x0040_1500;
/// A `BSStringT`'s length (`004048e0`) and characters (`00559450`).
const STRING_LENGTH: u32 = 0x0040_48e0;
/// The chunk signatures as the words the exe pushes: `MODL`, `MODT`, `NVER`,
/// `DATA`, `XNAM`, `TNAM`, `RAFD`, `RAFB`, `RAPS`, `ANAM`.
const SIG_MODL: u32 = 0x4c44_4f4d;
const SIG_MODT: u32 = 0x5444_4f4d;
const SIG_NVER: u32 = 0x5245_564e;
const SIG_DATA: u32 = 0x4154_4144;
const SIG_XNAM: u32 = 0x4d41_4e58;
const SIG_TNAM: u32 = 0x4d41_4e54;
const SIG_RAFD: u32 = 0x4446_4152;
const SIG_RAFB: u32 = 0x4246_4152;
const SIG_RAPS: u32 = 0x5350_4152;
const SIG_ANAM: u32 = 0x4d41_4e41;

// Typed from 005ee110
/// `BGSRagdoll::Save` (Xbox PDB): starts the form, saves the model at
/// +0x18 (`MODL`/`MODT`), `NVER` 1, then the 14-byte `DATA` block from the
/// stack: the sizes (low 16 bits of `0044ddc0`) of the arrays at +0x80,
/// +0xC0, +0xE4 and +0x108 and the bytes at +0x40, +0x90, +0xD0, +0xF4 and
/// +0x118 (its last byte is never written by the exe and holds whatever
/// the stack held; here the stack block's 0), swapped by `005ee510` before
/// and after when `00401500` says so. Then `XNAM` and `TNAM` with the form
/// ids at +0x144 and +0x140 when set, `RAFD` (the 0x3C bytes at +0x44,
/// `005ee380` around it), `RAFB` (the 16-bit values of the array at +0x80,
/// from its element 0, when it has any), `RAPS` (the 0x18 bytes at
/// +0x124, `005ee580` around it), `ANAM` (the string at +0x11C with its
/// zero, when not empty), and closes the form.
pub fn bgs_ragdoll_save(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_91d0,
        crate::forms::components::tes_model_save(
            e,
            crate::word_as(base + 0x18),
            crate::word_as(SIG_MODL),
            crate::word_as(SIG_MODT)
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5910,
        crate::forms::tesform::add_chunk_word(e, crate::word_as(SIG_NVER), crate::word_as(1u32))
    );
    e.with_stack(0xe, |e, data| {
        for (i, array) in [0x80u32, 0xc0, 0xe4, 0x108].into_iter().enumerate() {
            let size = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, base + array))
                .into_ret()
                .u16();
            e.mem.set_u16(data.addr() + 2 * i as u32, size);
        }
        for (i, field) in [0x40u32, 0x90, 0xd0, 0xf4, 0x118].into_iter().enumerate() {
            let byte = e.mem.u8(base + field);
            e.mem.set_u8(data.addr() + 8 + i as u32, byte);
        }
        if typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        )
        .into_ret()
        .bool()
        {
            e.inline_helper().call(0x005e_e510, &args![data]);
        }
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5990,
            crate::forms::tesform::add_chunk_data(
                e,
                crate::word_as(SIG_DATA),
                crate::word_as(data),
                crate::word_as(0xeu32)
            )
        );
        if typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        )
        .into_ret()
        .bool()
        {
            e.inline_helper().call(0x005e_e510, &args![data]);
        }
    });
    for (field, chunk) in [(0x144, SIG_XNAM), (0x140, SIG_TNAM)] {
        let form = e.mem.u32(base + field);
        if form != 0 {
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
            typed_call!(
                crate::forms::FAMILY,
                0x0048_5910,
                crate::forms::tesform::add_chunk_word(e, crate::word_as(chunk), crate::word_as(id))
            );
        }
    }
    let feedback = base + 0x44;
    if typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    )
    .into_ret()
    .bool()
    {
        e.inline_helper().call(0x005e_e380, &args![feedback]);
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5990,
        crate::forms::tesform::add_chunk_data(
            e,
            crate::word_as(SIG_RAFD),
            crate::word_as(feedback),
            crate::word_as(0x3cu32)
        )
    );
    if typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    )
    .into_ret()
    .bool()
    {
        e.inline_helper().call(0x005e_e380, &args![feedback]);
    }
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, base + 0x80)) != 0 {
        let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, base + 0x80));
        let first = typed_call!(
            crate::forms::FAMILY,
            0x005e_eda0,
            crate::forms::unplaced_a_005::recipes_ragdoll::simple_array_elem_2(
                e,
                crate::word_as(base + 0x80),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5730,
            crate::forms::tesform::add_chunk_array_halves(
                e,
                crate::word_as(SIG_RAFB),
                crate::word_as(first),
                crate::word_as(count)
            )
        );
    }
    let pose = base + 0x124;
    if typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    )
    .into_ret()
    .bool()
    {
        e.inline_helper().call(0x005e_e580, &args![pose]);
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5990,
        crate::forms::tesform::add_chunk_data(
            e,
            crate::word_as(SIG_RAPS),
            crate::word_as(pose),
            crate::word_as(0x18u32)
        )
    );
    if typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    )
    .into_ret()
    .bool()
    {
        e.inline_helper().call(0x005e_e580, &args![pose]);
    }
    if typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, crate::word_as(base + 0x11c))
    )
    .into_ret()
    .u32()
        != 0
    {
        let length = typed_call!(
            crate::magic::FAMILY,
            0x0040_48e0,
            crate::magic::methods::effectitem_query_offset(e, crate::word_as(base + 0x11c))
        )
        .into_ret()
        .u32();
        let chars = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x11c));
        typed_call!(
            crate::forms::FAMILY,
            0x0048_56f0,
            crate::forms::tesform::add_chunk_array(
                e,
                crate::word_as(SIG_ANAM),
                crate::word_as(chars),
                crate::word_as(length.wrapping_add(1))
            )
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
        entry!(0x005e_e110, bgs_ragdoll_save(Ptr)),
        entry!(0x005e_e640, bgs_ragdoll_load(Ptr, Ptr) -> bool),
        entry!(0x005e_f1f0, fn_005ef1f0(Ptr, u32, u8)),
        entry!(0x005e_f3d0, fn_005ef3d0(Ptr, u32, u8)),
        entry!(0x005e_fb30, fn_005efb30(Ptr, u32, u32)),
        entry!(0x005e_fd40, fn_005efd40(Ptr, u32, u32)),
    ]
}
