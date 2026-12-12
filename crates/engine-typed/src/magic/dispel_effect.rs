//! `DispelEffect` (the Xbox PDB unit `fallout/magic/dispeleffect`, translated in
//! `dispeleffect.rs`), native: the effect that dispels the target's cheaper effects, with its
//! copy and its start.
//!
//! **Native.** Calls into this family go through `typed_call!`; the target's effect list, the
//! spell and caster accessors and the magnitude stay by address.
//!
//! **Floats.** The scaled magnitude and the spell's cost are compared on the x87 stack at the
//! running thread's precision (`x87_mul`, `x87_load32`); NaN keeps the effect.

use super::active_effect;
use super::magic_caster;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_mul};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `0059bb30` (thiscall): the effect's target (+0x24).
const EFFECT_TARGET: u32 = 0x0059_bb30;
/// The setting whose value scales the magnitude (`011d1b20`).
const MAGNITUDE_SETTING: u32 = 0x011d_1b20;

// Typed from 0080d950
pub fn dispel_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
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
            0x0080_d900,
            crate::magic::effect_classes::dispel_effect_construct(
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

// Typed from 0080da00
pub fn dispel_effect_start(e: &mut Engine, this: Ptr) {
    let target = e.call(EFFECT_TARGET, &args![this]).u32();
    let mut node = e.vcall(target, 8, &[]).u32();
    let item = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let with_caster = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item)) == 0;
    let caster = if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this)) == 0 {
        0
    } else {
        let caster = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this));
        magic_caster::actor_of(e, Ptr::new(caster))
    };
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let effect = e.mem.u32(slot);
        let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if effect != 0 && effect != this.addr() {
            let spell = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, effect));
            if e.vcall(spell, 0x18, &[]).u32() == 0 {
                let caster_word = if with_caster { caster } else { 0 };
                let cost = e.vcall(spell + 0xc, 8, &args![caster_word]).f64();
                let magnitude = f64::from(typed_call!(
                    crate::animation::FAMILY,
                    0x0049_5460,
                    crate::animation::transform::scale_of(e, crate::word_as(this))
                ));
                let value = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(
                        e,
                        crate::word_as(MAGNITUDE_SETTING)
                    )
                );
                let scaled = x87_mul(x87_load32(e.mem.u32(value)), magnitude);
                // FCOMP; TEST AH,1; JNZ: kept when below or unordered.
                if !(scaled < cost || scaled.is_nan() || cost.is_nan()) {
                    typed_call!(
                        FAMILY,
                        0x0080_4210,
                        active_effect::active_effect_dispel(e, Ptr::new(effect), false)
                    );
                }
            }
        }
        node = next;
    }
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_d950, dispel_effect_copy(Ptr) -> u32),
        entry!(0x0080_da00, dispel_effect_start(Ptr)),
    ]
}
