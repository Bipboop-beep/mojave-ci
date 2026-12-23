//! `ActiveEffect` (the Xbox PDB unit `fallout/magic/activeeffect`, translated in
//! `crates/engine-fallout-magic/src/units/fallout_magic/run_00803d30.rs`), native: its constructor
//! body, its flag setter, its destructor body and its scalar deleting destructor.
//!
//! **Threads.** Effects are made and destroyed on the main thread (spell casting, the player's
//! menus) and read by the AI threads (an actor's active effects): [`super::MAGIC`] is
//! `Threads::Both`. **Floats.** The constructor turns the effect item's integer magnitude and
//! duration into floats through x87 (`FLD`/`FSTP`), so each is stored with `x87_store32` at the
//! running thread's precision.

use super::active_effect::ActiveEffect;
use engine_core::prelude::*;
use engine_core::typed::leaf;

/// `ActiveEffect`'s vtable (RTTI `.?AVActiveEffect@@`).
const ACTIVE_EFFECT_VTABLE: u32 = 0x0107_935c;
/// `PersistentSound` (Xbox PDB): the `BSSoundHandle` at +0x30.
const PERSISTENT_SOUND: u32 = 0x30;

// Typed from 00803d30
pub fn construct(
    e: &mut Engine,
    this: Ptr<ActiveEffect>,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr<ActiveEffect> {
    e.set(this, ActiveEffect::vtable, ACTIVE_EFFECT_VTABLE);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(
            e,
            crate::word_as(this.addr().wrapping_add(PERSISTENT_SOUND))
        )
    );
    e.set(this, ActiveEffect::pSpell, spell);
    let spell = e.get(this, ActiveEffect::pSpell);
    let kind = e.vcall(spell, 0x18, &[]).u32();
    e.set(this, ActiveEffect::eSpellType, kind);
    e.set(this, ActiveEffect::pEffect, effect);
    e.set(this, ActiveEffect::fElapsedSeconds, 0.0);
    e.set(this, ActiveEffect::bActive, 1);
    e.set(this, ActiveEffect::bStarted, 0);
    e.set(this, ActiveEffect::bFinished, 0);
    e.set(this, ActiveEffect::bDone, 0);
    let magnitude = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4390,
        crate::magic::operations::effect_item_get_magnitude(e, crate::word_as(effect))
    );
    let magnitude = f32::from_bits(x87_store32(f64::from(magnitude)));
    e.set(this, ActiveEffect::fMagnitude, magnitude);
    let duration = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_44d0,
        crate::magic::operations::effect_item_get_duration(e, crate::word_as(effect))
    );
    let duration = f32::from_bits(x87_store32(f64::from(duration)));
    e.set(this, ActiveEffect::fDuration, duration);
    e.set(this, ActiveEffect::pTarget, 0);
    e.set(this, ActiveEffect::pCaster, caster);
    e.set(this, ActiveEffect::pSource, 0);
    e.set(this, ActiveEffect::pHitEffects, 0);
    e.set(this, ActiveEffect::iFlags, 0);
    e.set(this, ActiveEffect::pDisplacementSpell, 0);
    let list = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9140,
        crate::magic::enchantment_item::plus_1c(e, crate::word_as(effect))
    );
    let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
    if effect != 0
        && node != 0
        && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
    {
        typed_call!(super::FAMILY, 0x0080_3e80, set_flags(e, this, 0x80));
    }
    this
}

// Typed from 00803e80
/// Sets the bits `flags` in `iFlags` (+0x18).
pub fn set_flags(e: &mut Engine, this: Ptr<ActiveEffect>, flags: u32) {
    or_flags(e, this, flags);
}

/// Sets the bits `flags` in the effect's `iFlags`; shared with the constructor.
fn or_flags(e: &mut Engine, this: Ptr<ActiveEffect>, flags: u32) {
    let value = e.get(this, ActiveEffect::iFlags) | flags;
    e.set(this, ActiveEffect::iFlags, value);
}

// Typed from 00803ed0
pub fn destruct(e: &mut Engine, this: Ptr<ActiveEffect>) {
    destruct_effect(e, this);
}

/// The destructor body's work, shared with the scalar deleting destructor.
fn destruct_effect(e: &mut Engine, this: Ptr<ActiveEffect>) {
    e.set(this, ActiveEffect::vtable, ACTIVE_EFFECT_VTABLE);
    let mut node = e.get(this, ActiveEffect::pHitEffects);
    while node != 0 {
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let hit = e.mem.u32(slot);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_1310,
            crate::forms::unplaced_members::set_byte_24(e, crate::word_as(hit), 1u8)
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_4f60,
            crate::ai::fields::write_u32_at_18(e, crate::word_as(hit), 0u32)
        );
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let list = e.get(this, ActiveEffect::pHitEffects);
    if list != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
    }
    let list = e.get(this, ActiveEffect::pHitEffects);
    if list != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
        );
    }
    let sound = this.addr().wrapping_add(PERSISTENT_SOUND);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8ce0,
        crate::bs_audio::handle::is_valid(e, crate::word_as(sound))
    ))
    .bool()
    {
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_88f0,
            crate::bs_audio::handle::stop(e, crate::word_as(sound))
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8d10,
            crate::bs_audio::handle::release(e, crate::word_as(sound))
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(sound))
    );
}

// Typed from 00803ea0
pub fn delete_effect(e: &mut Engine, this: Ptr<ActiveEffect>, flags: u32) -> Ptr<ActiveEffect> {
    typed_call!(super::FAMILY, 0x0080_3ed0, destruct(e, this));
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

/// The unit's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0080_3d30,
            construct(Ptr<ActiveEffect>, u32, u32, u32) -> Ptr<ActiveEffect>
        ),
        entry!(0x0080_3e80, set_flags(Ptr<ActiveEffect>, u32)),
        entry!(0x0080_3ed0, destruct(Ptr<ActiveEffect>)),
        entry!(
            0x0080_3ea0,
            delete_effect(Ptr<ActiveEffect>, u32) -> Ptr<ActiveEffect>
        ),
    ]
}
