//! `fallout/ai/run_008c51f0` (the Xbox PDB's source unit): a record's start values, the summon
//! effect dispel and the word clear it calls, the three stage-change handlers and the radiation
//! one (the shared body that swaps a stage's effect and messages the player), and two small
//! forwarders. Runs on main and on the AI threads like the rest of the family; the stage handlers
//! read and compare floats through the x87 helpers, the way the translation does.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_quiet, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `sprintf` (engine map, `cdecl`, variadic), `00ec623a`.
const SPRINTF: u32 = 0x00ec_623a;
/// `007052f0` (`cdecl`, six words: text, 0, icon path, 0, `float` time, 0): shows a HUD message.
const SHOW_MESSAGE: u32 = 0x0070_52f0;
/// The player (`PlayerCharacter*`, `011dea3c`).
const PLAYER: u32 = 0x011d_ea3c;
/// `float` 2.0 (`010162c0`), the message's display time.
const MESSAGE_TIME: u32 = 0x0101_62c0;
/// `double` 0.0 (`01012060`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// The HUD message's in-pain icon string (`0104bfe8`).
const ICON_IN_PAIN: u32 = 0x0104_bfe8;
/// The HUD message's very-happy icon string (`0103a830`).
const ICON_VERY_HAPPY: u32 = 0x0103_a830;
/// `"%s %s"`.
const NAME_FORMAT: u32 = 0x0101_2058;
/// The setting whose string prefixes the new stage's name (`011d3ebc`).
const STAGE_PREFIX_SETTING: u32 = 0x011d_3ebc;

/// `BGSRadiationStage::FindStageForRadLevel` (engine map, `00592220`; `cdecl`, one `float`).
const RADIATION_STAGE_OF: u32 = 0x0059_2220;
/// The settings whose strings the radiation handler shows: rise (`011d3384`), fall
/// (`011d40a8`) and no stage (`011d29ac`).
const RADIATION_RISE_SETTING: u32 = 0x011d_3384;
const RADIATION_FALL_SETTING: u32 = 0x011d_40a8;
const RADIATION_NO_STAGE_SETTING: u32 = 0x011d_29ac;

// Typed from 008c5e20
/// A record's start values (what `ActorPackage::Clear`, `008c5ef0`, resets): clears the words at
/// +0, +4 and +8, sets +0xc to 0xffffffff, +0x10 to the quieted float at `01012054` and +0x14 to
/// 0; answers the record.
pub fn start_values(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + 4, 0);
    e.mem.set_u32(base + 8, 0);
    let value = x87_quiet(e.global::<f32>(0x0101_2054));
    e.mem.set_f32(base + 0x10, value);
    e.mem.set_u32(base + 0xc, 0xffff_ffff);
    e.mem.set_u32(base + 0x14, 0);
    this
}

// Typed from 008c5330
/// Clears the word at +0x4c.
pub fn clear_4c(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr() + 0x4c, 0);
}

// Typed from 008c5df0
/// Hands `this` to `004ae750`; when the object it gives back is not null, it gets `00cbb150`
/// with `value`.
pub fn forward_to_object(e: &mut Engine, this: Ptr, value: u32) {
    let object = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if object != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00cb_b150,
            crate::dispatch::unplaced_b_g4_b::fn_00cbb150(e, Ptr::new(object), Ptr::new(value))
        );
    }
}

// Typed from 008c5d90
/// Builds a vector in a stack local (`006815c0` on it, then `004a3e00` with `value`) and hands
/// its result to [`forward_to_object`] on `this`.
pub fn build_and_forward(e: &mut Engine, this: Ptr, value: u32) {
    e.with_stack(0x18, |e, local| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, local));
        let built = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, crate::word_as(local), crate::word_as(value))
        )
        .addr();
        typed_call!(FAMILY, 0x008c_5df0, forward_to_object(e, this, built));
    });
}

