use engine_core::prelude::*;
use engine_core::x87::{fistp_chop, x87_step};

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `TESObjectWEAP` (Xbox PDB) on PC: 0x388 bytes (0x398 on the Xbox).
    pub struct TesObjectWeap: 0x388 {
        /// `TESForm::iFormFlags` (Xbox PDB).
        0x08 iFormFlags: u32,
        /// `TESForm::iFormID` (Xbox PDB).
        0x0C iFormID: u32,
        /// `BGSAmmoForm::pFormAmmo` (Xbox PDB).
        0xA8 pFormAmmo: Ptr,
        /// `data` (Xbox PDB).
        0xF4 data: Inline<ObjWeap>,
        /// `criticalData` (Xbox PDB).
        0x1C0 criticalData: Inline<ObjWeapCritical>,
        /// `pScopeEffect` (Xbox PDB): a `TESEffectShader`.
        0x218 pScopeEffect: Ptr,
        /// `pAttackSound` (Xbox PDB): a `TESSound`.
        0x21C pAttackSound: Ptr,
        /// `pAttackSound2` (Xbox PDB).
        0x220 pAttackSound2: Ptr,
        /// `pAttackSound2D` (Xbox PDB).
        0x224 pAttackSound2D: Ptr,
        /// `pAttackLoop` (Xbox PDB).
        0x228 pAttackLoop: Ptr,
        /// `pAttackFailSound` (Xbox PDB).
        0x22C pAttackFailSound: Ptr,
        /// `pMeleeBlockSound` (Xbox PDB).
        0x230 pMeleeBlockSound: Ptr,
        /// `pIdleSound` (Xbox PDB).
        0x234 pIdleSound: Ptr,
        /// `pEquipSound` (Xbox PDB).
        0x238 pEquipSound: Ptr,
        /// `pUnEquipSound` (Xbox PDB).
        0x23C pUnEquipSound: Ptr,
        /// `pModSilencedSound` (Xbox PDB).
        0x240 pModSilencedSound: Ptr,
        /// `pModSilencedSound2` (Xbox PDB).
        0x244 pModSilencedSound2: Ptr,
        /// `pModSilencedSound2D` (Xbox PDB).
        0x248 pModSilencedSound2D: Ptr,
        /// `pImpactDataSet` (Xbox PDB): a `BGSImpactDataSet`.
        0x24C pImpactDataSet: Ptr,
        /// `p1stPersonObject` (Xbox PDB): a `TESObjectSTAT`.
        0x250 p1stPersonObject: Ptr,
        /// `p1stPersonMod1Object` (Xbox PDB).
        0x254 p1stPersonMod1Object: Ptr,
        /// `p1stPersonMod2Object` (Xbox PDB).
        0x258 p1stPersonMod2Object: Ptr,
        /// `p1stPersonMod3Object` (Xbox PDB).
        0x25C p1stPersonMod3Object: Ptr,
        /// `p1stPersonMod12Object` (Xbox PDB).
        0x260 p1stPersonMod12Object: Ptr,
        /// `p1stPersonMod23Object` (Xbox PDB).
        0x264 p1stPersonMod23Object: Ptr,
        /// `p1stPersonMod13Object` (Xbox PDB).
        0x268 p1stPersonMod13Object: Ptr,
        /// `p1stPersonMod123Object` (Xbox PDB).
        0x26C p1stPersonMod123Object: Ptr,
        /// `pModObjectOne` (Xbox PDB): a `TESObjectIMOD`.
        0x350 pModObjectOne: Ptr,
        /// `pModObjectTwo` (Xbox PDB).
        0x354 pModObjectTwo: Ptr,
        /// `pModObjectThree` (Xbox PDB).
        0x358 pModObjectThree: Ptr,
        /// `eSoundLevel` (Xbox PDB).
        0x364 eSoundLevel: u32,
        /// `specialVATSData` (Xbox PDB).
        0x370 specialVATSData: Inline<ObjWeapVatsSpecial>,
        /// `bIsLoopingReload` (Xbox PDB).
        0x384 bIsLoopingReload: u8,
    }
}

