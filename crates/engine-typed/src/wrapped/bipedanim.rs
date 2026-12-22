use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `BIPOBJECT` (Xbox PDB), 16 bytes: one biped slot.
    pub struct BipedObject: 0x10 {
        /// `pParent` (Xbox PDB): the form (`TESForm*`) filling the slot.
        0x00 pParent: Ptr,
        /// `pPart` (Xbox PDB): the model (`TESModel*`) of the part.
        0x04 pPart: Ptr,
        /// `pPartClone` (Xbox PDB): the loaded clone (`NiAVObject*`).
        0x08 pPartClone: Ptr,
        /// `bSkinned` (Xbox PDB).
        0x0C bSkinned: bool,
    }
}

layout! {
    /// `BipedAnim` (Xbox PDB), 0x2b4 bytes: the root node at +0, the five
    /// bones at +4 (8 bytes each, [`bone`]), the 20 slots at +0x2c (16 bytes
    /// each, [`object`]), the 20 buffered slots at +0x16c ([`buffered`]), the
    /// weapon offset and the requester.
    pub struct BipedAnim: 0x2b4 {
        /// `root` (Xbox PDB): the skeleton's `NiNode*`.
        0x000 root: Ptr,
        /// `m_fWeaponOffset` (Xbox PDB).
        0x2ac m_fWeaponOffset: f32,
        /// `m_pRequester` (Xbox PDB): the `TESObjectREFR*` (an actor) the
        /// parts are loaded for.
        0x2b0 m_pRequester: Ptr,
    }
}

pub(crate) const OBJECTS_OFFSET: u32 = 0x2c;
/// The slot of the weapon.
pub(crate) const WEAPON_SLOT: u32 = 5;

/// Slot `slot` of `this` (`BipedAnim::object[slot]`).
pub(crate) fn object(this: Ptr<BipedAnim>, slot: u32) -> Ptr<BipedObject> {
    Ptr::new(
        this.addr()
            .wrapping_add(OBJECTS_OFFSET.wrapping_add(slot.wrapping_mul(0x10))),
    )
}
/// The global holding the player character (`011dea3c`).
pub(crate) const PLAYER: u32 = 0x011d_ea3c;

/// The form type (`TESForm::cFormType`) `004ab400` and `004ab750` require
/// (a weapon form) and the one `LoadBipedParts` requires of the requester's
/// base form (an NPC).
const FORM_TYPE_WEAPON: u32 = 0x28;
/// The form id `004ab400` treats specially when choosing the weapon model.
const FORM_ID_SPECIAL_WEAPON: u32 = 0x0017_35d4;

/// `PlayerCharacter::GetBiped(first)`.
fn player_biped(e: &mut Engine, first: u8) -> u32 {
    let player = e.global::<u32>(PLAYER);
    typed_call!(
        crate::ai::FAMILY,
        0x0095_0b00,
        crate::ai::methods::player_character_get_biped(
            e,
            crate::word_as(player),
            crate::word_as(first)
        )
    )
    .into_ret()
    .u32()
}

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
