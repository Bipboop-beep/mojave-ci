use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `TrespassPackage` (Xbox PDB), 0xAC bytes on the Xbox, 0x9C on the PC
    /// (its fields 0x10 lower, after the PC `TESPackage`).
    pub struct TrespassPackage: 0x9C {
        /// Virtual function table pointer.
        0x00 vfptr: u32,
        /// `fwarningtimer` (Xbox PDB).
        0x80 fwarningtimer: f32,
        /// `iwarning` (Xbox PDB).
        0x84 iwarning: i32,
        /// `pOwner` (Xbox PDB): `TESForm*`.
        0x88 pOwner: Ptr,
        /// `pObjectOwned` (Xbox PDB): `TESForm*`.
        0x8C pObjectOwned: Ptr,
        /// `iCrimeNumber` (Xbox PDB).
        0x90 iCrimeNumber: i32,
        /// `iwarninglevel` (Xbox PDB).
        0x94 iwarninglevel: i32,
        /// `iNumberActors` (Xbox PDB).
        0x98 iNumberActors: i32,
    }
}

/// The save/load game object and its version byte `(object)`.
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const SAVE_VERSION: u32 = 0x008d_f040;
/// `TESPackage`'s form-style save `(this)`, load `(this)` and form id
/// resolution `(this)`.
const TES_PACKAGE_FORM_SAVE: u32 = 0x0067_9120;
const TES_PACKAGE_FORM_LOAD: u32 = 0x0067_9340;
/// `TESForm::SaveGameDataOLD`, `LoadGameDataOLD`, `SaveNumericID`,
/// `LoadNumericID` (Xbox PDB) `(this, data, size)`.
const SAVE_DATA_OLD: u32 = 0x0048_4ce0;
const LOAD_DATA_OLD: u32 = 0x0048_4d00;
const SAVE_NUMERIC_ID: u32 = 0x0048_4d20;
const LOAD_NUMERIC_ID: u32 = 0x0048_4d40;

/// The fields the saves write as raw words, in order (the last two only
/// from save version 0x6C on in the form-style save).
const SAVED_WORDS: [u32; 5] = [0x80, 0x84, 0x90, 0x94, 0x98];

fn save_version(e: &mut Engine) -> u8 {
    let save_load_game: u32 = e.global(SAVE_LOAD_GAME);
    typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load_game))
    )
    .into_ret()
    .u8()
}

// Typed from 009f9570
/// Vtable slot 0x150: `TESPackage`'s form-style save (`00679120`), then
/// the timer, warning count and crime number (and from save version 0x6C on
/// the warning level and number of actors) through
/// `TESForm::SaveGameDataOLD`, then the owner's and the owned object's form
/// ids (0 for none) through `TESForm::SaveNumericID`.
pub fn fn_009f9570(e: &mut Engine, this: Ptr<TrespassPackage>) {
    typed_call!(
        crate::forms::FAMILY,
        0x0067_9120,
        crate::forms::package_save::save_old(e, crate::word_as(this))
    );
    for offset in &SAVED_WORDS[..3] {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4ce0,
            crate::forms::tesform::save_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(this.addr() + offset),
                crate::word_as(4u32)
            )
        );
    }
    if save_version(e) >= 0x6c {
        for offset in &SAVED_WORDS[3..] {
            typed_call!(
                crate::forms::FAMILY,
                0x0048_4ce0,
                crate::forms::tesform::save_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(this.addr() + offset),
                    crate::word_as(4u32)
                )
            );
        }
    }
    e.with_stack(8, |e, locals| {
        // `[EBP-4]`: the owner's id, `[EBP-8]`: the owned object's id.
        let owner_id = locals.addr() + 4;
        let object_id = locals.addr();
        let owner = e.get(this, TrespassPackage::pOwner);
        let id = if owner.is_null() {
            0
        } else {
            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner))
        };
        e.mem.set_u32(owner_id, id);
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4d20,
            crate::forms::tesform::save_numeric_id(
                e,
                crate::word_as(this),
                crate::word_as(owner_id),
                crate::word_as(4u32)
            )
        );
        let object_owned = e.get(this, TrespassPackage::pObjectOwned);
        let id = if object_owned.is_null() {
            0
        } else {
            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, object_owned))
        };
        e.mem.set_u32(object_id, id);
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4d20,
            crate::forms::tesform::save_numeric_id(
                e,
                crate::word_as(this),
                crate::word_as(object_id),
                crate::word_as(4u32)
            )
        );
    });
}

// Typed from 009f9660
/// Vtable slot 0x154: the load matching `009f9570`: `TESPackage`'s
/// form-style load (`00679340`), the words through
/// `TESForm::LoadGameDataOLD` (the last two from save version 0x6C on),
/// then the two form ids through `TESForm::LoadNumericID` into `pOwner` and
/// `pObjectOwned` (resolved by slot 0x158).
pub fn fn_009f9660(e: &mut Engine, this: Ptr<TrespassPackage>) {
    typed_call!(
        crate::forms::FAMILY,
        0x0067_9340,
        crate::forms::package_save::load_old(e, crate::word_as(this))
    );
    for offset in &SAVED_WORDS[..3] {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4d00,
            crate::forms::tesform::load_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(this.addr() + offset),
                crate::word_as(4u32)
            )
        );
    }
    if save_version(e) >= 0x6c {
        for offset in &SAVED_WORDS[3..] {
            typed_call!(
                crate::forms::FAMILY,
                0x0048_4d00,
                crate::forms::tesform::load_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(this.addr() + offset),
                    crate::word_as(4u32)
                )
            );
        }
    }
    e.with_stack(8, |e, locals| {
        let owner_id = locals.addr() + 4;
        let object_id = locals.addr();
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4d40,
            crate::forms::tesform::load_numeric_id(
                e,
                crate::word_as(this),
                crate::word_as(owner_id),
                crate::word_as(4u32)
            )
        );
        let id = e.mem.u32(owner_id);
        e.set(this, TrespassPackage::pOwner, Ptr::new(id));
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4d40,
            crate::forms::tesform::load_numeric_id(
                e,
                crate::word_as(this),
                crate::word_as(object_id),
                crate::word_as(4u32)
            )
        );
        let id = e.mem.u32(object_id);
        e.set(this, TrespassPackage::pObjectOwned, Ptr::new(id));
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x009f_9570, fn_009f9570(Ptr<TrespassPackage>)),
        entry!(0x009f_9660, fn_009f9660(Ptr<TrespassPackage>)),
    ]
}