layout! {
    /// `OBJ_WEAP_CRITICAL` (Xbox PDB): 0x10 bytes, embedded at +0x1C0.
    pub struct ObjWeapCritical: 0x10 {
        /// `pEffect` (Xbox PDB): a form id until `InitItem` resolves it.
        0x0C pEffect: Ptr,
    }
}

layout! {
    /// `OBJ_WEAP_VATS_SPECIAL` (Xbox PDB): 0x14 bytes, embedded at +0x370.
    pub struct ObjWeapVatsSpecial: 0x14 {
        /// `pVATSSpecialEffect` (Xbox PDB): a form id until `InitItem`
        /// resolves it.
        0x00 pVATSSpecialEffect: Ptr,
    }
}

layout! {
    /// `OBJ_WEAP` (Xbox PDB): the weapon's DATA block, 0xCC bytes, embedded at
    /// +0xF4 of `TESObjectWEAP` on PC. Only the fields the translated code
    /// reads (offsets as the PDB, confirmed against the PC code).
    pub struct ObjWeap: 0xCC {
        /// `eType` (Xbox PDB): the weapon type, a signed `char`.
        0x00 eType: i8,
        /// `fSpeed` (Xbox PDB).
        0x04 fSpeed: f32,
        /// `cFlags` (Xbox PDB).
        0x0C cFlags: u8,
        /// `cHandGripAnim` (Xbox PDB).
        0x0D cHandGripAnim: u8,
        /// `cAmmoPerShot` (Xbox PDB).
        0x0E cAmmoPerShot: u8,
        /// `cReloadAnim` (Xbox PDB).
        0x0F cReloadAnim: u8,
        /// `fMinSpread` (Xbox PDB).
        0x10 fMinSpread: f32,
        /// `fSpread` (Xbox PDB).
        0x14 fSpread: f32,
        /// `pProjectile` (Xbox PDB): a form id until `InitItem` resolves it.
        0x24 pProjectile: Ptr,
        /// `cAttackAnim` (Xbox PDB).
        0x29 cAttackAnim: u8,
        /// `cNumProjectiles` (Xbox PDB).
        0x2A cNumProjectiles: u8,
        /// `iFlagsEx` (Xbox PDB); bit 1 (value 2) is set by `0051f590`.
        0x38 iFlagsEx: u32,
        /// `fAttackMult` (Xbox PDB).
        0x3C fAttackMult: f32,
        /// `eSkill` (Xbox PDB): an `ActorValue::Index`.
        0x68 eSkill: u32,
        /// `fLimbDamageMult` (Xbox PDB).
        0x74 fLimbDamageMult: f32,
        /// `eResistance` (Xbox PDB): an `ActorValue::Index`.
        0x78 eResistance: u32,
        /// `fSemiAutomaticFireDelayMin` (Xbox PDB).
        0x80 fSemiAutomaticFireDelayMin: f32,
        /// `fSemiAutomaticFireDelayMax` (Xbox PDB).
        0x84 fSemiAutomaticFireDelayMax: f32,
    }
}

pub(crate) const AMMO_FORM: u32 = 0xA4;

/// The `OBJ_WEAP` DATA block of a weapon.
pub(crate) fn weapon_data(this: Ptr<TesObjectWeap>) -> Ptr<ObjWeap> {
    this.at(TesObjectWeap::data)
}
/// `TypeDescriptor`s of `TESBoundObject` and `TESAmmo`.
const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
const TYPE_TES_AMMO: u32 = 0x0118_40c4;

