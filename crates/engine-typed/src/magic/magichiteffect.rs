use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `MagicHitEffect` (Xbox PDB), 0x28 bytes on both builds (the scalar deleting
    /// destructor frees 0x28): a `BSTempEffect` (0x18) and the effect it shows.
    pub struct MagicHitEffect: 0x28 {
        /// `BSTempEffect::fLifetime` (Xbox PDB).
        0x08 fLifetime: u32,
        /// `BSTempEffect::pCell` (Xbox PDB): `TESObjectCELL*`.
        0x0C pCell: u32,
        /// `pEffect` (Xbox PDB): `ActiveEffect*`.
        0x18 pEffect: u32,
        /// `pTarget` (Xbox PDB): `TESObjectREFR*`.
        0x1C pTarget: u32,
        /// `fAge` (Xbox PDB).
        0x20 fAge: u32,
        /// `bFinished` (Xbox PDB).
        0x24 bFinished: u8,
    }
}
/// The type descriptors of the two casts: from `011846e8` to `01183a00`, and from
/// `011846d4` to `011a0f14` (class names not read here).
const TYPE_ACTOR_BASE: u32 = 0x0118_46e8;
const TYPE_CREATURE: u32 = 0x0118_3a00;
const TYPE_ACTOR: u32 = 0x0118_46d4;
const TYPE_CHARACTER: u32 = 0x011a_0f14;
const SETTING_SKIP_CRITICAL_EFFECT: u32 = 0x011d_f7f8;
/// `MagicModelHitEffect::MagicModelHitEffect` (engine map, `0081c630`, `thiscall`, two
/// words: the target reference and the active effect).
const MODEL_HIT_EFFECT_CONSTRUCTOR: u32 = 0x0081_c630;
/// The 0x6c-byte hit effect constructor `0081f350` (`magicshaderhiteffect`,
/// `thiscall`, two words: the target reference and the active effect).
const SHADER_HIT_EFFECT_CONSTRUCTOR: u32 = 0x0081_f350;
const PROCESS_LISTS: u32 = 0x011e_0e80;

/// Makes one hit effect: `size` bytes from `00aa13e0`, constructed by `constructor` with
/// the target reference (the magic target's slot +4) and `effect`; null when the
/// allocation fails.
fn new_hit_effect(e: &mut Engine, effect: u32, size: u32, constructor: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(size))
    )
    .into_ret()
    .u32();
    if block == 0 {
        return 0;
    }
    let target = typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(effect))
    )
    .into_ret()
    .u32();
    let reference = e.vcall(target, 4, &args![]).u32();
    e.call(constructor, &args![block, reference, effect]).u32()
}

/// A one-item list node (8 bytes from `00401000`, `00470440` with the item's address);
/// null when the allocation fails.
fn new_list(e: &mut Engine, item: Ptr) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(8u32))
    )
    .into_ret()
    .u32();
    if block == 0 {
        return 0;
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0440,
        crate::scene::containers::node_new(e, crate::word_as(block), crate::word_as(item))
    )
    .addr()
}