// Typed from 008c51f0
/// Finds the actor's process object three times (`008d8520` on the word at +0x68); false when it
/// or its slot +0x52c answers 0. Otherwise walks the list at slot +8 of that answer's +0x94
/// (stopping at a null node or where `008256d0` answers true): for each set item whose
/// `00403e60(007df1d0(item), 0x40000)` answers true, the item cast to `SummonCreatureEffect`;
/// when `0068a810` of the cast is `this`, clears its +0x4c, dispels the item and answers true.
pub fn dispel_summon_effects(e: &mut Engine, this: Ptr) -> bool {
    let mut dispelled = false;
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    if object == 0 {
        return false;
    }
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    if e.vcall(object, 0x52c, &args![]).u32() == 0 {
        return false;
    }
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    let target = e.vcall(object, 0x52c, &args![]).u32();
    let mut node = e.vcall(target + 0x94, 8, &args![]).u32();
    while node != 0 {
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let effect = e.mem.u32(slot);
        if effect != 0 {
            let flags = typed_call!(
                crate::interface::FAMILY,
                0x007d_f1d0,
                crate::interface::stats_menu::fn_007df1d0(e, crate::word_as(effect))
            );
            if typed_call!(
                crate::dispatch::FAMILY,
                0x0040_3e60,
                crate::dispatch::forward::effectitem_forward(e, crate::word_as(flags), 0x40000u32)
            ) {
                let summon = e
                    .call(
                        0x00ec_43fb,
                        &args![effect, 0u32, 0x011a_0d1c, 0x011a_14d0, 0u32],
                    )
                    .u32();
                let owner = if summon != 0 {
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0068_a810,
                        crate::magic::fields::bstempeffectparticle_read_u32_at_4c(
                            e,
                            crate::word_as(summon)
                        )
                    )
                } else {
                    0
                };
                if owner == this.addr() {
                    typed_call!(FAMILY, 0x008c_5330, clear_4c(e, Ptr::new(summon)));
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0080_4210,
                        crate::magic::active_effect::active_effect_dispel(
                            e,
                            crate::word_as(effect),
                            true
                        )
                    );
                    dispelled = true;
                }
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    dispelled
}

/// What differs between the three stage-change handlers: the function that finds the stage
/// record for a value, and the settings whose strings are shown.
struct StageMessages {
    /// `cdecl` (one `float`): the first stage record whose threshold the value reaches, 0 for
    /// none.
    stage_of: fn(&mut Engine, u32) -> u32,
    /// Shown when `delta` is above 0 (with the in-pain icon).
    rise: u32,
    /// Shown otherwise (with the very-happy icon).
    fall: u32,
    /// Shown when no stage remains (with the very-happy icon).
    no_stage: u32,
}

/// The body the three handlers share: for an actor (`owner` - 0xA4 is its `ActorValueOwner`
/// subobject) whose slot 0x360 answers true, the stage of `old` and of the current value
/// (owner slot 0xC) are compared; when they differ the old stage's effect is dispelled from
/// the actor's `MagicTarget` (+0x94) and the new one cast through its `MagicCaster` (+0x88,
/// slot 8, with 0). For the player two HUD messages follow (2 seconds): the rise or fall text
/// by the sign of `delta`, then `"%s %s"` of the prefix and the new stage's effect name, or
/// the no-stage text; then `MagicTarget::UpdateTarget(0)`.
fn stage_changed(
    e: &mut Engine,
    messages: &StageMessages,
    owner: u32,
    actor_value: u32,
    old: f32,
    delta: f32,
) {
    let actor = if owner != 0 {
        owner.wrapping_sub(0xa4)
    } else {
        0
    };
    if actor == 0 || !e.vcall(actor, 0x360, &args![]).bool() {
        return;
    }
    let value = e.vcall(actor + 0xa4, 0xc, &args![actor_value]).f64();
    let value_bits = x87_store32(value);
    let old_stage = (messages.stage_of)(e, x87_quiet_bits(old.to_bits()));
    let new_stage = (messages.stage_of)(e, x87_quiet_bits(value_bits));
    if old_stage == new_stage {
        return;
    }
    if old_stage != 0 {
        let effect = typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(old_stage))
        );
        let target = if effect != 0 { effect + 0x18 } else { 0 };
        typed_call!(
            crate::magic::FAMILY,
            0x0082_4400,
            crate::magic::magic_target::dispel(
                e,
                crate::word_as(actor + 0x94),
                crate::word_as(target),
                0u32,
                0u32
            )
        );
    }
    if new_stage != 0 {
        let effect = typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(new_stage))
        );
        e.vcall(actor + 0x88, 8, &args![effect, 0u32]);
    }
    if actor != e.mem.u32(PLAYER) {
        return;
    }
    e.with_stack(0x104, |e, text| {
        let show = |e: &mut Engine, icon: u32| {
            let time = x87_store32(x87_load32(e.mem.u32(MESSAGE_TIME)));
            e.call(SHOW_MESSAGE, &args![text, 0u32, icon, 0u32, time, 0u32]);
        };
        // FCOMP 0.0; TEST AH,0x41; JNZ: below, equal or unordered fall.
        let zero = e.mem.f64(ZERO_DOUBLE);
        if x87_load32(delta.to_bits()) > zero {
            let format = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(messages.rise))
            );
            e.call(SPRINTF, &args![text, format]);
            show(e, ICON_IN_PAIN);
        } else {
            let format = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(messages.fall))
            );
            e.call(SPRINTF, &args![text, format]);
            show(e, ICON_VERY_HAPPY);
        }
        if new_stage != 0 {
            let effect = typed_call!(
                crate::pathing::FAMILY,
                0x0044_1110,
                crate::pathing::location::world_space(e, crate::word_as(new_stage))
            );
            let name = typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(
                    e,
                    crate::word_as(effect.wrapping_add(0x18))
                )
            );
            let prefix = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(
                    e,
                    crate::word_as(STAGE_PREFIX_SETTING)
                )
            );
            e.call(SPRINTF, &args![text, NAME_FORMAT, prefix, name]);
            show(e, ICON_IN_PAIN);
        } else {
            let format = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(messages.no_stage))
            );
            e.call(SPRINTF, &args![text, format]);
            show(e, ICON_VERY_HAPPY);
        }
        typed_call!(
            crate::magic::FAMILY,
            0x0082_3c40,
            crate::magic::magic_target::update_target(
                e,
                crate::word_as(actor + 0x94),
                crate::word_as(x87_store32(0.0))
            )
        );
    });
}

