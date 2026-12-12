//! The `ValueModifierEffect` constructor (the Xbox PDB unit `run_0082ba60`, translated in
//! `run_0082ba60.rs`): the `ActiveEffect` part, the vtable, `eWhichActorValue` (+0x48) and the
//! magnitude a setting without magnitude gets.
//!
//! **Native.** The `ActiveEffect` constructor and the setting's getters are calls by address; the
//! effect item's setting getter (`00825c00`) is the scene family's. No floats beyond the store
//! of 1.0.

use engine_core::prelude::*;

/// `ValueModifierEffect`'s vtable (RTTI `.?AVValueModifierEffect@@`).
const VALUE_MODIFIER_EFFECT_VTABLE: u32 = 0x0107_c68c;
/// The effect item's actor value (`00403ea0`, thiscall on the effect item).
/// `ValueModifierEffect::eWhichActorValue` (Xbox PDB), +0x48.
const WHICH_ACTOR_VALUE: u32 = 0x48;
/// `ActiveEffect::fMagnitude` (Xbox PDB), +0x1C.
const MAGNITUDE: u32 = 0x1c;

// Typed from 0082ba60
pub fn value_modifier_effect_construct(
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
    e.mem.set_u32(this.addr(), VALUE_MODIFIER_EFFECT_VTABLE);
    let setting = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(effect))
    );
    let value = if engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3e80,
        crate::magic::methods::effectitem_test(e, crate::word_as(setting))
    ) {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_6150,
            crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(setting))
        )
        .addr()
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_3ea0,
            crate::magic::operations::effectitem_query_i_actor_value(e, crate::word_as(effect))
        ))
        .u32()
    };
    e.mem
        .set_u32(this.addr().wrapping_add(WHICH_ACTOR_VALUE), value);
    let setting = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(effect))
    );
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_3e60,
        crate::dispatch::forward::effectitem_forward(e, crate::word_as(setting), 0x100u32)
    ) {
        e.mem.set_f32(this.addr() + MAGNITUDE, 1.0);
    }
    this
}

/// This module's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0082_ba60, value_modifier_effect_construct(Ptr, u32, u32, u32) -> Ptr)]
}
