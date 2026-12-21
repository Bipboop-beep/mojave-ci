use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `BGSListForm` (Xbox PDB, 0x34 bytes there): 0x24 bytes on PC
    /// (`CreateFormOfType` allocates that much), `TESForm` being 0x18.
    pub struct BGSListForm: 0x24 {
        /// `ListOfForms` (Xbox PDB): `BSSimpleList<TESForm *>`.
        0x18 ListOfForms: Inline<engine_core::types::BSSimpleList>,
        /// `iScriptAddedFormCount` (Xbox PDB).
        0x20 iScriptAddedFormCount: u32,
    }
}

/// The list at `this + 0x18` (`00500940`, plain `RET`).
const LIST_OF_FORMS: u32 = 0x0050_0940;
/// Appends the item a pointer points at to a list (`00905820`, `RET 4`).
const LIST_ADD_TAIL: u32 = 0x0090_5820;
/// Tests form flag 0x8 (`004013e0`: `iFormFlags & 8`).
const FORM_FLAG_8_SET: u32 = 0x0040_13e0;
/// Sets (`true`) or clears form flag 0x8 (`00484ab0`, `RET 4`).
const SET_FORM_FLAG_8: u32 = 0x0048_4ab0;
/// `TESForm::LoadForm` (Xbox PDB, `00485110`).
const LOAD_FORM: u32 = 0x0048_5110;
/// `TESFile::GetTESChunk` (Xbox PDB, `004726b0`).
const GET_TES_CHUNK: u32 = 0x0047_26b0;
/// The size of the current chunk (`00401660`).
const CHUNK_SIZE: u32 = 0x0040_1660;
/// `TESFile::GetChunkData_ov3` (Xbox PDB, `00472890`): buffer and size.
const GET_CHUNK_DATA_SIZED: u32 = 0x0047_2890;
/// `TESFile::GetChunkData` (Xbox PDB, `004727f0`): one word.
const GET_CHUNK_DATA: u32 = 0x0047_27f0;
/// Moves to the next chunk (`004726f0`, `bool`).
const NEXT_CHUNK: u32 = 0x0047_26f0;
/// "MASTERFILE: Unable to find form (%08X) on list form %s (%08X)."
const MISSING_FORM_MESSAGE: u32 = 0x0103_35ec;

/// Chunk signatures, as the words the exe compares.
const SIG_EDID: u32 = 0x4449_4445;
const SIG_OBND: u32 = 0x444e_424f;
const SIG_LNAM: u32 = 0x4d41_4e4c;

/// The list of a list form (`00500940`), for this file's own forms and for
/// forms it got from a cast.
fn list_of_forms(e: &mut Engine, form: u32) -> u32 {
    typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(form))
    )
    .into_ret()
    .u32()
}

fn node_is_empty(e: &mut Engine, node: u32) -> bool {
    typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
}

/// The item (a `TESForm *`) of a node, read through its address.
fn node_item(e: &mut Engine, node: u32) -> u32 {
    let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(at)
}

fn node_next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

