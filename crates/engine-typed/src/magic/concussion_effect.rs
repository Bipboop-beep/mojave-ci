//! `ConcussionEffect` (the Xbox PDB unit `fallout shared/magic/concussioneffect`, translated in
//! `concussioneffect.rs`), native: the effect that applies a concussion to its target, with its
//! copy, target check, per-frame update and the apply check, and the image-space modifier it
//! triggers.
//!
//! **Native.** Calls into this family go through `typed_call!`; the target's vtable slots,
//! settings, audio and the process object stay by address.
//!
//! **Floats.** The timer adds through engine-core's x87 helpers at the running thread's
//! precision; its copies are quieted floats.

use super::FAMILY;
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

image! {
    /// `ConcussionEffect` (Xbox PDB), 0x4c bytes (the PC code allocates 0x4c): an
    /// `ActiveEffect` (0x48) and the timer.
    pub struct ConcussionEffect / ConcussionEffectImage: 0x4c {
        0x00 vtable: u32,
        0x04 padding_04: [u8; 4],
        /// `ActiveEffect::pSpell` (Xbox PDB): `MagicItem*`.
        0x08 pSpell: u32,
        /// `ActiveEffect::pEffect` (Xbox PDB): `EffectItem*`.
        0x0c pEffect: u32,
        0x10 padding_10: [u8; 0x18],
        /// `ActiveEffect::pCaster` (Xbox PDB): `MagicCaster*`.
        0x28 pCaster: u32,
        0x2c padding_2c: [u8; 0x1c],
        /// `fTimer` (Xbox PDB).
        0x48 fTimer: u32,
    }
}

/// `0059bb30` (`thiscall`): the effect's magic target.
const GET_MAGIC_TARGET: u32 = 0x0059_bb30;
/// The `Setting` whose value the timer must exceed (`011d1ba4`).
const SETTING_THRESHOLD: u32 = 0x011d_1ba4;
/// The `Setting` whose value is passed to the image-space trigger (`011cf834`).
const SETTING_TRIGGER: u32 = 0x011c_f834;
/// `0.0` (`double`, `01012060`).
const ZERO: u32 = 0x0101_2060;
/// A byte set to 1 while a concussion is applied and cleared after (`011dbe50`).
const APPLYING: u32 = 0x011d_be50;
/// The player (`PlayerCharacter *`, `011dea3c`).
const PLAYER: u32 = 0x011d_ea3c;
/// `ImageSpaceModifierInstanceForm::Trigger` (engine map, `005299a0`, `cdecl`, three
/// words: the modifier, a `float`, a word).
/// `BSAudio::GetSoundHandleByName` (engine map, `00ad7550`, `thiscall`, three words: the
/// handle to fill, the name, flags).
const GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
/// `BSSoundHandle::Play` (engine map, `00ad8830`, `thiscall`, one word).
/// `"FXCrippleHead"`.
const CRIPPLE_HEAD_SOUND: u32 = 0x0107_9c38;
/// A byte that must be set for `GetConcussion` to answer (`0118abb1`).
const CONCUSSION_ENABLED: u32 = 0x0118_abb1;
/// The concussion modifier `GetConcussion` keeps (`011c9704`).
const CONCUSSION_MODIFIER: u32 = 0x011c_9704;
/// `__RTDynamicCast` (`00ec43fb`, cdecl: object, vfDelta, source type, target type, isReference).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `TESForm`'s RTTI type descriptor (`.?AVTESForm@@`).
const TES_FORM_TYPE: u32 = 0x0118_3028;
/// `TESImageSpaceModifier`'s RTTI type descriptor (`.?AVTESImageSpaceModifier@@`).
const TES_IMAGE_SPACE_MODIFIER_TYPE: u32 = 0x0118_62b8;