// Typed from 008c5610
/// A stage-change handler: [`stage_changed`] with stages by `004018b0` and the settings at
/// `011d2f40` (rise), `011d4b7c` (fall) and `011d4fd8` (no stage).
pub fn stage_change_1(e: &mut Engine, owner: u32, actor_value: u32, old: f32, delta: f32) {
    let messages = StageMessages {
        stage_of: |e, bits| {
            typed_call!(
                crate::forms::FAMILY,
                0x0040_18b0,
                crate::forms::fallout_shared::dehydration_for_value(e, f32::from_bits(bits))
            )
            .addr()
        },
        rise: 0x011d_2f40,
        fall: 0x011d_4b7c,
        no_stage: 0x011d_4fd8,
    };
    stage_changed(e, &messages, owner, actor_value, old, delta);
}

// Typed from 008c5890
/// A stage-change handler: [`stage_changed`] with stages by `00402030` and the settings at
/// `011d1fd4` (rise), `011d4c6c` (fall) and `011d3a14` (no stage).
pub fn stage_change_2(e: &mut Engine, owner: u32, actor_value: u32, old: f32, delta: f32) {
    let messages = StageMessages {
        stage_of: |e, bits| {
            typed_call!(
                crate::forms::FAMILY,
                0x0040_2030,
                crate::forms::unplaced_a_001::hunger_stage_for_value(e, bits)
            )
        },
        rise: 0x011d_1fd4,
        fall: 0x011d_4c6c,
        no_stage: 0x011d_3a14,
    };
    stage_changed(e, &messages, owner, actor_value, old, delta);
}

// Typed from 008c5b10
/// A stage-change handler: [`stage_changed`] with stages by `00402760` and the settings at
/// `011d2fac` (rise), `011d33b4` (fall) and `011d40d8` (no stage).
pub fn stage_change_3(e: &mut Engine, owner: u32, actor_value: u32, old: f32, delta: f32) {
    let messages = StageMessages {
        stage_of: |e, bits| {
            typed_call!(
                crate::forms::FAMILY,
                0x0040_2760,
                crate::forms::unplaced_a_001::sleep_stage_for_value(e, bits)
            )
        },
        rise: 0x011d_2fac,
        fall: 0x011d_33b4,
        no_stage: 0x011d_40d8,
    };
    stage_changed(e, &messages, owner, actor_value, old, delta);
}

