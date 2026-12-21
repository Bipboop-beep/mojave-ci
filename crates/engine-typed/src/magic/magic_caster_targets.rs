//! `MagicCaster`'s target search (the Xbox PDB unit `fallout/magic/magiccaster`, translated in
//! `magiccaster.rs`), native: `FindTargets` (the spell's effects applied to the touch target, the
//! actor caster's area or the target around it, with the alchemy and ingredient scaling and the
//! explosion or projectile that follows), `FindTargetsInArea`, `FindTargets_ov2`, `GetTouchTarget`
//! and the target collection `00818ce0` they share.
//!
//! **Native.** Calls into this family go through `typed_call!`; the vtable slots, the effect
//! item's getters and the other units' functions stay by address.
//!
//! **Floats.** Every x87 step is computed at the running thread's precision (engine-core's x87
//! helpers), each stored as a float where the exe stores one; comparisons keep the exe's order.

// The exe compares against the x87 stack with negated compares on purpose: `!(a > b)` is
// true for a NaN too, as `FCOMPP` sets the flags.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::bound_item_effect::cast as rtti_cast;
use super::magic_caster::{actor_of, fn_00817940, fn_00818af0};
use super::magic_caster_explosion::setting_load;
use super::magic_caster_explosion::{
    magic_caster_check_will_kill, magic_caster_do_explosion, magic_caster_explode_actor,
    magic_caster_run_explosion_los_pick,
};
use super::magic_caster_projectile::magic_caster_fire_projectile;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// RTTI type descriptors.
const TYPE_MAGIC_ITEM: u32 = 0x0118_3140;
const TYPE_ALCHEMY_ITEM: u32 = 0x0118_30cc;
const TYPE_ENCHANTMENT_ITEM: u32 = 0x0118_3594;
const TYPE_INGREDIENT_ITEM: u32 = 0x0118_39dc;
const TYPE_SPELL_ITEM: u32 = 0x0118_3060;
const TYPE_ACTOR: u32 = 0x0118_46d4;
const TYPE_CHARACTER: u32 = 0x011a_0f14;
const TYPE_MOBILE_OBJECT: u32 = 0x0118_4920;
/// The default listener position (`NiPoint3`, three words) passed by value.
const DEFAULT_POINT: u32 = 0x011f_426c;
/// `"Find Targets"` (the state's unused second word).
const TEXT_FIND_TARGETS: u32 = 0x0107_acfc;
/// `"SpecialIdle_AreaEffect"`.
const TEXT_SPECIAL_IDLE_AREA_EFFECT: u32 = 0x0102_054c;

const GET_COSTLIEST_EFFECT: u32 = 0x0040_64d0;
const GET_ASSOCIATED_SKILL: u32 = 0x0040_65e0;
const IS_VALID_EFFECT_FOR_ENCHANTMENT: u32 = 0x0040_9720;
const DISTANCE_BETWEEN_FACING_ACTORS: u32 = 0x009a_64d0;
const ALCHEMY_MAGNITUDE_SCALE: u32 = 0x008b_ebb0;
const ALCHEMY_DURATION_SCALE: u32 = 0x008b_ec80;
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;

const SET_IDLE: u32 = 0x0068_9920;
/// The player reference pointer.
const PLAYER: u32 = 0x011d_ea3c;
/// Game settings `fMagicDefaultTouchDistance`, `fMagicAreaScale`,
/// `fMagicAreaScaleMax`, `fMagicAreaScaleMin` (their values through
/// `00403e20`).
const TOUCH_DISTANCE: u32 = 0x011d_1a90;
const AREA_SCALE: u32 = 0x011d_1bbc;
const AREA_SCALE_MAX: u32 = 0x011d_1acc;
const AREA_SCALE_MIN: u32 = 0x011d_15a4;

/// `FindTargets`' other callees and data.
const PROCESS_LISTS: u32 = 0x011e_0e80;
const HIGH_ACTORS: u32 = 0x0071_7e50;
const FLOAT_MAX: u32 = 0x0101_6970;
const DEFAULT_TOUCH_SETTING: u32 = 0x011c_f84c;
const AREA_FACTOR: u32 = 0x011d_15e0;

/// The address `00403e20` gives for a setting: the value's address.
fn setting_value(e: &mut Engine, setting: u32) -> u32 {
    let p = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    e.mem.u32(p)
}

/// `ActiveEffect` flags 4, 2 and 8 (`00803e80` three times).
fn flag_secondary(e: &mut Engine, effect: u32) {
    typed_call!(
        crate::magic::FAMILY,
        0x0080_3e80,
        crate::magic::active_effect_lifetime::set_flags(e, crate::word_as(effect), 4u32)
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0080_3e80,
        crate::magic::active_effect_lifetime::set_flags(e, crate::word_as(effect), 2u32)
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0080_3e80,
        crate::magic::active_effect_lifetime::set_flags(e, crate::word_as(effect), 8u32)
    );
}

fn ftol(e: &mut Engine, value: f64) -> i32 {
    engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    ))
    .i32()
}

/// `FindTargetsInArea` around `center` for one active effect; returns the
/// byte the call fills (true when the area found nothing to hit).
fn find_in_area(
    e: &mut Engine,
    this: Ptr,
    spell: u32,
    effect: u32,
    center: u32,
    touch_target: u32,
    list: Ptr,
) -> bool {
    e.with_stack(4, |e, found| {
        let position = e.vcall(center, 0x1f4, &[]).u32();
        let x = e.mem.u32(position);
        let y = e.mem.u32(position.wrapping_add(4));
        let z = e.mem.u32(position.wrapping_add(8));
        let location = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(center))
        );
        typed_call!(
            FAMILY,
            0x0081_6f10,
            magic_caster_find_targets_in_area(
                e,
                this,
                spell,
                effect,
                location,
                x,
                y,
                z,
                touch_target,
                0,
                list.addr(),
                found.addr(),
                1.0
            )
        );
        e.mem.u8(found.addr()) != 0
    })
}

/// `FindTargets`' alchemy Medicine and Survival blocks (`0x816519` to `0x816627`). JIP LN NVSE's G67
/// (a fix, the row `NV_JIP_GAME_PATCHES`; `WriteRelJump(0x816519, EffectSkillModifiers2Hook)`)
/// replaces both (words: the alchemy item, the active effect, the caster actor, the effectiveness's
/// bits); answered: done, the radiation block follows. With the word's `FIXES` bit clear: one load,
/// then the exe's blocks.
#[inline]
fn jip_alchemy_skills(
    e: &mut Engine,
    alchemy: u32,
    active: u32,
    actor: u32,
    effectiveness: f32,
) -> bool {
    e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(
            0x0081_6519,
            &[alchemy, active, actor, effectiveness.to_bits()],
        )
        .is_some()
}

