//! `DisintegrateWeaponEffect` (the Xbox PDB unit `fallout/magic/disintegrateweaponeffect`,
//! translated in `disintegrateweaponeffect.rs`), native: the effect that damages its target's
//! held weapon, with its copy and its start.
//!
//! **Native.** Calls into this family go through `typed_call!`; the allocator, the constructor,
//! the target lookup, the weapon damage slot and the message stay by address.
//!
//! **Floats.** The magnitude is stored as a float through `x87_store32`; the message takes it as
//! the `double` the exe passes.

use super::active_effect;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_store32;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `0055d520` (thiscall on the actor, no stack words; unnamed, the reference unit): its
/// name.
const ACTOR_NAME: u32 = 0x0055_d520;
/// `00703c00` (cdecl, variable arguments, a format first; unnamed, the interface unit).
const MESSAGE: u32 = 0x0070_3c00;
/// `"%s's %s takes %0.2f disintegrate weapon damage!"` (`0107a058`).
const WEAPON_DAMAGE_FORMAT: u32 = 0x0107_a058;

// Typed from 0080d710
pub fn disintegrate_weapon_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x48u32)
    )
    .addr();
    let copy = if block == 0 {
        0
    } else {
        let base = this.addr();
        let item = e.mem.u32(base + 0xc);
        let spell = e.mem.u32(base + 8);
        let caster = e.mem.u32(base + 0x28);
        typed_call!(
            crate::magic::FAMILY,
            0x0080_d6b0,
            crate::magic::effect_classes::disintegrate_weapon_effect_construct(
                e,
                crate::word_as(block),
                crate::word_as(caster),
                crate::word_as(spell),
                crate::word_as(item)
            )
        )
        .addr()
    };
    typed_call!(
        FAMILY,
        0x0080_4090,
        active_effect::active_effect_copy_data(e, Ptr::new(this.addr()), Ptr::new(copy))
    );
    copy
}

// Typed from 0080d7b0
pub fn disintegrate_weapon_effect_start(e: &mut Engine, this: Ptr) {
    let actor = if crate::forms::unplaced_a_005::read_word_24(e, this) == 0 {
        0
    } else {
        let target = crate::forms::unplaced_a_005::read_word_24(e, this);
        typed_call!(
            crate::magic::FAMILY,
            0x0082_2b40,
            crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
        )
    };
    if actor == 0 {
        return;
    }
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    let weapon = e.vcall(object, 0x148, &[]).u32();
    if weapon != 0 {
        let magnitude = x87_store32(f64::from(typed_call!(
            crate::animation::FAMILY,
            0x0049_5460,
            crate::animation::transform::scale_of(e, crate::word_as(this))
        )));
        e.vcall(actor, 0x3c8, &args![weapon, magnitude, 0u32]);
    }
    if (typed_call!(
        crate::scripts::FAMILY,
        0x005b_6f70,
        crate::scripts::fields::tesscriptfunctions_read_verbose_messages(e)
    ) != 0)
    {
        let magnitude = f64::from(typed_call!(
            crate::animation::FAMILY,
            0x0049_5460,
            crate::animation::transform::scale_of(e, crate::word_as(this))
        ));
        let item_name = typed_call!(
            crate::forms::FAMILY,
            0x004b_e2d0,
            crate::forms::operations::item_change_get_full_name(e, crate::word_as(weapon))
        );
        let actor_name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
        );
        e.call(
            MESSAGE,
            &args![WEAPON_DAMAGE_FORMAT, actor_name, item_name, magnitude],
        );
    }
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_d710, disintegrate_weapon_effect_copy(Ptr) -> u32),
        entry!(0x0080_d7b0, disintegrate_weapon_effect_start(Ptr)),
    ]
}