// Typed from 0081b8e0
/// `MagicHitEffect::InstantiateHitEffects`.
pub fn magic_hit_effect_instantiate_hit_effects(e: &mut Engine, effect: u32) -> u32 {
    let target = typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(effect))
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::magic::FAMILY,
        0x0082_2b40,
        crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
    )
    .into_ret()
    .u32()
        != 0
    {
        let target = typed_call!(
            crate::forms::FAMILY,
            0x0059_bb30,
            crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                e,
                crate::word_as(effect)
            )
        )
        .into_ret()
        .u32();
        let actor = typed_call!(
            crate::magic::FAMILY,
            0x0082_2b40,
            crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
        )
        .into_ret()
        .u32();
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        let creature = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(base),
                crate::word_as(0u32),
                crate::word_as(TYPE_ACTOR_BASE),
                crate::word_as(TYPE_CREATURE),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        let target = typed_call!(
            crate::forms::FAMILY,
            0x0059_bb30,
            crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                e,
                crate::word_as(effect)
            )
        )
        .into_ret()
        .u32();
        let actor = typed_call!(
            crate::magic::FAMILY,
            0x0082_2b40,
            crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
        )
        .into_ret()
        .u32();
        let cast = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(actor),
                crate::word_as(0u32),
                crate::word_as(TYPE_ACTOR),
                crate::word_as(TYPE_CHARACTER),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        let humanoid = creature != 0
            && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_bf20,
                crate::forms::creature::is_humanoid(e, crate::word_as(creature))
            ))
            .u8()
                != 0;
        if !humanoid && cast != 0 {
            e.vcall(cast, 0x218, &args![]);
        }
    }

    e.with_stack(4, |e, item| {
        let mut list = 0u32;
        let object = typed_call!(
            crate::interface::FAMILY,
            0x007d_f1d0,
            crate::interface::stats_menu::fn_007df1d0(e, crate::word_as(effect))
        )
        .into_ret()
        .u32();
        let skip = typed_call!(
            crate::dispatch::FAMILY,
            0x0040_3e60,
            crate::dispatch::forward::effectitem_forward(
                e,
                crate::word_as(object),
                crate::word_as(0x1000u32)
            )
        )
        .into_ret()
        .u8()
            != 0
            && {
                let byte = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_8d60,
                    crate::game_update::readers::setting_byte(
                        e,
                        crate::word_as(SETTING_SKIP_CRITICAL_EFFECT)
                    )
                )
                .into_ret()
                .u32();
                e.mem.u8(byte) != 0
            };
        if skip {
            return list;
        }
        if typed_call!(
            crate::magic::FAMILY,
            0x0080_4b80,
            crate::magic::active_effect::fn_00804b80(
                e,
                crate::word_as(effect),
                crate::word_as(4u32)
            )
        )
        .into_ret()
        .u8()
            == 0
            && typed_call!(
                crate::forms::FAMILY,
                0x0052_5420,
                crate::forms::fields::tesobjectweap_read_global_u8(e)
            )
            .into_ret()
            .u8()
                == 0
        {
            let made = new_hit_effect(e, effect, 0x3c, MODEL_HIT_EFFECT_CONSTRUCTOR);
            e.mem.set_u32(item.addr(), made);
            if e.vcall(made, 0xc4, &args![]).u8() != 0 {
                let made = e.mem.u32(item.addr());
                typed_call!(
                    crate::ai::FAMILY,
                    0x0097_3fd0,
                    crate::ai::process_lists::add_temp_effect(
                        e,
                        crate::word_as(PROCESS_LISTS),
                        crate::word_as(made)
                    )
                );
                list = new_list(e, item);
            } else {
                let made = e.mem.u32(item.addr());
                if made != 0 {
                    e.vcall(made, 0, &args![1u32]);
                }
            }
        }
        if typed_call!(
            crate::magic::FAMILY,
            0x0080_4b80,
            crate::magic::active_effect::fn_00804b80(
                e,
                crate::word_as(effect),
                crate::word_as(2u32)
            )
        )
        .into_ret()
        .u8()
            == 0
        {
            let made = new_hit_effect(e, effect, 0x6c, SHADER_HIT_EFFECT_CONSTRUCTOR);
            e.mem.set_u32(item.addr(), made);
            if e.vcall(made, 0xc4, &args![]).u8() != 0 {
                let made = e.mem.u32(item.addr());
                typed_call!(
                    crate::ai::FAMILY,
                    0x0097_3fd0,
                    crate::ai::process_lists::add_temp_effect(
                        e,
                        crate::word_as(PROCESS_LISTS),
                        crate::word_as(made)
                    )
                );
                if list != 0 {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x005a_e3d0,
                        crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                            e,
                            crate::word_as(list),
                            crate::word_as(item)
                        )
                    );
                } else {
                    list = new_list(e, item);
                }
            } else {
                let made = e.mem.u32(item.addr());
                if made != 0 {
                    e.vcall(made, 0, &args![1u32]);
                }
            }
        }
        list
    })
}

// Typed from 0081b860
/// `MagicHitEffect::Update`: ages the effect.
pub fn magic_hit_effect_update(e: &mut Engine, this: Ptr<MagicHitEffect>, time: f32) -> bool {
    let age = x87_store32(x87_add(
        x87_load32(e.get(this, MagicHitEffect::fAge)),
        x87_m32(time.to_bits()),
    ));
    e.set(this, MagicHitEffect::fAge, age);
    let target = e.get(this, MagicHitEffect::pTarget);
    if target == 0 || e.vcall(target, 0x1d0, &[]).u32() == 0 {
        return false;
    }
    let target = e.get(this, MagicHitEffect::pTarget);
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, target)) {
        return false;
    }
    let age = x87_load32(e.get(this, MagicHitEffect::fAge));
    let lifetime = x87_load32(e.get(this, MagicHitEffect::fLifetime));
    // FCOMPP (the lifetime against the age) / TEST AH,5 / JP: finished when the lifetime
    // is below.
    if lifetime < age {
        e.set(this, MagicHitEffect::bFinished, 1);
    }
    true
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0081_b860,
            magic_hit_effect_update(Ptr<MagicHitEffect>, f32) -> bool
        ),
        entry!(0x0081_b8e0, magic_hit_effect_instantiate_hit_effects(u32) -> u32),
    ]
}