// Typed from 00525980
/// `TESObjectWEAP::GetCurrentAmmo`: the ammunition the actor has loaded, or the weapon's default.
pub fn tes_object_weap_get_current_ammo(
    e: &mut Engine,
    this: Ptr<TesObjectWeap>,
    actor: Ptr,
) -> u32 {
    if !actor.is_null() && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        if e.vcall(process, PROCESS_AMMO_ITEM_SLOT, &[]).u32() != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            let held = e.vcall(process, PROCESS_AMMO_ITEM_SLOT, &[]).u32();
            let ammo = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held));
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            let other = if e.vcall(process, PROCESS_WEAPON_ITEM_SLOT, &[]).u32() != 0 {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                let item = e.vcall(process, PROCESS_WEAPON_ITEM_SLOT, &[]).u32();
                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item))
            } else {
                0
            };
            if ammo != other {
                let cast = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_43fb,
                    crate::crt::rtti::rt_dyn_cast(
                        e,
                        crate::word_as(ammo),
                        crate::word_as(0u32),
                        crate::word_as(TYPE_TES_BOUND_OBJECT),
                        crate::word_as(TYPE_TES_AMMO),
                        crate::word_as(0u32)
                    )
                );
                if cast != 0 {
                    return ammo;
                }
            }
        }
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0047_4920,
        crate::forms::shared_queries::selected_ammo(e, crate::word_as(this.addr() + AMMO_FORM))
    )
    .into_ret()
    .u32()
}

/// [`tes_object_weap_get_current_ammo`] through its address, as the exe's `CALL 0x525980`, so a
/// wrap of the function sees this file's calls too (JIP LN NVSE's InitRockItLauncher jumps from
/// its entry).
fn current_ammo(e: &mut Engine, this: Ptr<TesObjectWeap>, actor: Ptr) -> u32 {
    e.call(0x0052_5980, &args![this, actor]).u32()
}

// Typed from 00525b20
/// `TESObjectWEAP::GetNumProjectiles`: the projectiles of one shot, with the ammunition's and the mods' change.
pub fn tes_object_weap_get_num_projectiles(
    e: &mut Engine,
    this: Ptr<TesObjectWeap>,
    with_mod: bool,
    skip_ammo: bool,
    actor: Ptr,
) -> u8 {
    let mut count = e.get(weapon_data(this), ObjWeap::cNumProjectiles);
    if !skip_ammo && current_ammo(e, this, actor) != 0 {
        let ammo = current_ammo(e, this, actor);
        if typed_call!(
            crate::forms::FAMILY,
            0x0052_5be0,
            crate::forms::fields::tesobjectweap_read_u8_at_b0(
                e,
                crate::word_as(Ptr::<()>::new(ammo))
            )
        )
        .into_ret()
        .u8()
            > 0
        {
            let ammo = current_ammo(e, this, actor);
            let per_ammo = typed_call!(
                crate::forms::FAMILY,
                0x0052_5be0,
                crate::forms::fields::tesobjectweap_read_u8_at_b0(
                    e,
                    crate::word_as(Ptr::<()>::new(ammo))
                )
            )
            .into_ret()
            .u8();
            let per_shot = typed_call!(
                crate::game_update::FAMILY,
                0x0052_4b60,
                crate::game_update::readers::ammo_per_shot(e, crate::word_as(this))
            )
            .into_ret()
            .u8();
            count = per_ammo.wrapping_mul(per_shot);
        }
    }
    if with_mod {
        let effect = typed_call!(
            crate::forms::FAMILY,
            0x004b_cf60,
            crate::forms::inventory_updates::tes_object_weap_get_mod_effect_value(
                e,
                crate::word_as(this),
                crate::word_as(0xCu32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .f64();
        count = fistp_chop((x87_step(effect) + f64::from(count)).value()).to_le_bytes()[0];
    }
    count
}
/// Virtual slot `0x148` of an actor's process: the weapon item; slot
/// `0x14c`: the ammo item.
const PROCESS_WEAPON_ITEM_SLOT: u32 = 0x148;
const PROCESS_AMMO_ITEM_SLOT: u32 = 0x14c;

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0052_5980,
            tes_object_weap_get_current_ammo(Ptr<TesObjectWeap>, Ptr) -> u32
        ),
        entry!(
            0x0052_5b20,
            tes_object_weap_get_num_projectiles(Ptr<TesObjectWeap>, bool, bool, Ptr) -> u8
        ),
    ]
}