/// `FindTargets`' scaling of an alchemy effect by an actor value of the
/// caster (`scale`), with the perk entry point 0xC for value 0x10.
fn alchemy_adjust(e: &mut Engine, actor: u32, effect: u32, scale: u32, effectiveness: f32) {
    let factor = e.call(scale, &args![actor]).f64();
    let value = x87_store32(x87_mul(factor, x87_m32(effectiveness.to_bits())));
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        if e.vcall(actor, 0x360, &[]).bool() {
            let item = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect));
            if engine_core::abi::RetVal::into_ret(typed_call!(
                crate::magic::FAMILY,
                0x0040_3ea0,
                crate::magic::operations::effectitem_query_i_actor_value(e, crate::word_as(item))
            ))
            .u32()
                == 0x10
            {
                e.call(HANDLE_ENTRY_POINT, &args![0xcu32, actor, slot]);
            }
        }
        let value = x87_quiet_bits(e.mem.u32(slot.addr()));
        typed_call!(
            crate::magic::FAMILY,
            0x0080_4bc0,
            crate::magic::active_effect::active_effect_adjust_effectiveness(
                e,
                crate::word_as(effect),
                crate::word_as(value)
            )
        );
    });
}

// Typed from 00815d00
pub fn magic_caster_find_targets(
    e: &mut Engine,
    this: Ptr,
    value: f32,
    source: u32,
    mark: u8,
    effectiveness: f32,
    hostile_only: u8,
) {
    let spell = e.vcall(this.addr(), 0x34, &[]).u32();
    if spell == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x0081_8af0,
        fn_00818af0(e, this, 4, TEXT_FIND_TARGETS)
    );
    let caster_ref = e.vcall(this.addr(), 0x2c, &[]).u32();
    let actor = actor_of(e, this);
    let mut touch_target = 0u32;
    let is_alchemy = e.vcall(spell, 0x18, &[]).u32() == 7;
    let poison = is_alchemy
        && typed_call!(
            crate::magic::FAMILY,
            0x0040_5da0,
            crate::magic::effect_item_list::can_be_poison(
                e,
                crate::word_as(spell.wrapping_add(0xc))
            )
        );
    let alchemy = if is_alchemy {
        rtti_cast(e, spell, TYPE_MAGIC_ITEM, TYPE_ALCHEMY_ITEM)
    } else {
        0
    };
    if typed_call!(
        crate::magic::FAMILY,
        0x0040_5fe0,
        crate::magic::effect_item_list::has_touch_effect(
            e,
            crate::word_as(spell.wrapping_add(0xc))
        )
    ) || poison
    {
        let mut blocked = if source != 0 {
            u32::from(typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(source))
            )) == 0x29
        } else {
            false
        };
        if !blocked && e.vcall(spell, 0x18, &[]).u32() == 6 {
            let enchantment = rtti_cast(e, spell, TYPE_MAGIC_ITEM, TYPE_ENCHANTMENT_ITEM);
            if enchantment != 0 {
                blocked = typed_call!(
                    crate::ai::FAMILY,
                    0x005f_36f0,
                    crate::ai::movement::word_at_34(e, crate::word_as(enchantment))
                ) == 2;
            }
        }
        if !blocked && (actor != 0 || e.vcall(this.addr(), 0x44, &[]).u32() == 0) {
            // Seam (JIP's H23, `CastSpellHook` at `0x815EE6`): words: the caster; an answer other
            // than 0 asks the caster's `+0x44` slot instead of `+0x18` (the cast without the
            // animation).
            let slot = match e.site(0x0081_5ee6, &[this.addr()]) {
                Some(answer) if answer != 0 => 0x44,
                _ => 0x18,
            };
            touch_target = e.vcall(this.addr(), slot, &[]).u32();
        }
        if touch_target == 0 {
            touch_target = e.vcall(this.addr(), 0x44, &[]).u32();
            if touch_target != 0
                && source == 0
                && !blocked
                && e.vcall(touch_target, 0x4, &[]).u32() != 0
            {
                let mut reach = x87_quiet_bits(setting_value(e, TOUCH_DISTANCE));
                if e.vcall(caster_ref, 0x100, &[]).bool() {
                    let own_reach = if caster_ref == e.global::<u32>(PLAYER) {
                        true
                    } else {
                        let other = e.vcall(touch_target, 0x4, &[]).u32();
                        if e.vcall(other, 0x100, &[]).bool() {
                            let other = e.vcall(touch_target, 0x4, &[]).u32();
                            e.vcall(other, 0x214, &[]).u32() != 9
                        } else {
                            true
                        }
                    };
                    if own_reach {
                        reach = x87_store32(e.vcall(caster_ref, 0x380, &[]).f64());
                    }
                }
                let scale = x87_store32(f64::from(typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7400,
                    crate::cell_refs::refr_ownership::scale(e, crate::word_as(caster_ref))
                )));
                let factor = f64::from(typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_4010,
                    crate::draw_f::helpers::float_max(
                        e,
                        crate::word_as(1.0f32.to_bits()),
                        crate::word_as(scale)
                    )
                ));
                reach = x87_store32(x87_mul(factor, x87_m32(reach)));
                let other = e.vcall(touch_target, 0x4, &[]).u32();
                let distance = e
                    .call(
                        DISTANCE_BETWEEN_FACING_ACTORS,
                        &args![caster_ref, other, 0u32],
                    )
                    .f64();
                // `FCOMPP; TEST AH,5; JP`: cleared only when below.
                if x87_m32(reach) < distance {
                    touch_target = 0;
                }
            }
        }
    }
    let mut release_model = false;
    let node = e.vcall(this.addr(), 0x30, &[]).u32();
    if node != 0
        && typed_call!(
            crate::dispatch::FAMILY,
            0x0045_3470,
            crate::dispatch::scene::esize_of_children(e, crate::word_as(node))
        ) != 0
        && source == 0
    {
        release_model = true;
    }
    let target_ref = if touch_target != 0 {
        e.vcall(touch_target, 0x4, &[]).u32()
    } else {
        0
    };
    let mut hit = false;
    let ingredient = rtti_cast(e, spell, TYPE_MAGIC_ITEM, TYPE_INGREDIENT_ITEM);
    let list_of_effects = spell.wrapping_add(0xc);
    let self_effect = e
        .call(GET_COSTLIEST_EFFECT, &args![list_of_effects, 0u32, 0u32])
        .u32();
    let touch_effect = e
        .call(GET_COSTLIEST_EFFECT, &args![list_of_effects, 1u32, 0u32])
        .u32();
    let spell_item = rtti_cast(e, spell, TYPE_MAGIC_ITEM, TYPE_SPELL_ITEM);
    e.with_stack(8, |e, list| {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(list))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
        let collect_around = |e: &mut Engine, center: u32| {
            let position = e.vcall(center, 0x1f4, &[]).u32();
            let x = e.mem.u32(position);
            let y = e.mem.u32(position.wrapping_add(4));
            let z = e.mem.u32(position.wrapping_add(8));
            typed_call!(
                FAMILY,
                0x0081_8ce0,
                fn_00818ce0(e, this, spell, 1, x, y, z, list.addr())
            );
        };
        if target_ref != 0 {
            collect_around(e, target_ref);
        } else if actor != 0
            && spell_item != 0
            && typed_call!(
                crate::magic::FAMILY,
                0x0040_e210,
                crate::magic::methods::spellitem_get_offset(e, crate::word_as(spell_item), 0x80u32)
            )
        {
            collect_around(e, actor);
        }
        let mut effect_node = if spell == 0 {
            0
        } else {
            spell.wrapping_add(0xc)
        };
        while effect_node != 0 {
            let slot = typed_call!(
                leaf::FAMILY,
                0x0068_15c0,
                leaf::same_word(e, effect_node.wrapping_add(4))
            );
            let mut effect_item = e.mem.u32(slot);
            if effect_item != 0 && e.vcall(spell, 0x18, &[]).u32() == 6 && source != 0 {
                let setting = typed_call!(
                    crate::scene::FAMILY,
                    0x0082_5c00,
                    crate::scene::frame::word_at_14(e, crate::word_as(effect_item))
                );
                let valid = e
                    .call(
                        IS_VALID_EFFECT_FOR_ENCHANTMENT,
                        &args![source, 0u32, setting, 0u32],
                    )
                    .bool();
                if !valid {
                    effect_item = 0;
                }
            }
            if effect_item != 0 {
                let active = e
                    .vcall(this.addr(), 0x4c, &args![spell, effect_item, source])
                    .u32();
                let active_item =
                    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, active));
                let active_setting = typed_call!(
                    crate::scene::FAMILY,
                    0x0082_5c00,
                    crate::scene::frame::word_at_14(e, crate::word_as(active_item))
                );
                let duration = x87_store32(f64::from(typed_call!(
                    crate::sky::FAMILY,
                    0x0063_9b20,
                    crate::sky::precipitation::float_at_5c(e, crate::word_as(active_setting))
                )));
                if mark != 0 {
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0080_3e80,
                        crate::magic::active_effect_lifetime::set_flags(
                            e,
                            crate::word_as(active),
                            4u32
                        )
                    );
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0080_3e80,
                        crate::magic::active_effect_lifetime::set_flags(
                            e,
                            crate::word_as(active),
                            0x10u32
                        )
                    );
                }
                match e.vcall(spell, 0x18, &[]).u32() {
                    0 => {
                        // The exe tests `hostile_only` a second time before
                        // `IsHostile`; that test can only pass here.
                        let apply = if hostile_only == 0 {
                            true
                        } else {
                            let item =
                                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, active));
                            typed_call!(
                                crate::magic::FAMILY,
                                0x0040_4710,
                                crate::magic::operations::effect_item_is_hostile(
                                    e,
                                    crate::word_as(item)
                                )
                            )
                        };
                        if apply {
                            let modifier = e
                                .vcall(this.addr(), 0x3c, &args![0u32, 0.0f32.to_bits()])
                                .f64();
                            let adjusted =
                                x87_store32(x87_mul(modifier, x87_m32(effectiveness.to_bits())));
                            typed_call!(
                                crate::magic::FAMILY,
                                0x0080_4bc0,
                                crate::magic::active_effect::active_effect_adjust_effectiveness(
                                    e,
                                    crate::word_as(active),
                                    crate::word_as(adjusted)
                                )
                            );
                        }
                    }
                    7 => 'alchemy: {
                        if !jip_alchemy_skills(e, alchemy, active, actor, effectiveness) {
                            if alchemy != 0
                                && typed_call!(
                                    crate::forms::FAMILY,
                                    0x0040_29d0,
                                    crate::forms::unplaced_a_001::alchemy_item_has_flag(
                                        e,
                                        Ptr::new(alchemy),
                                        4
                                    )
                                ) != 0
                            {
                                alchemy_adjust(
                                    e,
                                    actor,
                                    active,
                                    ALCHEMY_MAGNITUDE_SCALE,
                                    effectiveness,
                                );
                            }
                            if alchemy != 0
                                && typed_call!(
                                    crate::forms::FAMILY,
                                    0x0040_29d0,
                                    crate::forms::unplaced_a_001::alchemy_item_has_flag(
                                        e,
                                        Ptr::new(alchemy),
                                        2
                                    )
                                ) != 0
                            {
                                let item = typed_call!(
                                    leaf::FAMILY,
                                    0x0084_e3a0,
                                    leaf::word_at_c(e, active)
                                );
                                if engine_core::abi::RetVal::into_ret(typed_call!(
                                    crate::magic::FAMILY,
                                    0x0040_3ea0,
                                    crate::magic::operations::effectitem_query_i_actor_value(
                                        e,
                                        crate::word_as(item)
                                    )
                                ))
                                .u32()
                                    != 0x36
                                {
                                    alchemy_adjust(
                                        e,
                                        actor,
                                        active,
                                        ALCHEMY_DURATION_SCALE,
                                        effectiveness,
                                    );
                                    break 'alchemy;
                                }
                            }
                        }
                        if alchemy != 0
                            && typed_call!(
                                crate::forms::FAMILY,
                                0x0040_29d0,
                                crate::forms::unplaced_a_001::alchemy_item_has_flag(
                                    e,
                                    Ptr::new(alchemy),
                                    2
                                )
                            ) != 0
                        {
                            let item =
                                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, active));
                            if engine_core::abi::RetVal::into_ret(typed_call!(
                                crate::magic::FAMILY,
                                0x0040_3ea0,
                                crate::magic::operations::effectitem_query_i_actor_value(
                                    e,
                                    crate::word_as(item)
                                )
                            ))
                            .u32()
                                == 0x36
                            {
                                let factor = e.with_stack(4, |e, slot| {
                                    e.mem.set_u32(slot.addr(), 1.0f32.to_bits());
                                    e.call(HANDLE_ENTRY_POINT, &args![0x2cu32, actor, slot]);
                                    e.mem.u32(slot.addr())
                                });
                                let adjusted = x87_store32(x87_mul(
                                    x87_m32(effectiveness.to_bits()),
                                    x87_m32(factor),
                                ));
                                typed_call!(
                                    crate::magic::FAMILY,
                                    0x0080_4bc0,
                                    crate::magic::active_effect::active_effect_adjust_effectiveness(
                                        e,
                                        crate::word_as(active),
                                        crate::word_as(adjusted)
                                    )
                                );
                            }
                        }
                    }
                    8 => {
                        if ingredient != 0
                            && e.vcall(ingredient.wrapping_add(0x3c), 0x4, &[]).bool()
                        {
                            typed_call!(
                                crate::dispatch::FAMILY,
                                0x0069_3d50,
                                crate::dispatch::refs::set_hour(
                                    e,
                                    crate::word_as(active),
                                    crate::word_as(1.0f32.to_bits())
                                )
                            );
                        } else {
                            let flags = typed_call!(
                                crate::interface::FAMILY,
                                0x007d_f1d0,
                                crate::interface::stats_menu::fn_007df1d0(
                                    e,
                                    crate::word_as(active)
                                )
                            );
                            e.with_stack(8, |e, pair| {
                                // `pair` + 0 is the duration result, + 4 the
                                // magnitude result (`EBP-0x84`, `EBP-0x80`).
                                let first = pair;
                                let second = pair.byte_add(4);
                                e.mem.set_u32(first.addr(), 0.0f32.to_bits());
                                e.mem.set_u32(second.addr(), 0.0f32.to_bits());
                                let value = x87_quiet_bits(value.to_bits());
                                let has = |e: &mut Engine, bit: u32| {
                                    typed_call!(
                                        crate::dispatch::FAMILY,
                                        0x0040_3e60,
                                        crate::dispatch::forward::effectitem_forward(
                                            e,
                                            crate::word_as(flags),
                                            crate::word_as(bit)
                                        )
                                    )
                                };
                                'computed: {
                                    if !has(e, 0x80) && !has(e, 0x100) {
                                        typed_call!(
                                            crate::forms::FAMILY,
                                            0x0064_82f0,
                                            crate::forms::component_queries::gameplayformulas_update_float_pair(
                                                e,
                                                crate::word_as(first),
                                                crate::word_as(second),
                                                crate::word_as(duration),
                                                crate::word_as(value),
                                                6,
                                                false,
                                                0.0,
                                                0.0,
                                                0.0,
                                                false
                                            )
                                        );
                                        break 'computed;
                                    }
                                    if !has(e, 0x80) && has(e, 0x100) {
                                        engine_core::typed_call!(crate::forms::FAMILY, 0x0064_8620, crate::forms::entry_conditions::gameplayformulas_update_record(e, crate::word_as(second), crate::word_as(duration), crate::word_as(value), crate::word_as(6u32), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32)));
                                        break 'computed;
                                    }
                                    if has(e, 0x80) && !has(e, 0x100) {
                                        engine_core::typed_call!(crate::forms::FAMILY, 0x00648810, crate::forms::forms_016::fn_00648810(e, crate::word_as(first), crate::word_as(duration), crate::word_as(value), crate::word_as(6u32), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32)));
                                    }
                                }
                                let one = 1.0f32.to_bits();
                                let magnitude = x87_quiet_bits(e.mem.u32(second.addr()));
                                let magnitude = x87_store32(f64::from(engine_core::typed_call!(
                                    crate::forms::FAMILY,
                                    0x004b_d510,
                                    crate::forms::inventory_stacks::round_to_multiple(
                                        e,
                                        crate::word_as(magnitude),
                                        crate::word_as(one)
                                    )
                                )));
                                e.mem.set_u32(second.addr(), magnitude);
                                let time = x87_quiet_bits(e.mem.u32(first.addr()));
                                let time = x87_store32(f64::from(engine_core::typed_call!(
                                    crate::forms::FAMILY,
                                    0x004b_d510,
                                    crate::forms::inventory_stacks::round_to_multiple(
                                        e,
                                        crate::word_as(time),
                                        crate::word_as(one)
                                    )
                                )));
                                e.mem.set_u32(first.addr(), time);
                                let magnitude = x87_quiet_bits(e.mem.u32(second.addr()));
                                typed_call!(
                                    crate::dispatch::FAMILY,
                                    0x0069_3d50,
                                    crate::dispatch::refs::set_hour(
                                        e,
                                        crate::word_as(active),
                                        crate::word_as(magnitude)
                                    )
                                );
                                let time = x87_quiet_bits(e.mem.u32(first.addr()));
                                typed_call!(
                                    crate::magic::FAMILY,
                                    0x0080_4cb0,
                                    crate::magic::active_effect::fn_00804cb0(
                                        e,
                                        crate::word_as(active),
                                        crate::word_as(time)
                                    )
                                );
                            });
                        }
                    }
                    _ => {}
                }
                let range = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect_item));
                if range == 0 && !poison {
                    if effect_item != self_effect {
                        flag_secondary(e, active);
                    }
                    if e.vcall(this.addr(), 0x38, &args![active]).bool() {
                        hit = true;
                    }
                } else if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect_item))
                    == 1
                    || poison
                {
                    let costliest = if poison { self_effect } else { touch_effect };
                    if effect_item != costliest {
                        flag_secondary(e, active);
                    }
                    if touch_target != 0 {
                        let x = e.global::<u32>(DEFAULT_POINT);
                        let y = e.global::<u32>(DEFAULT_POINT + 4);
                        let z = e.global::<u32>(DEFAULT_POINT + 8);
                        if typed_call!(
                            FAMILY,
                            0x0081_7940,
                            fn_00817940(e, this, touch_target, x, y, z, spell, active, 0)
                        ) & 0xff
                            != 0
                        {
                            hit = true;
                        }
                        if typed_call!(
                            crate::magic::FAMILY,
                            0x0040_4420,
                            crate::magic::operations::effect_item_get_area(
                                e,
                                crate::word_as(effect_item)
                            )
                        ) > 0
                            && target_ref != 0
                            && find_in_area(e, this, spell, active, target_ref, touch_target, list)
                        {
                            hit = false;
                        }
                    } else if !poison
                        && spell_item != 0
                        && typed_call!(
                            crate::magic::FAMILY,
                            0x0040_e210,
                            crate::magic::methods::spellitem_get_offset(
                                e,
                                crate::word_as(spell_item),
                                0x80u32
                            )
                        )
                        && typed_call!(
                            crate::magic::FAMILY,
                            0x0040_4420,
                            crate::magic::operations::effect_item_get_area(
                                e,
                                crate::word_as(effect_item)
                            )
                        ) > 0
                        && actor != 0
                        && find_in_area(e, this, spell, active, actor, touch_target, list)
                    {
                        hit = false;
                    }
                }
                if active != 0 {
                    e.vcall(active, 0x0, &args![1u32]);
                }
            }
            if e.vcall(spell, 0x18, &[]).u32() == 8 {
                effect_node = 0;
            } else {
                let next = typed_call!(
                    leaf::FAMILY,
                    0x0072_6070,
                    leaf::word_at_4(e, effect_node.wrapping_add(4))
                );
                effect_node = if next != 0 { next.wrapping_sub(4) } else { 0 };
            }
        }
        let av_setting = engine_core::typed_call!(crate::magic::FAMILY, 0x0040a300, crate::magic::effect_updates::magic_item_get_av_effect(e, crate::word_as(spell), crate::word_as(0u32)); registers spell, 0u32).u32();
        let explosion = e
            .call(GET_COSTLIEST_EFFECT, &args![list_of_effects, 1u32, 1u32])
            .u32();
        let spell_area = spell_item != 0
            && typed_call!(
                crate::magic::FAMILY,
                0x0040_e210,
                crate::magic::methods::spellitem_get_offset(e, crate::word_as(spell_item), 0x80u32)
            );
        let center = if target_ref != 0 {
            target_ref
        } else if actor != 0 && spell_area {
            actor
        } else {
            0
        };
        if center != 0 {
            e.with_stack(0xc, |e, point| {
                // `006815c0` run on the stack point (its result is unused).
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
                let magic_node = if actor != 0 && source == 0 {
                    e.vcall(actor.wrapping_add(0x88), 0x30, &[]).u32()
                } else {
                    0
                };
                let position = if magic_node != 0 {
                    typed_call!(
                        crate::draw::FAMILY,
                        0x0045_bb80,
                        crate::draw::packet::world_translate(e, crate::word_as(magic_node))
                    )
                } else {
                    e.vcall(center, 0x1f4, &[]).u32()
                };
                for i in 0..3u32 {
                    let word = e.mem.u32(position.wrapping_add(i * 4));
                    e.mem.set_u32(point.addr() + i * 4, word);
                }
                let x = e.mem.u32(point.addr());
                let y = e.mem.u32(point.addr() + 4);
                let z = e.mem.u32(point.addr() + 8);
                if explosion != 0 {
                    let location = typed_call!(
                        crate::ai_queries::FAMILY,
                        0x008d_6f30,
                        crate::ai_queries::queries::word_at_40(e, crate::word_as(center))
                    );
                    typed_call!(
                        FAMILY,
                        0x0081_7b90,
                        magic_caster_do_explosion(
                            e,
                            this,
                            x,
                            y,
                            z,
                            location,
                            spell,
                            explosion,
                            list.addr(),
                            1.0,
                            1.0
                        )
                    );
                    if av_setting != 0
                        && typed_call!(
                            crate::forms::FAMILY,
                            0x0048_cee0,
                            crate::forms::component_parts::string_part_length(
                                e,
                                crate::word_as(av_setting.wrapping_add(0x18))
                            )
                        ) != 0
                    {
                        area_effect_shader(e, center, av_setting, explosion, [x, y, z]);
                    }
                } else if e.vcall(center, 0x100, &[]).bool() && touch_effect != 0 {
                    let setting = typed_call!(
                        crate::scene::FAMILY,
                        0x0082_5c00,
                        crate::scene::frame::word_at_14(e, crate::word_as(touch_effect))
                    );
                    if typed_call!(
                        crate::dispatch::FAMILY,
                        0x0040_3e60,
                        crate::dispatch::forward::effectitem_forward(
                            e,
                            crate::word_as(setting),
                            0x2000_0000u32
                        )
                    ) {
                        let target = if center != 0 {
                            center.wrapping_add(0x94)
                        } else {
                            0
                        };
                        if typed_call!(
                            FAMILY,
                            0x0081_7970,
                            magic_caster_check_will_kill(e, this, target, spell)
                        ) {
                            let cost = x87_store32(f64::from(engine_core::typed_call!(
                                crate::magic::FAMILY,
                                0x0040_3f00,
                                crate::magic::effect_processing::effect_item_get_raw_cost(
                                    e,
                                    crate::word_as(touch_effect)
                                )
                            )));
                            typed_call!(
                                FAMILY,
                                0x0081_8310,
                                magic_caster_explode_actor(
                                    e,
                                    this,
                                    center,
                                    x,
                                    y,
                                    z,
                                    touch_effect,
                                    f32::from_bits(cost)
                                )
                            );
                        }
                    }
                }
            });
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
        if typed_call!(
            crate::magic::FAMILY,
            0x0040_5f30,
            crate::magic::effect_item_list::has_target_effect(
                e,
                crate::word_as(spell.wrapping_add(0xc))
            )
        ) {
            typed_call!(FAMILY, 0x0081_8610, magic_caster_fire_projectile(e, this));
        } else if hit
            && actor != 0
            && (e.vcall(spell, 0x18, &[]).u32() == 0 || e.vcall(spell, 0x18, &[]).u32() == 5)
        {
            let skill = e
                .call(GET_ASSOCIATED_SKILL, &args![spell.wrapping_add(0xc)])
                .u32();
            e.vcall(actor, 0x480, &args![skill, 1u32, 0.0f32.to_bits()]);
        }
        if release_model
            && av_setting != 0
            && typed_call!(
                crate::forms::FAMILY,
                0x0048_cee0,
                crate::forms::component_parts::string_part_length(
                    e,
                    crate::word_as(av_setting.wrapping_add(0x18))
                )
            ) != 0
        {
            let model = e.vcall(av_setting.wrapping_add(0x18), 0x14, &[]).u32();
            let loader = e.global::<u32>(0x011c_3b3c);
            typed_call!(crate::cell_refs::FAMILY, 0x0044_5300, crate::cell_refs::reference_updates::model_loader_release_model(e, crate::word_as(loader), crate::word_as(model), 0u8, crate::word_as(1u32)); words loader, model, 0u32, 1u32);
        }
        e.vcall(this.addr(), 0x40, &args![0u32]);
        e.vcall(this.addr(), 0x48, &args![0u32]);
        typed_call!(FAMILY, 0x0081_8af0, fn_00818af0(e, this, 0, 0));
        if is_alchemy && actor != 0 {
            let alchemy = rtti_cast(e, spell, TYPE_MAGIC_ITEM, TYPE_ALCHEMY_ITEM);
            if alchemy != 0 {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0082_4e70,
                    crate::magic::magic_target::check_addiction(
                        e,
                        crate::word_as(actor.wrapping_add(0x94)),
                        crate::word_as(alchemy)
                    )
                );
            }
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0046_ffb0,
            crate::scene::containers::list_destruct(e, crate::word_as(list))
        );
    });
}

