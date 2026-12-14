//! `ChameleonEffect` (the Xbox PDB unit `fallout shared/magic/chameleoneffect`, translated in
//! `chameleoneffect.rs`), native: the effect that fades its target by its modified value, with
//! its constructor and copy, start, finish, load and revert forms, and the alpha setting they
//! share.
//!
//! **Native.** Calls into this family go through `typed_call!`; the `ValueModifierEffect` base
//! methods, the actor's vtable slots, the float helpers and the settings stay by address.
//!
//! **Floats.** Every x87 step is computed at the running thread's precision (engine-core's x87
//! helpers), each stored as a float where the exe stores one.

use super::calm_effect::target_actor;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_div, x87_load32, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `ChameleonEffect`'s vtable (stored by its constructor).
const CHAMELEON_EFFECT_VTABLE: u32 = 0x0107_994c;
/// `ValueModifierEffect::Start` (`0082c000`).
const VALUE_MODIFIER_EFFECT_START: u32 = 0x0082_c000;
/// `ValueModifierEffect::Finish` (`0082c810`).
const VALUE_MODIFIER_EFFECT_FINISH: u32 = 0x0082_c810;
/// `ValueModifierEffect::FinishInitLoadGame` (`0082cd10`, thiscall: one word).
const VALUE_MODIFIER_EFFECT_FINISH_INIT_LOAD_GAME: u32 = 0x0082_cd10;
/// `00404010` (cdecl: two `float`s, returns `ST0`): the larger (`FCOMPP` order kept by the
/// callee).
const FLOAT_MAX: u32 = 0x0040_4010;
/// `004b3ab0` (cdecl: five `float`s, returns `ST0`): maps a value between two ranges.
const REMAP: u32 = 0x004b_3ab0;
/// `100.0` (`double`, `01017a40`).
const HUNDRED: u32 = 0x0101_7a40;
/// `0.0` (`double`, `01012060`).
const ZERO: u32 = 0x0101_2060;

/// The actor value the effect modifies, as a fraction: slot +0xc of the actor's object at
/// +0xa4 with the effect's +0x48 word, divided by 100 (`FDIV`, `FSTP float`), then at least
/// 0 (`00404010`) and at most 1 (`0040ebd0`), stored as a `float`.
fn clamped_fraction(e: &mut Engine, this: u32, actor: u32) -> u32 {
    let value_index = e.mem.u32(this + 0x48);
    let value = e.vcall(actor + 0xa4, 0xc, &args![value_index]).f64();
    let hundred: f64 = e.global(HUNDRED);
    let fraction = x87_store32(x87_div(value, hundred));
    let at_least = e
        .call(FLOAT_MAX, &args![0.0f32, x87_quiet_bits(fraction)])
        .f64();
    let at_least = x87_store32(at_least);
    let clamped = f64::from(typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(e, 1.0f32, crate::word_as(at_least))
    ));
    x87_store32(clamped)
}

/// Sets the actor's alpha (slot +0x384 with 1 and the alpha) from `visibility`: it maps
/// `visibility` from (0, 1) to the two settings' range (`0040df50`, `0040df70`;
/// `004b3ab0`), each stored as a `float`.
fn set_alpha_for(e: &mut Engine, actor: u32, visibility: u32) {
    let low = x87_store32(typed_call!(crate::magic::FAMILY, 0x0040_df50, crate::magic::components::query_float_setting(e); registers ).f64());
    let high = x87_store32(typed_call!(crate::magic::FAMILY, 0x0040_df70, crate::magic::components::query_float_setting_2(e); registers ).f64());
    let alpha = e
        .call(
            REMAP,
            &args![high, low, 0.0f32, 1.0f32, x87_quiet_bits(visibility)],
        )
        .f64();
    let alpha = x87_store32(alpha);
    e.vcall(actor, 0x384, &args![1u32, x87_quiet_bits(alpha)]);
}

/// The fading the starts and loads do: slot +0x41c of the actor with 1.0, then the alpha
/// for `1 - clamped_fraction`.
fn fade(e: &mut Engine, this: u32, actor: u32) {
    e.vcall(actor, 0x41c, &args![1.0f32]);
    let fraction = clamped_fraction(e, this, actor);
    let visibility = x87_store32(x87_sub(1.0, x87_load32(fraction)));
    set_alpha_for(e, actor, visibility);
}

// Typed from 0080acf0
/// Unnamed (`chameleoneffect`; thiscall, three words): the `ChameleonEffect`
/// constructor: the `ValueModifierEffect` part (`0082ba60` with the three words), then its
/// vtable; returns `this`.
pub fn fn_0080acf0(e: &mut Engine, this: Ptr, caster: u32, spell: u32, item: u32) -> u32 {
    typed_call!(
        crate::magic::FAMILY,
        0x0082_ba60,
        crate::magic::value_modifier_effect::value_modifier_effect_construct(
            e,
            crate::word_as(this),
            crate::word_as(caster),
            crate::word_as(spell),
            crate::word_as(item)
        )
    );
    e.mem.set_u32(this.addr(), CHAMELEON_EFFECT_VTABLE);
    this.addr()
}

// Typed from 0080ad20
/// `ChameleonEffect::Copy` (Xbox PDB): a new 0x4c-byte effect (`operator new`, then
/// `0080acf0` with the caster +0x28, spell +8 and effect item +0xc; null when the
/// allocation fails), given this effect's data through `CopyData` (slot +0x44); returns it.
pub fn chameleon_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x4cu32)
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
            FAMILY,
            0x0080_acf0,
            fn_0080acf0(e, Ptr::new(block), caster, spell, item)
        )
    };
    e.vcall(this.addr(), 0x44, &args![copy]);
    copy
}

