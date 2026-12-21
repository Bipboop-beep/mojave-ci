use engine_core::prelude::*;
use engine_core::types::{BSSimpleList, BSStringT};
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `BGSQuestObjective` (Xbox PDB), 0x24 bytes; the PC code uses the same
    /// offsets (vtable `01047088`, whose RTTI names `BGSQuestObjective`).
    pub struct BGSQuestObjective: 0x24 {
        /// `iIndex` (Xbox PDB): the objective number (`QOBJ`).
        0x04 iIndex: u32,
        /// `cDisplayText` (Xbox PDB): `BSStringT<char>` (`NNAM`).
        0x08 cDisplayText: Inline<BSStringT>,
        /// `pOwnerQuest` (Xbox PDB): `TESQuest*`.
        0x10 pOwnerQuest: u32,
        /// `ListTargets` (Xbox PDB): `BSSimpleList<TESQuestTarget *>`.
        0x14 ListTargets: Inline<BSSimpleList>,
        /// `bInitialized` (Xbox PDB).
        0x1C bInitialized: u8,
        /// `eState` (Xbox PDB): `QUEST_OBJECTIVE_STATE`.
        0x20 eState: u32,
    }
}

/// The chunk tags: `QOBJ` (the index) and `NNAM` (the display text).
const CHUNK_QOBJ: u32 = 0x4a42_4f51;
const CHUNK_NNAM: u32 = 0x4d41_4e4e;
/// `007d6bb0` (`ECX` = object): `this + 0x14`, the target list.
const TARGET_LIST: u32 = 0x007d_6bb0;
/// `TESFile::GetTESChunk` (`004726b0`, `ECX` = file): the current chunk's
/// tag, 0 at the end.
const GET_TES_CHUNK: u32 = 0x0047_26b0;
/// `TESFile::GetChunkData` (`004727f0`, `ECX` = file, one stack word: the
/// destination of a 4-byte value).
const GET_CHUNK_WORD: u32 = 0x0047_27f0;
/// `00401660` (`ECX` = file): the word at `file + 0x25c`, which this loader
/// uses as the current chunk's data size.
const CHUNK_SIZE: u32 = 0x0040_1660;
/// `TESFile::GetChunkData_ov3` (`00472890`, `ECX` = file; destination,
/// size; `RET 8`). Called here with size 0.
const GET_CHUNK_DATA: u32 = 0x0047_2890;
/// `004726f0` (`ECX` = file): moves to the next chunk; false at the end.
const NEXT_CHUNK: u32 = 0x0047_26f0;

// Typed from 005ec370
/// `BGSQuestObjective::Load` (Xbox PDB; `ECX`, one stack word: the file,
/// `RET 4`): reads chunks until the file has none left. `QOBJ` reads the
/// index into `iIndex` (`004727f0`) and goes on to the next chunk; `NNAM`
/// ends the loop after setting the display text (`005ec440`): with a
/// nonzero data size (`00401660`) the data is read (`00472890`, size
/// argument 0) into a stack buffer of that size (`_alloca_probe_16`) and
/// that buffer is the text, otherwise the text is null. Any other chunk is
/// skipped. The loop also ends when `004726f0` answers false.
///
/// The alloca block is a fresh block of the data size (the exe's is
/// 16-byte aligned on its stack; the block's contents are what
/// `00472890` writes).
pub fn bgs_quest_objective_load(e: &mut Engine, this: Ptr<BGSQuestObjective>, file: Ptr) {
    loop {
        let tag = typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        )
        .into_ret()
        .u32();
        if tag == 0 {
            return;
        }
        if tag == CHUNK_QOBJ {
            // The address of `iIndex` (+4).
            let index = this.byte_add(4);
            typed_call!(
                crate::forms::FAMILY,
                0x0047_27f0,
                crate::forms::operations::tes_file_get_chunk_data(
                    e,
                    crate::word_as(file),
                    crate::word_as(index)
                )
            );
        } else if tag == CHUNK_NNAM {
            if typed_call!(
                crate::forms::FAMILY,
                0x0040_1660,
                crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
            )
            .into_ret()
            .u32()
                != 0
            {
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
                        crate::forms::FAMILY,
                        0x005e_c440,
                        crate::forms::lifecycle::bgsquestobjective_call_member_string_set(
                            e,
                            crate::word_as(this),
                            crate::word_as(buffer.addr())
                        )
                    );
                });
            } else {
                typed_call!(
                    crate::forms::FAMILY,
                    0x005e_c440,
                    crate::forms::lifecycle::bgsquestobjective_call_member_string_set(
                        e,
                        crate::word_as(this),
                        crate::word_as(0u32)
                    )
                );
            }
            return;
        }
        if !typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        )
        .into_ret()
        .bool()
        {
            return;
        }
    }
}
/// `005ec4d0` (`thiscall`, `RET 4`): run with 1 on each target.
const TARGET_DELETE: u32 = 0x005e_c4d0;
/// `0063f7b0` (`thiscall`, no stack word): run on the list after each target.
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;

// Typed from 005ec460
/// Unnamed in the engine map (unit `bgsquestobjective.cpp`, `thiscall`, no stack word):
/// empties the objective's target list (`007d6bb0`): while the list is not null and its node
/// is not the end (`008256d0`), the target in the node (`006815c0`) is deleted
/// (`005ec4d0(1)`, skipped for null) and `0063f7b0` runs on the list.
pub fn fn_005ec460(e: &mut Engine, this: Ptr<BGSQuestObjective>) {
    let list = typed_call!(
        crate::scene::FAMILY,
        0x007d_6bb0,
        crate::scene::frame::member_at_14(e, crate::word_as(this))
    )
    .addr();
    while list != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let target = e.mem.u32(slot);
        if target != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x005e_c4d0,
                crate::forms::methods::destruct_6(e, crate::word_as(target), crate::word_as(1u32))
            );
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x005e_c370,
            bgs_quest_objective_load(Ptr<BGSQuestObjective>, Ptr)
        ),
        entry!(0x005e_c460, fn_005ec460(Ptr<BGSQuestObjective>)),
    ]
}
