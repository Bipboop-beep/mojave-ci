//! `DetectLifeEffect` (the Xbox PDB unit `fallout shared/magic/detectlifeeffect`, translated in
//! `detectlifeeffect.rs`), native: the effect that shows living things, with its destructor and
//! scalar deleting destructor, its copy, start and finish (the last clearing the player's
//! detection).
//!
//! **Native.** Calls into this family go through `typed_call!`; the target's vtable slot and
//! the base-class methods stay by address.
//!
//! **Floats.** None.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `ValueModifierEffect::Start` (`0082c000`).
const VALUE_MODIFIER_EFFECT_START: u32 = 0x0082_c000;
/// `ValueModifierEffect::Finish` (`0082c810`).
const VALUE_MODIFIER_EFFECT_FINISH: u32 = 0x0082_c810;
/// `0059bb30` (thiscall): the effect's target (+0x24).
const EFFECT_TARGET: u32 = 0x0059_bb30;
/// The player pointer (`011dea3c`).
const PLAYER_POINTER: u32 = 0x011d_ea3c;

// Typed from 0080cd90
pub fn fn_0080cd90(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0107_9e7c);
    typed_call!(
        crate::magic::FAMILY,
        0x0080_d930,
        crate::magic::effect_classes::active_effect_destruct_forward(e, crate::word_as(this))
    );
}

// Typed from 0080cd60
/// `DetectLifeEffect::__scalar_deleting_destructor` (Xbox PDB): the destructor
/// (`0080cd90`), then `operator delete` when bit 0 of `flags` is set; returns `this`.
pub fn detect_life_effect_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0080_cd90, fn_0080cd90(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this.addr()
}

// Typed from 0080cdb0
pub fn detect_life_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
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
            crate::magic::FAMILY,
            0x0080_cd30,
            crate::magic::effect_classes::detect_life_effect_construct(
                e,
                crate::word_as(block),
                crate::word_as(caster),
                crate::word_as(spell),
                crate::word_as(item)
            )
        )
        .addr()
    };
    e.vcall(this.addr(), 0x44, &args![copy]);
    copy
}

/// `0080cec0` when the effect's target's reference (slot +4) is the player.
fn clear_for_the_player(e: &mut Engine, this: Ptr) {
    let target = e.call(EFFECT_TARGET, &args![this]).u32();
    if e.vcall(target, 4, &[]).u32() == e.global::<u32>(PLAYER_POINTER) {
        typed_call!(
            crate::magic::FAMILY,
            0x0080_cec0,
            crate::magic::hit_effects::clear_hit_flag(e)
        );
    }
}

// Typed from 0080ce60
pub fn detect_life_effect_start(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082c000, crate::magic::effect_updates::value_modifier_effect_start(e, crate::word_as(this)); registers this);
    clear_for_the_player(e, this);
}

// Typed from 0080d0e0
pub fn detect_life_effect_finish(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082c810, crate::magic::effect_updates::value_modifier_effect_finish(e, crate::word_as(this)); registers this);
    clear_for_the_player(e, this);
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_cd90, fn_0080cd90(Ptr)),
        entry!(
            0x0080_cd60,
            detect_life_effect_scalar_deleting_destructor(Ptr, u32) -> u32
        ),
        entry!(0x0080_cdb0, detect_life_effect_copy(Ptr) -> u32),
        entry!(0x0080_ce60, detect_life_effect_start(Ptr)),
        entry!(0x0080_d0e0, detect_life_effect_finish(Ptr)),
    ]
}
