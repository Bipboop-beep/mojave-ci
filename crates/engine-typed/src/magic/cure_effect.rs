//! `CureEffect` (the Xbox PDB unit `fallout shared/magic/cureeffect`, translated in
//! `cureeffect.rs`), native: the effect that cures or dispels a condition on its target, with
//! its copy (two constructors by the kind word) and its start.
//!
//! **Native.** Calls into this family go through `typed_call!`; the target's methods stay by
//! address.
//!
//! **Floats.** None.

use engine_core::ptr::Ptr;
use engine_core::{args, entry, AbiFn, Engine};

/// `0080c070` (thiscall on a new 0x50-byte block: caster, spell, effect item, the +0x48
/// word; unnamed): the `CureEffect` constructor for an effect whose +0x4c is -1.
const CONSTRUCTOR_BY_KIND: u32 = 0x0080_c070;
/// `0080c0b0` (thiscall on a new 0x50-byte block: caster, spell, effect item, the +0x4c
/// word; unnamed): the other `CureEffect` constructor.
const CONSTRUCTOR_BY_WORD: u32 = 0x0080_c0b0;
/// `0059bb30` (thiscall): the effect's target (+0x24).
const EFFECT_TARGET: u32 = 0x0059_bb30;

// Typed from 0080c0f0
pub fn cure_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let by_kind = e.mem.u32(base + 0x4c) == 0xffff_ffff;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x50u32)
    )
    .addr();
    let copy = if block == 0 {
        0
    } else {
        let (constructor, word) = if by_kind {
            (CONSTRUCTOR_BY_KIND, e.mem.u32(base + 0x48))
        } else {
            (CONSTRUCTOR_BY_WORD, e.mem.u32(base + 0x4c))
        };
        let item = e.mem.u32(base + 0xc);
        let spell = e.mem.u32(base + 8);
        let caster = e.mem.u32(base + 0x28);
        e.call(constructor, &args![block, caster, spell, item, word])
            .u32()
    };
    e.vcall(base, 0x44, &args![copy]);
    copy
}

// Typed from 0080c210
pub fn cure_effect_start(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x4c) == 0xffff_ffff {
        let word = e.mem.u32(base + 0x48);
        let target = e.call(EFFECT_TARGET, &args![this]).u32();
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_4630,
            crate::magic::magic_target::dispel_type(
                e,
                crate::word_as(target),
                crate::word_as(word)
            )
        );
    } else {
        let word = e.mem.u32(base + 0x4c);
        let target = e.call(EFFECT_TARGET, &args![this]).u32();
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_4800,
            crate::magic::magic_target::dispel_archetype(
                e,
                crate::word_as(target),
                crate::word_as(word),
                0u32
            )
        );
    }
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_c0f0, cure_effect_copy(Ptr) -> u32),
        entry!(0x0080_c210, cure_effect_start(Ptr)),
    ]
}