// Typed from 0080bcb0
/// `ConcussionEffect::Copy` (engine map; `thiscall`, plain `RET`): allocates a 0x4c-byte
/// `ConcussionEffect` (`00401000`) and constructs it (`0080bc70`) with this effect's
/// `pCaster`, `pSpell` and `pEffect` (null when the allocation fails), copies `fTimer`
/// into it (`FLD`/`FSTP`: a signalling NaN is copied quiet; the copy is written even when
/// the allocation failed) and lets this effect copy the rest (its slot +0x44 with the
/// copy). Returns the copy. The exception frame is not translated.
pub fn concussion_effect_copy(e: &mut Engine, this: Ptr<ConcussionEffect>) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x4cu32)
    )
    .addr();
    let copy = if block != 0 {
        let caster = e.get(this, ConcussionEffect::pCaster);
        let spell = e.get(this, ConcussionEffect::pSpell);
        let effect = e.get(this, ConcussionEffect::pEffect);
        typed_call!(
            crate::magic::FAMILY,
            0x0080_bc70,
            crate::magic::effect_classes::concussion_effect_construct(
                e,
                crate::word_as(block),
                crate::word_as(caster),
                crate::word_as(spell),
                crate::word_as(effect)
            )
        )
        .addr()
    } else {
        0
    };
    let timer = x87_quiet_bits(e.get(this, ConcussionEffect::fTimer));
    e.mem.set_u32(copy.wrapping_add(0x48), timer);
    e.vcall(this.addr(), 0x44, &args![copy]);
    copy
}

// Typed from 0080bd60
/// `ConcussionEffect::CheckTarget` (engine map; `thiscall`, `RET 4`: the magic target):
/// true when the target is an actor (`MagicTarget::GetTargetAsActor`; a null target is
/// none) whose slot +0x22c (with 0) and slot +0x2e8 both answer false (`AL`); false
/// otherwise.
pub fn concussion_effect_check_target(
    e: &mut Engine,
    _this: Ptr<ConcussionEffect>,
    target: u32,
) -> bool {
    let actor = if target != 0 {
        typed_call!(
            crate::magic::FAMILY,
            0x0082_2b40,
            crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
        )
    } else {
        0
    };
    if actor == 0 {
        return false;
    }
    if e.vcall(actor, 0x22c, &args![0u32]).u8() != 0 {
        return false;
    }
    e.vcall(actor, 0x2e8, &args![]).u8() == 0
}

// Typed from 0080bdd0
/// `ConcussionEffect::Update` (engine map; `thiscall`, `RET 4`: the elapsed time): runs
/// the base update `004534f0` with the time, adds the time to `fTimer`, and when the
/// effect's magic target (`0059bb30`) is an actor (`MagicTarget::GetTargetAsActor`)
/// checks whether to apply the concussion to it (`0080be40`).
pub fn concussion_effect_update(e: &mut Engine, this: Ptr<ConcussionEffect>, seconds: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(
            e,
            crate::word_as(this),
            crate::word_as(x87_quiet_bits(seconds))
        )
    );
    let timer = x87_load32(e.get(this, ConcussionEffect::fTimer));
    let timer = x87_store32(x87_add(timer, x87_m32(seconds)));
    e.set(this, ConcussionEffect::fTimer, timer);
    let actor = if e.call(GET_MAGIC_TARGET, &args![this]).u32() != 0 {
        let target = e.call(GET_MAGIC_TARGET, &args![this]).u32();
        typed_call!(
            crate::magic::FAMILY,
            0x0082_2b40,
            crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
        )
    } else {
        0
    };
    if actor != 0 {
        typed_call!(
            FAMILY,
            0x0080_be40,
            concussion_effect_check_apply_concussion(e, this, actor)
        );
    }
}