/// `FindTargets`' explosion effect shader: the direction from the
/// center's angles, the shader started at `position` with the effect
/// setting's model, the `SpecialIdle_AreaEffect` idle, and the shader
/// node scaled by the explosion's area times `fMagicAreaScale` within
/// `fMagicAreaScaleMin`..`fMagicAreaScaleMax`.
fn area_effect_shader(
    e: &mut Engine,
    center: u32,
    av_setting: u32,
    explosion: u32,
    position: [u32; 3],
) {
    e.with_stack(0xc, |e, direction| {
        let angles = typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, crate::word_as(center))
        );
        let negated = x87_quiet_bits(e.mem.u32(angles)) ^ 0x8000_0000;
        let first = x87_store32(f64::from(typed_call!(
            crate::dispatch::FAMILY,
            0x005b_9e80,
            crate::dispatch::forward::tesscriptfunctions_forward(e, crate::word_as(negated))
        )));
        let angles = typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, crate::word_as(center))
        );
        let negated = x87_quiet_bits(e.mem.u32(angles)) ^ 0x8000_0000;
        let second = f64::from(typed_call!(
            crate::dispatch::FAMILY,
            0x005c_53d0,
            crate::dispatch::forward::tesscriptfunctions_forward_ring_y(e, crate::word_as(negated))
        ));
        let second = x87_store32(-second);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, direction, second, first, 0.0f32.to_bits())
        );
        let model = e.vcall(av_setting.wrapping_add(0x18), 0x14, &[]).u32();
        let location = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(center))
        );
        let dx = e.mem.u32(direction.addr());
        let dy = e.mem.u32(direction.addr() + 4);
        let dz = e.mem.u32(direction.addr() + 8);
        let one = 1.0f32.to_bits();
        let shader = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_90b0,
            crate::magic::effect_updates::create_particle(
                e,
                crate::word_as(location),
                crate::word_as(one),
                crate::word_as(model),
                crate::word_as(dx),
                crate::word_as(dy),
                crate::word_as(dz),
                crate::word_as(position[0]),
                crate::word_as(position[1]),
                crate::word_as(position[2]),
                crate::word_as(one),
                crate::word_as(7u32),
                crate::word_as(0u32)
            )
        ))
        .u32();
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_9920,
            crate::magic::temp_effects::bs_temp_effect_particle_play_sequence(
                e,
                crate::word_as(shader),
                crate::word_as(TEXT_SPECIAL_IDLE_AREA_EFFECT)
            )
        );
        if typed_call!(
            crate::animation::FAMILY,
            0x0049_0e40,
            crate::animation::anim_object::idle_sequence(e, crate::word_as(shader))
        )
        .addr()
            != 0
        {
            let area = typed_call!(
                crate::magic::FAMILY,
                0x0040_4420,
                crate::magic::operations::effect_item_get_area(e, crate::word_as(explosion))
            );
            let scale = setting_value(e, AREA_SCALE);
            let mut size = x87_store32(x87_mul(x87_load32(scale), f64::from(area)));
            let maximum = setting_value(e, AREA_SCALE_MAX);
            // `FCOMPP; TEST AH,5; JP`: clamped when the maximum is below.
            if x87_load32(maximum) < x87_m32(size) {
                size = x87_quiet_bits(setting_value(e, AREA_SCALE_MAX));
            } else {
                let minimum = setting_value(e, AREA_SCALE_MIN);
                // `TEST AH,0x41; JNZ`: raised when the minimum is above.
                if x87_load32(minimum) > x87_m32(size) {
                    size = x87_quiet_bits(setting_value(e, AREA_SCALE_MIN));
                }
            }
            let node = typed_call!(
                crate::animation::FAMILY,
                0x0049_0e40,
                crate::animation::anim_object::idle_sequence(e, crate::word_as(shader))
            )
            .addr();
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0490,
                crate::animation::bone::set_scale(e, crate::word_as(node), crate::word_as(size))
            );
        }
    });
}