// Typed from 008c5350
/// The radiation stage-change handler: as [`stage_changed`] with stages by
/// `BGSRadiationStage::FindStageForRadLevel` and the texts of `011d3384` (rise), `011d40a8`
/// (fall) and `011d29ac` (no stage), and one step more: after the current value is read, when
/// the actor's slot +0x360 answers true again and `delta` is not equal to 0.0 (NaN counts as
/// not equal), `00968730` runs on the player.
pub fn radiation_stage_change(e: &mut Engine, owner: u32, actor_value: u32, old: f32, delta: f32) {
    let actor = if owner != 0 {
        owner.wrapping_sub(0xa4)
    } else {
        0
    };
    if actor == 0 || !e.vcall(actor, 0x360, &args![]).bool() {
        return;
    }
    let value = e.vcall(actor + 0xa4, 0xc, &args![actor_value]).f64();
    let value_bits = x87_store32(value);
    if e.vcall(actor, 0x360, &args![]).bool() {
        let zero = e.mem.f64(ZERO_DOUBLE);
        let delta_value = x87_load32(delta.to_bits());
        // C3 xor C2: only "equal" jumps over the call (NaN compares not equal).
        if delta_value != zero {
            let player = e.mem.u32(PLAYER);
            typed_call!(
                super::FAMILY,
                0x0096_8730,
                super::actor_steps::radiation_step(e, crate::word_as(player))
            );
        }
    }
    let old_stage = e
        .call(RADIATION_STAGE_OF, &args![x87_quiet_bits(old.to_bits())])
        .u32();
    let new_stage = e
        .call(RADIATION_STAGE_OF, &args![x87_quiet_bits(value_bits)])
        .u32();
    if old_stage == new_stage {
        return;
    }
    if old_stage != 0 {
        let effect = typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(old_stage))
        );
        let target = if effect != 0 { effect + 0x18 } else { 0 };
        typed_call!(
            crate::magic::FAMILY,
            0x0082_4400,
            crate::magic::magic_target::dispel(
                e,
                crate::word_as(actor + 0x94),
                crate::word_as(target),
                0u32,
                0u32
            )
        );
    }
    if new_stage != 0 {
        let effect = typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(new_stage))
        );
        e.vcall(actor + 0x88, 8, &args![effect, 0u32]);
    }
    if actor != e.mem.u32(PLAYER) {
        return;
    }
    e.with_stack(0x104, |e, text| {
        let show = |e: &mut Engine, icon: u32| {
            let time = x87_store32(x87_load32(e.mem.u32(MESSAGE_TIME)));
            e.call(SHOW_MESSAGE, &args![text, 0u32, icon, 0u32, time, 0u32]);
        };
        // FCOMP 0.0; TEST AH,0x41; JNZ: below, equal or unordered fall.
        let zero = e.mem.f64(ZERO_DOUBLE);
        if x87_load32(delta.to_bits()) > zero {
            let format = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(
                    e,
                    crate::word_as(RADIATION_RISE_SETTING)
                )
            );
            e.call(SPRINTF, &args![text, format]);
            show(e, ICON_IN_PAIN);
        } else {
            let format = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(
                    e,
                    crate::word_as(RADIATION_FALL_SETTING)
                )
            );
            e.call(SPRINTF, &args![text, format]);
            show(e, ICON_VERY_HAPPY);
        }
        if new_stage != 0 {
            let effect = typed_call!(
                crate::pathing::FAMILY,
                0x0044_1110,
                crate::pathing::location::world_space(e, crate::word_as(new_stage))
            );
            let name = typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(
                    e,
                    crate::word_as(effect.wrapping_add(0x18))
                )
            );
            let prefix = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(
                    e,
                    crate::word_as(STAGE_PREFIX_SETTING)
                )
            );
            e.call(SPRINTF, &args![text, NAME_FORMAT, prefix, name]);
            show(e, ICON_IN_PAIN);
        } else {
            let format = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(
                    e,
                    crate::word_as(RADIATION_NO_STAGE_SETTING)
                )
            );
            e.call(SPRINTF, &args![text, format]);
            show(e, ICON_VERY_HAPPY);
        }
        typed_call!(
            crate::magic::FAMILY,
            0x0082_3c40,
            crate::magic::magic_target::update_target(
                e,
                crate::word_as(actor + 0x94),
                crate::word_as(x87_store32(0.0))
            )
        );
    });
}
