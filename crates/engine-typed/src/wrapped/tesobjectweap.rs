pub use crate::forms::impact_records::TesObjectWeap;
use crate::forms::impact_records::{weapon_data, ObjWeap};
use crate::forms::weapon::current_ammo;
use engine_core::prelude::*;
use engine_core::x87::{fistp_chop, x87_step};

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

pub(crate) const AMMO_FORM: u32 = 0xA4;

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
