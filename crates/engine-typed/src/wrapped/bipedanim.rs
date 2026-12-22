use crate::cell_refs::biped_anim::object;
use crate::cell_refs::biped_anim::player_biped;
pub use crate::cell_refs::biped_anim::{BipedAnim, BipedObject};
use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The slot of the weapon.
pub(crate) const WEAPON_SLOT: u32 = 5;

/// The form type (`TESForm::cFormType`) `004ab400` and `004ab750` require
/// (a weapon form) and the one `LoadBipedParts` requires of the requester's
/// base form (an NPC).
const FORM_TYPE_WEAPON: u32 = 0x28;
/// The form id `004ab400` treats specially when choosing the weapon model.
const FORM_ID_SPECIAL_WEAPON: u32 = 0x0017_35d4;

// Typed from 004ab400
/// Puts a weapon and its model into the weapon slot. The player's own bipeds take the model from the equipped item.
pub fn fn_004ab400(e: &mut Engine, this: Ptr<BipedAnim>, form: Ptr, flags: u8) {
    if form.is_null() {
        return;
    }
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )
    .into_ret()
    .u32()
        != FORM_TYPE_WEAPON
    {
        return;
    }
    let weapon = object(this, WEAPON_SLOT);
    if form == e.get(weapon, BipedObject::pParent)
        && !e.get(weapon, BipedObject::pPartClone).is_null()
    {
        return;
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_aff0,
        crate::cell_refs::operations::bipedanim_invoke_objects_offset(
            e,
            crate::word_as(this),
            crate::word_as(WEAPON_SLOT),
            crate::word_as(1u8),
            crate::word_as(Ptr::<()>::NULL)
        )
    );
    let mut model = typed_call!(
        crate::forms::FAMILY,
        0x0052_2df0,
        crate::forms::impact_records::select_model_for_mods(
            e,
            crate::word_as(form),
            crate::word_as(flags),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .ptr::<()>();
    let on_player_biped = this.addr() == player_biped(e, 1) || this.addr() == player_biped(e, 0);
    if on_player_biped {
        let mut anims = typed_call!(
            crate::ai::FAMILY,
            0x008d_8b00,
            crate::ai::fields::middle_high_process_get_head_anims(e, crate::word_as(form))
        )
        .into_ret()
        .ptr::<()>();
        if flags != 0
            && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
                != FORM_ID_SPECIAL_WEAPON
        {
            let chosen = typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_b500,
                crate::cell_refs::biped_anim::fn_004ab500(
                    e,
                    crate::word_as(form),
                    crate::word_as(flags)
                )
            )
            .into_ret()
            .u32();
            if chosen != 0 {
                anims = Ptr::new(chosen);
            }
        }
        if !anims.is_null() {
            model = anims.byte_add(0x30);
        }
    }
    e.set(weapon, BipedObject::pParent, form);
    e.set(weapon, BipedObject::pPart, model);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x004a_b400, fn_004ab400(Ptr<BipedAnim>, Ptr, u8))]
}