// Typed from 00816f10
#[allow(clippy::too_many_arguments)]
pub fn magic_caster_find_targets_in_area(
    e: &mut Engine,
    this: Ptr,
    spell: u32,
    effect: u32,
    location: u32,
    x: u32,
    y: u32,
    z: u32,
    touch_target: u32,
    projectile: u32,
    list: u32,
    found: u32,
    scale: f32,
) {
    if location == 0 {
        return;
    }
    let item = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect));
    let mut area = typed_call!(
        crate::magic::FAMILY,
        0x0040_4420,
        crate::magic::operations::effect_item_get_area(e, crate::word_as(item))
    );
    if area <= 0 {
        return;
    }
    let factor = x87_mul(setting_load(e, AREA_FACTOR), x87_m32(scale.to_bits()));
    area = ftol(e, factor).wrapping_mul(area);
    let actor = actor_of(e, this);
    let mut already_found = e.mem.u8(found) != 0;
    e.with_stack(0x0c, |e, point| {
        let point = point.addr();
        for (i, word) in [x, y, z].iter().enumerate() {
            let at = u32::try_from(i).expect("three words");
            e.mem.set_u32(point.wrapping_add(4 * at), *word);
        }
        let mut node = list;
        while node != 0 {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(item) == 0 {
                return;
            }
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let reference = e.mem.u32(item);
            if reference != 0 {
                let target = e.vcall(reference, 0x19c, &[]).u32();
                let target_actor = if target != 0 {
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0082_2b40,
                        crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
                    )
                } else {
                    0
                };
                let is_caster = actor != 0 && target_actor == actor;
                if target != 0
                    && !is_caster
                    && target != touch_target
                    && e.vcall(reference, 0x1d0, &[]).u32() != 0
                {
                    let distance = x87_store32(f64::from(typed_call!(
                        crate::refr_3d::FAMILY,
                        0x0057_2380,
                        crate::refr_3d::queries::fn_00572380(
                            e,
                            crate::word_as(reference),
                            crate::word_as(point)
                        )
                    )));
                    // FCOMPP (the distance against the area) / TEST AH,0x41 / JP: within
                    // when below or equal.
                    let within = x87_load32(distance) <= f64::from(area);
                    if within
                        && !(target_actor != 0
                            && (typed_call!(
                                crate::ai::FAMILY,
                                0x008a_ce90,
                                crate::ai::actor_life_state::is_ghost(
                                    e,
                                    crate::word_as(target_actor)
                                )
                            ) != 0))
                        && (projectile == 0
                            || e.vcall(projectile, 0x318, &args![target, effect]).bool())
                        && typed_call!(
                            FAMILY,
                            0x0081_7940,
                            fn_00817940(e, this, target, x, y, z, spell, effect, 1)
                        ) & 0xff
                            != 0
                    {
                        if projectile != 0 {
                            e.vcall(projectile, 0x308, &args![target, effect]);
                        }
                        if touch_target == 0 && !already_found && actor != 0 {
                            let kind = e.vcall(spell, 0x18, &[]).u32();
                            if kind == 0 || e.vcall(spell, 0x18, &[]).u32() == 5 {
                                already_found = true;
                                e.mem.set_u8(found, 1);
                                let skill = e
                                    .call(GET_ASSOCIATED_SKILL, &args![spell.wrapping_add(0xc)])
                                    .u32();
                                e.vcall(actor, 0x480, &args![skill, 1u32, 0.0f32]);
                            }
                        }
                    }
                }
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    });
}

