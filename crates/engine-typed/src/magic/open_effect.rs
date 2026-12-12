//! The `OpenEffect` constructor and its factory (the Xbox PDB units `run_008260b0` and
//! `run_00826260`, translated in `run_008260b0.rs` and `run_00826260.rs`): an `ActiveEffect`
//! subclass that stores the `OpenEffect` vtable.
//!
//! **Native.** The `ActiveEffect` constructor is a call by address; the factory's constructor call
//! is a typed call of [`open_effect_construct`]. No floats.

use super::FAMILY;
use engine_core::prelude::*;

/// `OpenEffect`'s vtable (RTTI `.?AVOpenEffect@@`).
const OPEN_EFFECT_VTABLE: u32 = 0x0107_bf1c;

// Typed from 008260b0
pub fn open_effect_construct(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_3d30,
        crate::magic::active_effect_lifetime::construct(
            e,
            crate::word_as(this),
            crate::word_as(caster),
            crate::word_as(spell),
            crate::word_as(effect)
        )
    );
    e.mem.set_u32(this.addr(), OPEN_EFFECT_VTABLE);
    this
}

// Typed from 00826260
pub fn open_effect_make(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x48u32)
    )
    .addr();
    if block == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x0082_60b0,
        open_effect_construct(e, Ptr::new(block), caster, spell, effect)
    )
    .addr()
}

/// This module's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0082_60b0, open_effect_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0082_6260, open_effect_make(u32, u32, u32) -> u32),
    ]
}