// Typed from 0058fd40
/// Loads the form from `file`: `TESForm::LoadForm` (Xbox PDB, `00485110`),
/// clears form flag 0x8 (`00484ab0`), then reads every chunk: `EDID` (into
/// a stack buffer of the chunk's size, read with at most 0x200 bytes,
/// given to vtable slot 0x134), `OBND` (vtable slot 0xE0 with the file)
/// and `LNAM` (a form id, appended to the list as it is; `InitItem`
/// resolves it). Returns true.
pub fn fn_0058fd40(e: &mut Engine, this: Ptr<BGSListForm>, file: Ptr) -> bool {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5110,
        crate::forms::tesform::load_form(e, crate::word_as(this), crate::word_as(file))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), crate::word_as(false))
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
            SIG_EDID => {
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
                    e.vcall(this.addr(), 0x134, &args![buffer]);
                });
            }
            SIG_OBND => {
                e.vcall(this.addr(), 0xe0, &args![file]);
            }
            SIG_LNAM => {
                e.with_stack(8, |e, locals| {
                    let id_at = locals;
                    let copy_at = locals.byte_add(4);
                    e.mem.set_u32(id_at.addr(), 0);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_27f0,
                        crate::forms::operations::tes_file_get_chunk_data(
                            e,
                            crate::word_as(file),
                            crate::word_as(id_at)
                        )
                    );
                    let id = e.mem.u32(id_at.addr());
                    e.mem.set_u32(copy_at.addr(), id);
                    let list = list_of_forms(e, this.addr());
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5820,
                        crate::ai::actor_state::highprocess_update_operator_new(
                            e,
                            crate::word_as(list),
                            crate::word_as(copy_at)
                        )
                    );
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

// Typed from 0058fe50
/// `BGSListForm::InitItem` (Xbox PDB): unless form flag 0x8 is set
/// (`004013e0`), resolves every item of the list, which `Load` left as a
/// form id: the id gets the compile index of the form's file
/// (`TESForm::AddCompileIndex`, `00485d50`, with `TESForm::GetFile(-1)`,
/// `00484e60`) and is looked up (`004839c0`). A found form replaces the
/// item (`00726c60`, with the address of the found form). A missing one is
/// reported ("MASTERFILE: Unable to find form (%08X) on list form %s
/// (%08X).", `005b5e40`, with the id, vtable slot 0x130's answer and the
/// form id) and its node removed: after an earlier node through `00905330`
/// on that earlier node (with the address of a stack copy of the id), the
/// walk going on from the earlier node's next; for the first node through
/// `0063f7b0` on the node itself, which is then walked again. Finally form
/// flag 0x8 is set (`00484ab0`).
pub fn bgs_list_form_init_item(e: &mut Engine, this: Ptr<BGSListForm>) {
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let mut node = list_of_forms(e, this.addr());
    let mut previous = 0u32;
    e.with_stack(12, |e, locals| {
        let id_at = locals;
        let form_at = locals.byte_add(4);
        let copy_at = locals.byte_add(8);
        while node != 0 && !node_is_empty(e, node) {
            let item = node_item(e, node);
            e.mem.set_u32(id_at.addr(), item);
            let file = typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(u32::MAX))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(
                    e,
                    crate::word_as(id_at),
                    crate::word_as(file)
                )
            );
            let id = e.mem.u32(id_at.addr());
            let form = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            )
            .into_ret()
            .u32();
            e.mem.set_u32(form_at.addr(), form);
            if form != 0 {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0072_6c60,
                    crate::interface::small_units::fn_00726c60(
                        e,
                        crate::word_as(node),
                        crate::word_as(form_at)
                    )
                );
                previous = node;
                node = node_next(e, node);
            } else {
                let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
                let name = e.vcall(this.addr(), 0x130, &args![]).u32();
                let id = e.mem.u32(id_at.addr());
                e.call(0x005b_5e40, &args![MISSING_FORM_MESSAGE, id, name, form_id]);
                if previous != 0 {
                    let id = e.mem.u32(id_at.addr());
                    e.mem.set_u32(copy_at.addr(), id);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5330,
                        crate::ai::combat_behavior::remove_list_item_by_pointer(
                            e,
                            crate::word_as(previous),
                            crate::word_as(copy_at)
                        )
                    );
                    node = node_next(e, previous);
                } else {
                    typed_call!(
                        crate::sky::FAMILY,
                        0x0063_f7b0,
                        crate::sky::runs::pop_first_node(e, crate::word_as(node))
                    );
                }
            }
        }
    });
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), crate::word_as(true))
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0058_fd40, fn_0058fd40(Ptr<BGSListForm>, Ptr) -> bool),
        entry!(0x0058_fe50, bgs_list_form_init_item(Ptr<BGSListForm>)),
    ]
}