// Typed from 00817160
#[allow(clippy::too_many_arguments)]
pub fn magic_caster_find_targets_ov2(
    e: &mut Engine,
    this: Ptr,
    spell: u32,
    location: u32,
    x: u32,
    y: u32,
    z: u32,
    projectile: u32,
    reference: u32,
    _unused_8: u32,
    effectiveness: f32,
    scale: f32,
) {
    let base = this.addr();
    let mut entry = if spell != 0 {
        spell.wrapping_add(0xc)
    } else {
        0
    };
    let factor = if e.vcall(spell, 0x18, &[]).u32() == 0 {
        x87_store32(e.vcall(base, 0x3c, &args![0u32, 0.0f32]).f64())
    } else {
        1.0f32.to_bits()
    };
    let factor = x87_store32(x87_mul(
        x87_load32(factor),
        x87_m32(effectiveness.to_bits()),
    ));
    let costliest = e
        .call(
            GET_COSTLIEST_EFFECT,
            &args![spell.wrapping_add(0xc), 2u32, 0u32],
        )
        .u32();
    e.with_stack(0x10, |e, locals| {
        let list = locals.addr();
        let found = list.wrapping_add(8);
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(list))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
        typed_call!(
            FAMILY,
            0x0081_8ce0,
            fn_00818ce0(e, this, spell, 2, x, y, z, list)
        );
        e.mem.set_u8(found, 0);
        while entry != 0 {
            let item_slot = typed_call!(
                leaf::FAMILY,
                0x0068_15c0,
                leaf::same_word(e, entry.wrapping_add(4))
            );
            let item = e.mem.u32(item_slot);
            if item != 0 && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item)) == 2 {
                let effect = e.vcall(base, 0x4c, &args![spell, item, 0u32]).u32();
                if item != costliest {
                    flag_secondary(e, effect);
                }
                typed_call!(
                    crate::magic::FAMILY,
                    0x0080_4bc0,
                    crate::magic::active_effect::active_effect_adjust_effectiveness(
                        e,
                        crate::word_as(effect),
                        crate::word_as(x87_quiet_bits(factor))
                    )
                );
                if reference != 0
                    && e.vcall(reference, 0x19c, &[]).u32() != 0
                    && reference != e.vcall(base, 0x2c, &[]).u32()
                {
                    let accepted = projectile == 0 || {
                        let target = e.vcall(reference, 0x19c, &[]).u32();
                        e.vcall(projectile, 0x318, &args![target, effect]).bool()
                    };
                    if accepted {
                        let target = e.vcall(reference, 0x19c, &[]).u32();
                        if typed_call!(
                            FAMILY,
                            0x0081_7940,
                            fn_00817940(e, this, target, x, y, z, spell, effect, 0)
                        ) & 0xff
                            != 0
                        {
                            let caster = typed_call!(
                                crate::ai::FAMILY,
                                0x0091_85e0,
                                crate::ai::operations::middlehighprocess_get_u32(
                                    e,
                                    crate::word_as(projectile)
                                )
                            );
                            let actor = if caster != 0 {
                                actor_of(e, Ptr::new(caster))
                            } else {
                                0
                            };
                            let advance = if actor != 0
                                && e.mem.u8(found) == 0
                                && e.vcall(spell, 0x18, &[]).u32() == 0
                            {
                                true
                            } else {
                                e.vcall(spell, 0x18, &[]).u32() == 5
                            };
                            if advance {
                                e.mem.set_u8(found, 1);
                                let skill = e
                                    .call(GET_ASSOCIATED_SKILL, &args![spell.wrapping_add(0xc)])
                                    .u32();
                                e.vcall(actor, 0x480, &args![skill, 1u32, 0.0f32]);
                            }
                        }
                    }
                }
                let target = if reference != 0 {
                    e.vcall(reference, 0x19c, &[]).u32()
                } else {
                    0
                };
                typed_call!(
                    FAMILY,
                    0x0081_6f10,
                    magic_caster_find_targets_in_area(
                        e,
                        this,
                        spell,
                        effect,
                        location,
                        x,
                        y,
                        z,
                        target,
                        projectile,
                        list,
                        found,
                        f32::from_bits(x87_quiet_bits(scale.to_bits()))
                    )
                );
                if effect != 0 {
                    e.vcall(effect, 0, &args![1u32]);
                }
            }
            let next = typed_call!(
                leaf::FAMILY,
                0x0072_6070,
                leaf::word_at_4(e, entry.wrapping_add(4))
            );
            entry = if next != 0 { next.wrapping_sub(4) } else { 0 };
        }
        let form = typed_call!(
            crate::forms::FAMILY,
            0x004f_d400,
            crate::forms::fields::read_u32_at_a0(e, crate::word_as(projectile))
        );
        let no_explosion = typed_call!(
            crate::magic::FAMILY,
            0x0040_86a0,
            crate::magic::effect_setting::flag_pair(e, crate::word_as(form))
        ) == 3;
        let area_effect = e
            .call(
                GET_COSTLIEST_EFFECT,
                &args![spell.wrapping_add(0xc), 2u32, 1u32],
            )
            .u32();
        if !no_explosion {
            if area_effect != 0 {
                typed_call!(
                    FAMILY,
                    0x0081_7b90,
                    magic_caster_do_explosion(
                        e,
                        this,
                        x,
                        y,
                        z,
                        location,
                        spell,
                        area_effect,
                        list,
                        f32::from_bits(x87_quiet_bits(effectiveness.to_bits())),
                        f32::from_bits(x87_quiet_bits(scale.to_bits()))
                    )
                );
            } else if reference != 0 && e.vcall(reference, 0x100, &[]).bool() && costliest != 0 {
                let setting = typed_call!(
                    crate::scene::FAMILY,
                    0x0082_5c00,
                    crate::scene::frame::word_at_14(e, crate::word_as(costliest))
                );
                if typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_3e60,
                    crate::dispatch::forward::effectitem_forward(
                        e,
                        crate::word_as(setting),
                        0x2000_0000u32
                    )
                ) {
                    let target = if reference != 0 {
                        reference.wrapping_add(0x94)
                    } else {
                        0
                    };
                    if typed_call!(
                        FAMILY,
                        0x0081_7970,
                        magic_caster_check_will_kill(e, this, target, spell)
                    ) {
                        let cost = x87_store32(f64::from(engine_core::typed_call!(
                            crate::magic::FAMILY,
                            0x0040_3f00,
                            crate::magic::effect_processing::effect_item_get_raw_cost(
                                e,
                                crate::word_as(costliest)
                            )
                        )));
                        typed_call!(
                            FAMILY,
                            0x0081_8310,
                            magic_caster_explode_actor(
                                e,
                                this,
                                reference,
                                x,
                                y,
                                z,
                                costliest,
                                f32::from_bits(cost)
                            )
                        );
                    }
                }
            }
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0046_ffb0,
            crate::scene::containers::list_destruct(e, crate::word_as(list))
        );
    });
}

