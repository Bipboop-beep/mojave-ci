use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `MapMarkerData` (Xbox PDB), 0x14 bytes (the PC offsets agree).
    pub struct MapMarkerData: 0x14 {
        /// `cFlags` (Xbox PDB): bit 0 visible, bit 1 travel location, bit 2
        /// hidden (the Xbox PDB names of the getters and setters).
        0x0C cFlags: u8,
        /// `cOriginalFlags` (Xbox PDB).
        0x0D cOriginalFlags: u8,
        /// `sType` (Xbox PDB).
        0x0E sType: u16,
        /// `pReputation` (Xbox PDB): `TESReputation*`.
        0x10 pReputation: u32,
    }
}

/// `TESFile::GetTESChunk` (Xbox PDB, `004726b0`).
const GET_TES_CHUNK: u32 = 0x0047_26b0;
/// Moves to the next chunk (`004726f0`, `bool`).
const NEXT_CHUNK: u32 = 0x0047_26f0;
/// `TESFile::GetChunkData_ov3` (Xbox PDB, `00472890`): buffer and size.
const GET_CHUNK_DATA_SIZED: u32 = 0x0047_2890;
/// `TESFile::GetChunkData_ov2` (Xbox PDB, `00472840`).
const GET_CHUNK_DATA_OV2: u32 = 0x0047_2840;
/// `TESFile::GetChunkData` (Xbox PDB, `004727f0`): one word.
const GET_CHUNK_DATA: u32 = 0x0047_27f0;
/// The file's current chunk offset (`004724c0`).
const CHUNK_OFFSET: u32 = 0x0047_24c0;
/// `TESFile::SetOffsetChunk` (Xbox PDB, `004724f0`, `RET 4`).
const SET_OFFSET_CHUNK: u32 = 0x0047_24f0;
/// Loads a `TESFullName` from the file's `FULL` chunk (`00487050`, cdecl).
const FULL_NAME_LOAD: u32 = 0x0048_7050;

/// Chunk signatures, as the words the exe compares.
const SIG_XMRK: u32 = 0x4b52_4d58;
const SIG_FNAM: u32 = 0x4d41_4e46;
const SIG_FULL: u32 = 0x4c4c_5546;
const SIG_TNAM: u32 = 0x4d41_4e54;
const SIG_WMI1: u32 = 0x3149_4d57;

// Typed from 00438ca0
/// `MapMarkerData::Load` (Xbox PDB): reads a map marker from `file` in a
/// fixed order: `XMRK`, an optional `FNAM` (one byte into `cFlags`, copied
/// to `cOriginalFlags`), `FULL` (the name, `00487050`), `TNAM` (`sType`,
/// `TESFile::GetChunkData_ov2`), then an optional `WMI1` (a reputation
/// word, stored only when not 0); without `WMI1` the file goes back to the
/// chunk offset taken after `TNAM` (`TESFile::SetOffsetChunk`). False for
/// no file, a missing required chunk or a missing next chunk; true at the
/// end.
pub fn map_marker_data_load(e: &mut Engine, this: Ptr<MapMarkerData>, file: Ptr) -> bool {
    if file.is_null() {
        return false;
    }
    let chunk = |e: &mut Engine| {
        typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        )
        .into_ret()
        .u32()
    };
    let next = |e: &mut Engine| {
        typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        )
        .into_ret()
        .bool()
    };
    if chunk(e) != SIG_XMRK || !next(e) {
        return false;
    }
    if chunk(e) == SIG_FNAM {
        typed_call!(
            crate::forms::FAMILY,
            0x0047_2890,
            crate::forms::plugin_loading::read_sized_chunk(
                e,
                crate::word_as(file),
                crate::word_as(this.byte_add(0xc)),
                crate::word_as(1u32)
            )
        );
        let flags = e.get(this, MapMarkerData::cFlags);
        e.set(this, MapMarkerData::cOriginalFlags, flags);
        if !next(e) {
            return false;
        }
    }
    if chunk(e) != SIG_FULL {
        return false;
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_7050,
        crate::forms::form_components::load_full_name(
            e,
            crate::word_as(this),
            crate::word_as(file)
        )
    );
    if !next(e) || chunk(e) != SIG_TNAM {
        return false;
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0047_2840,
        crate::forms::operations::tes_file_get_chunk_data_ov2(
            e,
            crate::word_as(file),
            crate::word_as(this.byte_add(0xe))
        )
    );
    let offset = typed_call!(
        crate::forms::FAMILY,
        0x0047_24c0,
        crate::forms::methods::tesfile_query_form_header_size(e, crate::word_as(file))
    )
    .into_ret()
    .u32();
    if !next(e) {
        return false;
    }
    if chunk(e) == SIG_WMI1 {
        e.with_stack(4, |e, reputation_at| {
            e.mem.set_u32(reputation_at.addr(), 0);
            typed_call!(
                crate::forms::FAMILY,
                0x0047_27f0,
                crate::forms::operations::tes_file_get_chunk_data(
                    e,
                    crate::word_as(file),
                    crate::word_as(reputation_at)
                )
            );
            let reputation = e.mem.u32(reputation_at.addr());
            if reputation != 0 {
                e.set(this, MapMarkerData::pReputation, reputation);
            }
        });
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x0047_24f0,
            crate::forms::plugin_loading::set_offset_chunk(
                e,
                crate::word_as(file),
                crate::word_as(offset)
            )
        );
    }
    true
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0043_8ca0,
        map_marker_data_load(Ptr<MapMarkerData>, Ptr) -> bool
    )]
}
