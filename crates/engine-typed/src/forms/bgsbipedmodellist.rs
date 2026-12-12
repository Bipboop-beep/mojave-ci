//! The biped model list unit of `fallout shared` (batch forms-002): `BGSBipedModelList`'s
//! `InitItem`, `GetFormAsBipedModelList`, save, copy and compare, each as the exe does it.
//!
//! `BGSBipedModelList` is 8 bytes: a `BaseFormComponent` and the list form at +4 (a form id until
//! `InitItem`).
//!
//! **Native.** The field reads and writes are done in place, and the calls this batch holds are
//! `typed_call!`s. The addresses outside it stay calls by address, exactly as the translation
//! makes them: `TESForm::GetFile`/`AddCompileIndex`, the form lookup and cast, the name length,
//! the logger, the list head (`00500940`), the biped model getters (`00480db0`, `00480d50`), the
//! form type byte (`00401170`), the chunk writer and the word setter (`006ecd40`).
//!
//! Threads: [`Threads::Both`](engine_core::typed::Threads): the loading threads run these too;
//! no float is computed here.

use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `00474cb0` (`ECX` = form): the length of the name from the form's virtual slot `0x130`, or 0.
const FORM_NAME_LENGTH: u32 = 0x0047_4cb0;
/// `005b5e40` (`cdecl` format, ...): the log print.
const PRINT: u32 = 0x005b_5e40;
/// The form's name virtual slot, as `00474cb0` reads it.
const NAME_SLOT: u32 = 0x130;
/// `TESBipedModelForm::GetFormAsBipedModel` (Xbox PDB name of `00480db0`; `cdecl`, a form): the
/// form's biped model component, or 0.
const GET_FORM_AS_BIPED_MODEL: u32 = 0x0048_0db0;
/// `00480d50` (`ECX` = biped model component, a byte): sets bit 0x10 of the byte at +8 when the
/// argument is non-zero, clears it otherwise.
const SET_FLAG_10: u32 = 0x0048_0d50;

/// The `TESForm` type descriptor (`.?AVTESForm@@`).
const TYPE_TES_FORM: u32 = 0x0118_3028;
/// The `BGSListForm` type descriptor (`.?AVBGSListForm@@`).
const TYPE_BGS_LIST_FORM: u32 = 0x0118_63d4;

/// `"MASTERFILE: Unable to find biped model list (%08X) for unknown owner."`
const MESSAGE_UNKNOWN_OWNER: u32 = 0x0101_a558;
/// `"MASTERFILE: Unable to find biped model list (%08X) for owner object (%08X)."`
const MESSAGE_OWNER_ID: u32 = 0x0101_a5a0;
/// `"MASTERFILE: Unable to find biped model list (%08X) for owner object \"%s\"."`
const MESSAGE_OWNER_NAME: u32 = 0x0101_a5f0;
/// `"MASTERFILE: Form '%s' (%08X) in form list '%s' (%08X) is not a biped model. BipedModelList
/// on '%s' (%08X) will be cleared."`
const MESSAGE_NOT_A_BIPED_MODEL: u32 = 0x0101_a4d8;

/// The list form at +4 of a `BGSBipedModelList`.
const LIST: u32 = 0x04;

/// The chunk signature `BIPL` (`0x4c504942`).
const CHUNK_BIPL: u32 = 0x4c50_4942;
/// The `BaseFormComponent` and `BGSBipedModelList` type descriptors (`01183040`, `011868b0`).
const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
const TYPE_BGS_BIPED_MODEL_LIST: u32 = 0x0118_68b0;
/// `006ecd40` (`ECX` = object, `RET 4`): stores its argument at +4 (the engine map names it
/// `CombatProcedureAttackMelee::Initialize`, a folded body).
const SET_WORD_4: u32 = 0x006e_cd40;

/// `__RTDynamicCast` of `other` from `BaseFormComponent` to `BGSBipedModelList`.
fn cast_to_biped_model_list(e: &mut Engine, other: Ptr) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_BASE_FORM_COMPONENT),
            crate::word_as(TYPE_BGS_BIPED_MODEL_LIST),
            0u32
        )
    )
}