/// [`magic_caster_get_touch_target`]'s test of one candidate against the best so far.
#[allow(clippy::too_many_arguments)]
fn consider_touch_candidate(
    e: &mut Engine,
    actor: u32,
    caster: u32,
    candidate: u32,
    reach: u32,
    best: &mut u32,
    best_distance: &mut u32,
) {
    let distance = e
        .call(
            DISTANCE_BETWEEN_FACING_ACTORS,
            &args![caster, candidate, 0u32],
        )
        .f64();
    // FCOMPP / TEST AH,1 / JNZ: on when the reach is not below (ordered).
    if !(x87_load32(reach) >= distance) {
        return;
    }
    e.with_stack(4, |e, out| {
        e.mem
            .set_u32(out.addr(), x87_quiet_bits(e.mem.u32(FLOAT_MAX)));
        let reaches = if actor != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x009a_6ae0,
                crate::ai::combat_utilities::facing::is_target_in_hit_cone(
                    e,
                    crate::word_as(actor),
                    crate::word_as(candidate),
                    crate::word_as(out)
                )
            )
        } else {
            true
        };
        let measured = e.mem.u32(out.addr());
        if reaches && x87_load32(*best_distance) >= x87_load32(measured) {
            *best = candidate;
            *best_distance = x87_quiet_bits(measured);
        }
    });
}