// Typed from 0080add0
pub fn chameleon_effect_start(e: &mut Engine, this: Ptr) {
    let actor = target_actor(e, this.addr());
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082c000, crate::magic::effect_updates::value_modifier_effect_start(e, crate::word_as(this)); registers this);
    if actor == 0 {
        return;
    }
    if typed_call!(
        crate::scripts::FAMILY,
        0x005b_9b00,
        crate::scripts::methods::tesscriptfunctions_test_limit(e)
    ) {
        fade(e, this.addr(), actor);
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x008c_4640,
            crate::ai::actor_magic::update_alpha(e, crate::word_as(actor))
        );
    }
}

// Typed from 0080aef0
pub fn chameleon_effect_finish(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082c810, crate::magic::effect_updates::value_modifier_effect_finish(e, crate::word_as(this)); registers this);
    let actor = target_actor(e, this.addr());
    if actor == 0 {
        return;
    }
    if !typed_call!(
        crate::scripts::FAMILY,
        0x005b_9b00,
        crate::scripts::methods::tesscriptfunctions_test_limit(e)
    ) {
        typed_call!(
            crate::ai::FAMILY,
            0x008c_4640,
            crate::ai::actor_magic::update_alpha(e, crate::word_as(actor))
        );
        return;
    }
    let fraction = clamped_fraction(e, this.addr(), actor);
    let zero: f64 = e.global(ZERO);
    // FCOMP; TEST AH,0x41; JNZ: the fade only when above 0.
    if x87_load32(fraction) > zero {
        let hundred: f64 = e.global(HUNDRED);
        let scaled = x87_div(x87_load32(fraction), hundred);
        let visibility = x87_store32(x87_sub(1.0, scaled));
        set_alpha_for(e, actor, visibility);
    } else {
        e.vcall(actor, 0x384, &args![1u32, 0.0f32]);
        typed_call!(
            crate::ai::FAMILY,
            0x008c_4640,
            crate::ai::actor_magic::update_alpha(e, crate::word_as(actor))
        );
    }
}

// Typed from 0080b040
/// Unnamed (`chameleoneffect`; cdecl, three words): a new 0x4c-byte `ChameleonEffect`
/// (`0080acf0` with the three words; null when the allocation fails).
pub fn fn_0080b040(e: &mut Engine, caster: u32, spell: u32, item: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x4cu32)
    )
    .addr();
    if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0080_acf0,
            fn_0080acf0(e, Ptr::new(block), caster, spell, item)
        )
    }
}

// Typed from 0080b0c0
pub fn chameleon_effect_finish_init_load_game(e: &mut Engine, this: Ptr, actor: u32) {
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082cd10, crate::magic::effect_updates::value_modifier_effect_finish_init_load_game(e, crate::word_as(this), crate::word_as(actor)); registers this, actor);
    if typed_call!(
        crate::scripts::FAMILY,
        0x005b_9b00,
        crate::scripts::methods::tesscriptfunctions_test_limit(e)
    ) {
        fade(e, this.addr(), actor);
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x008c_4640,
            crate::ai::actor_magic::update_alpha(e, crate::word_as(actor))
        );
    }
}

// Typed from 0080b1b0
pub fn chameleon_effect_revert(e: &mut Engine, this: Ptr, actor: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(actor))
    );
    if typed_call!(
        crate::scripts::FAMILY,
        0x005b_9b00,
        crate::scripts::methods::tesscriptfunctions_test_limit(e)
    ) {
        e.vcall(actor, 0x384, &args![1u32, 0.0f32]);
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x008c_4640,
            crate::ai::actor_magic::update_alpha(e, crate::word_as(actor))
        );
    }
}

// Typed from 0080b200
pub fn chameleon_effect_finish_load_game(e: &mut Engine, this: Ptr, argument: u32) {
    let actor = e.vcall(argument, 0xc, &[]).u32();
    typed_call!(
        crate::magic::FAMILY,
        0x0080_67b0,
        crate::magic::active_effect::active_effect_finish_load_game(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    if e.mem.u8(this.addr() + 0x10) == 0 {
        return;
    }
    if typed_call!(
        crate::scripts::FAMILY,
        0x005b_9b00,
        crate::scripts::methods::tesscriptfunctions_test_limit(e)
    ) {
        fade(e, this.addr(), actor);
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x008c_4640,
            crate::ai::actor_magic::update_alpha(e, crate::word_as(actor))
        );
    }
}

// Typed from 0080b310
pub fn chameleon_effect_revert_ov2(e: &mut Engine, this: Ptr, argument: u32) {
    let actor = e.vcall(argument, 0xc, &[]).u32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(argument))
    );
    if typed_call!(
        crate::scripts::FAMILY,
        0x005b_9b00,
        crate::scripts::methods::tesscriptfunctions_test_limit(e)
    ) {
        e.vcall(actor, 0x384, &args![1u32, 0.0f32]);
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x008c_4640,
            crate::ai::actor_magic::update_alpha(e, crate::word_as(actor))
        );
    }
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_acf0, fn_0080acf0(Ptr, u32, u32, u32) -> u32),
        entry!(0x0080_ad20, chameleon_effect_copy(Ptr) -> u32),
        entry!(0x0080_add0, chameleon_effect_start(Ptr)),
        entry!(0x0080_aef0, chameleon_effect_finish(Ptr)),
        entry!(0x0080_b040, fn_0080b040(u32, u32, u32) -> u32),
        entry!(
            0x0080_b0c0,
            chameleon_effect_finish_init_load_game(Ptr, u32)
        ),
        entry!(0x0080_b1b0, chameleon_effect_revert(Ptr, u32)),
        entry!(0x0080_b200, chameleon_effect_finish_load_game(Ptr, u32)),
        entry!(0x0080_b310, chameleon_effect_revert_ov2(Ptr, u32)),
    ]
}