// Typed from 00474da0
pub fn bgs_biped_model_list_init_item(e: &mut Engine, this: Ptr, owner: Ptr) {
    let loaded = e.mem.u32(this.addr() + LIST);
    if loaded == 0 {
        return;
    }
    let file = if owner.is_null() {
        0
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(
                e,
                crate::word_as(owner),
                crate::word_as(0xffff_ffffu32)
            )
        )
    };
    let adjusted = e.with_stack(4, |e, id| {
        e.mem.set_u32(id.addr(), loaded);
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(e, crate::word_as(id), crate::word_as(file))
        );
        e.mem.u32(id.addr())
    });
    let form = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(adjusted))
    );
    let list = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_BGS_LIST_FORM),
            0u32
        )
    );
    e.mem.set_u32(this.addr() + LIST, list);
    if list == 0 {
        if owner.is_null() {
            e.call(PRINT, &args![MESSAGE_UNKNOWN_OWNER, adjusted]);
        } else if e.call(FORM_NAME_LENGTH, &args![owner]).u32() != 0 {
            let name = e.vcall(owner.addr(), NAME_SLOT, &[]).u32();
            e.call(PRINT, &args![MESSAGE_OWNER_NAME, adjusted, name]);
        } else {
            let owner_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
            e.call(PRINT, &args![MESSAGE_OWNER_ID, adjusted, owner_id]);
        }
        return;
    }
    let mut node = typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(list))
    );
    while node != 0 {
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            return;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        let biped_model = e.call(GET_FORM_AS_BIPED_MODEL, &args![item]).u32();
        if biped_model == 0 {
            let owner_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
            let owner_name = e.vcall(owner.addr(), NAME_SLOT, &[]).u32();
            let list_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, list));
            let list_name = e.vcall(list, NAME_SLOT, &[]).u32();
            let item_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item));
            let item_name = e.vcall(item, NAME_SLOT, &[]).u32();
            e.call(
                PRINT,
                &args![
                    MESSAGE_NOT_A_BIPED_MODEL,
                    item_name,
                    item_id,
                    list_name,
                    list_id,
                    owner_name,
                    owner_id
                ],
            );
            e.mem.set_u32(this.addr() + LIST, 0);
            return;
        }
        e.call(SET_FLAG_10, &args![biped_model, 1u32]);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 00475020
pub fn bgs_biped_model_list_get_form_as_biped_model_list(e: &mut Engine, form: Ptr) -> Ptr {
    let mut result = 0;
    if !form.is_null() {
        let part_at = |offset: u32| {
            if form.is_null() {
                0
            } else {
                form.addr().wrapping_add(offset)
            }
        };
        match u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
        )) {
            0x18 => result = part_at(0x164),
            0x28 => result = part_at(0xe0),
            _ => {}
        }
    }
    Ptr::new(result)
}

// Typed from 00474d60
pub fn bgs_biped_model_list_save(e: &mut Engine, this: Ptr) {
    let list = e.mem.u32(this.addr() + LIST);
    if list == 0 {
        return;
    }
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, list));
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5910,
        crate::forms::tesform::add_chunk_word(e, crate::word_as(CHUNK_BIPL), crate::word_as(id))
    );
}

// Typed from 00474f70
pub fn bgs_biped_model_list_copy_component(e: &mut Engine, this: Ptr, other: Ptr) {
    let cast = cast_to_biped_model_list(e, other);
    if cast == 0 {
        return;
    }
    let list = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cast));
    e.call(SET_WORD_4, &args![this, list]);
}

// Typed from 00474fc0
pub fn bgs_biped_model_list_compare_component(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let cast = cast_to_biped_model_list(e, other);
    if cast == 0 {
        return true;
    }
    let theirs = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cast));
    let ours = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
    theirs != ours
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0047_5020,
            bgs_biped_model_list_get_form_as_biped_model_list(Ptr) -> Ptr
        ),
        entry!(0x00474da0, bgs_biped_model_list_init_item(Ptr, Ptr)),
        entry!(0x0047_4d60, bgs_biped_model_list_save(Ptr)),
        entry!(0x0047_4f70, bgs_biped_model_list_copy_component(Ptr, Ptr)),
        entry!(
            0x0047_4fc0,
            bgs_biped_model_list_compare_component(Ptr, Ptr) -> bool
        ),
    ]
}