// Typed from 0080be40
/// `ConcussionEffect::CheckApplyConcussion` (engine map; `thiscall`, `RET 4`: the actor).
/// Only when the value of the `Setting` at `011d1ba4` is below `fTimer` (not when either
/// is NaN): the timer is reset to 0.0, and when the actor's `008be870` value equals 0.0
/// (`01012060`) and the object at the actor's +0xa4 answers 0 from its slot +8 with 0x48,
/// the concussion is applied with the byte at `011dbe50` set to 1 around it: the
/// image-space modifier is triggered and the `"FXCrippleHead"` sound played when the
/// actor's slot +0x360 answers true and the player is not sleeping or resting, and the
/// `008d8520` object's slot +0x44 gets the actor, 0, 2, 1, 0, 1. The exception frame is
/// not translated.
pub fn concussion_effect_check_apply_concussion(
    e: &mut Engine,
    this: Ptr<ConcussionEffect>,
    actor: u32,
) {
    let threshold = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SETTING_THRESHOLD))
    );
    let timer = f64::from(f32::from_bits(e.get(this, ConcussionEffect::fTimer)));
    let threshold = f64::from(e.mem.f32(threshold));
    // FLD fTimer; FLD setting; FCOMPP; TEST AH,5; JP: goes on only for setting < timer.
    if threshold.partial_cmp(&timer) != Some(std::cmp::Ordering::Less) {
        return;
    }
    e.set(this, ConcussionEffect::fTimer, 0);
    let value = typed_call!(
        crate::ai::FAMILY,
        0x008b_e870,
        crate::ai::actor_p6b::perception_condition(e, crate::word_as(actor))
    );
    let zero = e.mem.f64(ZERO);
    // FCOMP double; TEST AH,0x44; JP: goes on only when equal (not when unordered).
    if value != zero {
        return;
    }
    let embedded = actor.wrapping_add(0xa4);
    if e.vcall(embedded, 8, &args![0x48u32]).u32() != 0 {
        return;
    }
    e.mem.set_u8(APPLYING, 1);
    if e.vcall(actor, 0x360, &args![]).u8() != 0 {
        let player = e.mem.u32(PLAYER);
        if u8::from(typed_call!(
            crate::ai::FAMILY,
            0x0094_df60,
            crate::ai::movement::is_sleeping_or_resting(e, crate::word_as(player))
        )) == 0
        {
            let value = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, crate::word_as(SETTING_TRIGGER))
            );
            let strength = x87_quiet_bits(e.mem.u32(value));
            let modifier = typed_call!(
                crate::magic::FAMILY,
                0x0080_bfa0,
                crate::magic::concussion_effect::tes_image_space_modifier_get_concussion(e)
            );
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0052_99a0,
                crate::cell_refs::scene_effects::form_trigger(
                    e,
                    crate::word_as(modifier),
                    crate::word_as(strength),
                    crate::word_as(0u32)
                )
            ));
            e.with_stack(0xc, |e, handle| {
                let audio = typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_3a70,
                    crate::game_update::readers::audio(e)
                );
                let filled = e
                    .call(
                        GET_SOUND_HANDLE_BY_NAME,
                        &args![audio, handle, CRIPPLE_HEAD_SOUND, 0x101u32],
                    )
                    .u32();
                engine_core::typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8830,
                    crate::bs_audio::handle::play(e, crate::word_as(filled), crate::word_as(0u32))
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
                );
            });
        }
    }
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.vcall(object, 0x44, &args![actor, 0u32, 2u32, 1u32, 0u32, 1u32]);
    e.mem.set_u8(APPLYING, 0);
}

// Typed from 0080bfa0
pub fn tes_image_space_modifier_get_concussion(e: &mut Engine) -> u32 {
    if e.mem.u8(CONCUSSION_ENABLED) == 0 {
        return 0;
    }
    if e.global::<u32>(CONCUSSION_MODIFIER) == 0 {
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, 0x164u32)
        );
        let modifier = e
            .call(
                RT_DYNAMIC_CAST,
                &args![
                    form,
                    0u32,
                    TES_FORM_TYPE,
                    TES_IMAGE_SPACE_MODIFIER_TYPE,
                    0u32
                ],
            )
            .u32();
        e.set_global(CONCUSSION_MODIFIER, modifier);
    }
    e.global::<u32>(CONCUSSION_MODIFIER)
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_bfa0, tes_image_space_modifier_get_concussion() -> u32),
        entry!(
            0x0080_bcb0,
            concussion_effect_copy(Ptr<ConcussionEffect>) -> u32
        ),
        entry!(
            0x0080_bd60,
            concussion_effect_check_target(Ptr<ConcussionEffect>, u32) -> bool
        ),
        entry!(
            0x0080_bdd0,
            concussion_effect_update(Ptr<ConcussionEffect>, u32)
        ),
        entry!(
            0x0080_be40,
            concussion_effect_check_apply_concussion(Ptr<ConcussionEffect>, u32)
        ),
    ]
}