// Typed from 00817620
pub fn magic_caster_get_touch_target(e: &mut Engine, this: Ptr) -> u32 {
    let actor = actor_of(e, this);
    let reach = if actor != 0 {
        let own = e.vcall(actor, 0x380, &[]).f64();
        let scale = f64::from(typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7400,
            crate::cell_refs::refr_ownership::scale(e, crate::word_as(actor))
        ));
        x87_store32(x87_mul(scale, own))
    } else {
        x87_store32(setting_load(e, DEFAULT_TOUCH_SETTING))
    };
    let caster = if actor != 0 {
        actor
    } else {
        e.vcall(this.addr(), 0x2c, &[]).u32()
    };
    let mut best = 0u32;
    let mut best_distance = x87_quiet_bits(e.mem.u32(FLOAT_MAX));
    let player = e.mem.u32(PLAYER);
    consider_touch_candidate(
        e,
        actor,
        caster,
        player,
        reach,
        &mut best,
        &mut best_distance,
    );
    let actors = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(PROCESS_LISTS))
    );
    let mut index = 0u32;
    while index
        < typed_call!(
            crate::process::FAMILY,
            0x005b_e5c0,
            crate::process::array::level_tail(e, crate::word_as(actors), 0u32)
        )
    {
        let item = typed_call!(
            crate::dispatch::FAMILY,
            0x0096_8670,
            crate::dispatch::refs::array_item(e, crate::word_as(actors), crate::word_as(index))
        );
        let mut candidate = if item != 0 && e.vcall(item, 0x100, &[]).bool() {
            item
        } else {
            0
        };
        let mut node = 0u32;
        while candidate != 0 {
            if candidate != caster
                && !e.vcall(candidate, 0x22c, &args![0u32]).bool()
                && e.vcall(candidate, 0x1d0, &[]).u32() != 0
            {
                consider_touch_candidate(
                    e,
                    actor,
                    caster,
                    candidate,
                    reach,
                    &mut best,
                    &mut best_distance,
                );
            }
            candidate = next_live_character(e, &mut node);
        }
        index = index.wrapping_add(1);
    }
    if best != 0 {
        best.wrapping_add(0x94)
    } else {
        0
    }
}

/// The exe's walk to the next `Character` of a list whose process is idle; the list starts
/// empty in both callers, so it answers null at once.
fn next_live_character(e: &mut Engine, node: &mut u32) -> u32 {
    if *node == 0 {
        return 0;
    }
    let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, *node));
    if e.mem.u32(item) == 0 {
        return 0;
    }
    let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, *node));
    let reference = e.mem.u32(item);
    let mut candidate = rtti_cast(e, reference, TYPE_ACTOR, TYPE_CHARACTER);
    *node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, *node));
    while candidate != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, candidate));
        if process != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, candidate));
            if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0 {
                return candidate;
            }
        }
        candidate = 0;
        if *node != 0 {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, *node));
            let reference = e.mem.u32(item);
            candidate = rtti_cast(e, reference, TYPE_ACTOR, TYPE_CHARACTER);
        }
        if *node != 0 {
            *node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, *node));
        }
    }
    0
}

// Typed from 00818ce0
#[allow(clippy::too_many_arguments)]
pub fn fn_00818ce0(
    e: &mut Engine,
    this: Ptr,
    spell: u32,
    range: u32,
    x: u32,
    y: u32,
    z: u32,
    list: u32,
) {
    if list == 0 {
        return;
    }
    let mut largest = 0i32;
    let mut entry = if spell != 0 {
        spell.wrapping_add(0xc)
    } else {
        0
    };
    while entry != 0
        && !typed_call!(
            leaf::FAMILY,
            0x0082_56d0,
            leaf::both_words_zero(e, entry.wrapping_add(4))
        )
    {
        let item_slot = typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, entry.wrapping_add(4))
        );
        let item = e.mem.u32(item_slot);
        if item != 0
            && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item)) == range
            && typed_call!(
                crate::magic::FAMILY,
                0x0040_4420,
                crate::magic::operations::effect_item_get_area(e, crate::word_as(item))
            ) > largest
        {
            largest = typed_call!(
                crate::magic::FAMILY,
                0x0040_4420,
                crate::magic::operations::effect_item_get_area(e, crate::word_as(item))
            );
        }
        let next = typed_call!(
            leaf::FAMILY,
            0x0072_6070,
            leaf::word_at_4(e, entry.wrapping_add(4))
        );
        entry = if next != 0 { next.wrapping_sub(4) } else { 0 };
    }
    if largest == 0 {
        return;
    }
    let spell_item = rtti_cast(e, spell, TYPE_MAGIC_ITEM, TYPE_SPELL_ITEM);
    let no_sight = spell_item != 0
        && typed_call!(
            crate::magic::FAMILY,
            0x0040_e210,
            crate::magic::methods::spellitem_get_offset(e, crate::word_as(spell_item), 0x10u32)
        );
    let radius = x87_store32(x87_mul(setting_load(e, AREA_FACTOR), f64::from(largest)));
    let caster_actor = actor_of(e, this);
    let actors = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(PROCESS_LISTS))
    );
    e.with_stack(0x10, |e, locals| {
        let point = locals.addr();
        let slot = point.wrapping_add(0xc);
        for (i, word) in [x, y, z].iter().enumerate() {
            let at = u32::try_from(i).expect("three words");
            e.mem.set_u32(point.wrapping_add(4 * at), *word);
        }
        let mut index = 0u32;
        while index
            < typed_call!(
                crate::process::FAMILY,
                0x005b_e5c0,
                crate::process::array::level_tail(e, crate::word_as(actors), 0u32)
            )
        {
            let mut item = typed_call!(
                crate::dispatch::FAMILY,
                0x0096_8670,
                crate::dispatch::refs::array_item(e, crate::word_as(actors), crate::word_as(index))
            );
            let mut node = 0u32;
            while item != 0 {
                let target = e.vcall(item, 0x19c, &[]).u32();
                let actor = rtti_cast(e, item, TYPE_MOBILE_OBJECT, TYPE_ACTOR);
                let is_caster = caster_actor != 0 && actor == caster_actor;
                if target != 0 && !is_caster && e.vcall(item, 0x1d0, &[]).u32() != 0 {
                    let distance = x87_store32(f64::from(typed_call!(
                        crate::refr_3d::FAMILY,
                        0x0057_2380,
                        crate::refr_3d::queries::fn_00572380(
                            e,
                            crate::word_as(item),
                            crate::word_as(point)
                        )
                    )));
                    // FCOMPP (the radius against the distance) / TEST AH,1 / JNZ: on when
                    // not below.
                    if x87_load32(radius) >= x87_load32(distance)
                        && !(actor != 0
                            && (typed_call!(
                                crate::ai::FAMILY,
                                0x008a_ce90,
                                crate::ai::actor_life_state::is_ghost(e, crate::word_as(actor))
                            ) != 0))
                        && (no_sight
                            || typed_call!(
                                FAMILY,
                                0x0081_90d0,
                                magic_caster_run_explosion_los_pick(e, this, x, y, z, actor)
                            ))
                    {
                        e.mem.set_u32(slot, actor);
                        crate::forms::unplaced_a_005::prepend(e, list, slot);
                    }
                }
                item = next_live_character(e, &mut node);
            }
            index = index.wrapping_add(1);
        }
        let player = e.mem.u32(PLAYER);
        if player == caster_actor || e.vcall(player, 0x1d0, &[]).u32() == 0 {
            return;
        }
        let player = e.mem.u32(PLAYER);
        let distance = x87_store32(f64::from(typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_2380,
            crate::refr_3d::queries::fn_00572380(e, crate::word_as(player), crate::word_as(point))
        )));
        if !(x87_load32(radius) >= x87_load32(distance)) {
            return;
        }
        let player = e.mem.u32(PLAYER);
        if (typed_call!(
            crate::ai::FAMILY,
            0x008a_ce90,
            crate::ai::actor_life_state::is_ghost(e, crate::word_as(player))
        ) != 0)
        {
            return;
        }
        let player = e.mem.u32(PLAYER);
        if no_sight
            || typed_call!(
                FAMILY,
                0x0081_90d0,
                magic_caster_run_explosion_los_pick(e, this, x, y, z, player)
            )
        {
            let player = e.mem.u32(PLAYER);
            e.mem.set_u32(slot, player);
            crate::forms::unplaced_a_005::prepend(e, list, slot);
        }
    });
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0081_5d00,
            magic_caster_find_targets(Ptr, f32, u32, u8, f32, u8)
        ),
        entry!(
            0x0081_6f10,
            magic_caster_find_targets_in_area(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, f32
            )
        ),
        entry!(
            0x0081_7160,
            magic_caster_find_targets_ov2(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, f32, f32)
        ),
        entry!(0x0081_7620, magic_caster_get_touch_target(Ptr) -> u32),
        entry!(0x0081_8ce0, fn_00818ce0(Ptr, u32, u32, u32, u32, u32, u32)),
    ]
}
