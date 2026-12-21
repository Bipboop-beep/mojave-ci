//! The dialogue script commands: `SayTo`, the `Say`-style handler, `ResetAI` and
//! `EvaluatePackage`, the player command beside them, and a dialogue item's scalar deleting
//! destructor.

use super::script_args::ScriptArgs;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `__RTDynamicCast` (`object, 0, source type, target type, 0`), `cdecl`.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// RTTI type descriptor of `TESObjectREFR` (`.?AVTESObjectREFR@@`).
const RTTI_TES_OBJECT_REFR: u32 = 0x0118_41cc;
/// RTTI type descriptor of `Actor` (`.?AVActor@@`).
const RTTI_ACTOR: u32 = 0x0118_46d4;

/// The object at `011cd378` that `SayTo` reads a word from (`0043d4d0` returns its address) and
/// sets through `0045ce80` around its work.
const SAY_TO_GUARD_OBJECT: u32 = 0x011c_d378;
/// The player (`PlayerCharacter *`) global.
const PLAYER: u32 = 0x011d_ea3c;
/// `Script::SetActionFlag` (engine map), `cdecl`, three words.
const SCRIPT_SET_ACTION_FLAG: u32 = 0x005a_c750;
/// `BSSoundHandle::SetCompletionCallback` (engine map), `thiscall`, two words.
/// The completion callback `SayTo` gives the sound (`005790f0`), passed as its address.
const SAY_TO_COMPLETION_CALLBACK: u32 = 0x0057_90f0;
/// Size of the sound handle `SayTo` keeps on its stack (`EBP-0x3c..-0x30`).
const SOUND_HANDLE_SIZE: u32 = 0x0c;

/// `-1.0` (`float`), stored at +0x78 of the speaking actor.
const MINUS_ONE: u32 = 0x0101_2054;
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;

/// The two handlers' shared body: the actor `thisObj` is (by `__RTDynamicCast`), unless one of
/// its checks (`00440da0`, `00440d80`, virtual slot `0x360`) is true, evaluates its package with
/// `Actor::EvaluatePackage(0, reset)`. Always true.
fn evaluate_package_unless_busy(e: &mut Engine, a: ScriptArgs, reset: u32) -> bool {
    let actor = e
        .call(
            DYNAMIC_CAST,
            &args![a.this_obj, 0u32, RTTI_TES_OBJECT_REFR, RTTI_ACTOR, 0u32],
        )
        .u32();
    if actor != 0
        && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
        && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
        && !e.vcall(actor, 0x360, &args![]).bool()
    {
        typed_call!(
            crate::ai::FAMILY,
            0x008a_6ce0,
            crate::ai::actor_packages::evaluate_package(
                e,
                crate::word_as(actor),
                0u8,
                crate::word_as(reset)
            )
        );
    }
    true
}

// Typed from 005c90d0
pub fn dialogue_item_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::interface::FAMILY,
        0x0083_c670,
        crate::interface::dialogue_item::dialogue_item_destructor(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 005c9100
pub fn say_to(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    // The parsed locals, in the order passed: target, topic, third, fourth.
    let Some([target, topic, third_param, fourth_param]) = a.parse_into(e, [0, 0, 0, 0]) else {
        return false;
    };
    let say_flag = u32::from(third_param as i32 > 0);

    let saved_word = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(SAY_TO_GUARD_OBJECT))
    );
    let saved = e.mem.u32(saved_word);
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_ce80,
        crate::game_update::tes_settings::set_word_4_through(
            e,
            crate::word_as(SAY_TO_GUARD_OBJECT),
            0x7fff_ffffu32
        )
    );

    let this_obj = a.this_obj.addr();
    let mut speaker = 0u32;
    if e.vcall(this_obj, 0x100, &args![]).bool() {
        speaker = this_obj;
    }

    if speaker != 0 && target != 0 {
        say_to_actor(e, speaker, target, topic, fourth_param, say_flag);
    } else if this_obj != 0 {
        let mut speaks = e.vcall(this_obj, 0x1d0, &args![]).u32() != 0;
        if !speaks && e.vcall(this_obj, 0xfc, &args![]).bool() {
            let object = typed_call!(
                crate::forms::FAMILY,
                0x005e_3fa0,
                crate::forms::run_005e::explosion_id(e, crate::word_as(this_obj))
            );
            speaks = e.vcall(object, 0x1d0, &args![]).u32() != 0;
        }
        if speaks {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_ad20,
                crate::cell_refs::components::tesobjectrefr_set_say_to_topic(
                    e,
                    crate::word_as(this_obj),
                    crate::word_as(topic)
                )
            );
            let item = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0061_b320, crate::forms::record_values::tes_topic_create_dialogue_item(e, crate::word_as(topic), crate::word_as(this_obj), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32)); words topic, this_obj, 0u32, 0u32, 0u32, 0u32)).u32();
            if item != 0 {
                let info = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item));
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_ace0,
                    crate::cell_refs::components::tesobjectrefr_set_say_to_topic_info(
                        e,
                        crate::word_as(this_obj),
                        crate::word_as(info)
                    )
                );
            }
            e.with_stack(SOUND_HANDLE_SIZE, |e, handle| {
                e.vcall(
                    this_obj,
                    0x13c,
                    &args![handle, topic, target, 0u32, 0u32, 0u32, 0u32, say_flag],
                );
                let word = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this_obj));
                engine_core::typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8e60,
                    crate::bs_audio::handle::set_completion_callback(
                        e,
                        crate::word_as(handle),
                        crate::word_as(SAY_TO_COMPLETION_CALLBACK),
                        crate::word_as(word)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
                );
            });
        }
    }

    typed_call!(
        crate::game_update::FAMILY,
        0x0045_ce80,
        crate::game_update::tes_settings::set_word_4_through(
            e,
            crate::word_as(SAY_TO_GUARD_OBJECT),
            crate::word_as(saved)
        )
    );
    true
}

/// [`say_to`]'s branch for an actor speaker with a target (`005c91ee` to `005c9412`).
fn say_to_actor(
    e: &mut Engine,
    speaker: u32,
    target: u32,
    topic: u32,
    fourth_param: u32,
    say_flag: u32,
) {
    typed_call!(
        crate::ai::FAMILY,
        0x0093_4250,
        crate::ai::mobile_object_dialogue::stop_current_dialogue(e, crate::word_as(speaker))
    );
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker)) == 0 {
        return;
    }
    if e.vcall(speaker, 0x22c, &args![1u32]).bool() {
        return;
    }
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target)) == 0 {
        return;
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
    e.vcall(process, 0x370, &args![0u32]);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
    e.vcall(process, 0x224, &args![]);
    if engine_core::abi::RetVal::into_ret(typed_call!(
        crate::ai::FAMILY,
        0x0093_1850,
        crate::ai::mobile_object::current_process_type(e, crate::word_as(speaker))
    ))
    .u32()
        == 0
    {
        if fourth_param == 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
            e.vcall(process, 0x648, &args![0u32]);
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
            e.vcall(process, 0x628, &args![speaker]);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_bd60,
                crate::cell_refs::fields::tesobjectrefr_write_u32_at_70(
                    e,
                    crate::word_as(target),
                    crate::word_as(speaker)
                )
            );
        }
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
        e.vcall(process, 0x648, &args![0u32]);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
        e.vcall(process, 0x628, &args![target]);
    }

    let player = e.global::<u32>(PLAYER);
    let mut run_at_once = typed_call!(
        crate::ai::FAMILY,
        0x0094_df60,
        crate::ai::movement::is_sleeping_or_resting(e, crate::word_as(player))
    );
    if !run_at_once {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
        run_at_once = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) != 0;
    }
    if !run_at_once
        && typed_call!(
            crate::ai::FAMILY,
            0x0087_f3d0,
            crate::ai::actor_core_values::get_essential(e, crate::word_as(speaker))
        )
    {
        run_at_once = typed_call!(
            crate::dispatch::FAMILY,
            0x004f_8960,
            crate::dispatch::refs::word_108(e, crate::word_as(speaker))
        ) == 6;
    }

    if run_at_once {
        let item = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0061_b320, crate::forms::record_values::tes_topic_create_dialogue_item(e, crate::word_as(topic), crate::word_as(speaker), crate::word_as(target), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(1u32)); words topic, speaker, target, 0u32, 0u32, 1u32)).u32();
        if item != 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0083_c7b0,
                crate::interface::dialogue_item::dialogue_item_first_response(
                    e,
                    crate::word_as(item)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0083_c820,
                crate::interface::dialogue_item::dialogue_item_get_current_response(
                    e,
                    crate::word_as(item)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0083_c850,
                crate::interface::dialogue_item::dialogue_item_run_result(
                    e,
                    crate::word_as(item),
                    0u32
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0083_c850,
                crate::interface::dialogue_item::dialogue_item_run_result(
                    e,
                    crate::word_as(item),
                    1u32
                )
            );
            let flags = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(speaker)
                )
            );
            e.call(SCRIPT_SET_ACTION_FLAG, &args![topic, flags, 0x40000u32]);
            typed_call!(
                FAMILY,
                0x005c_90d0,
                dialogue_item_scalar_deleting_destructor(e, Ptr::new(item), 1)
            );
        }
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_bd60,
            crate::cell_refs::fields::tesobjectrefr_write_u32_at_70(
                e,
                crate::word_as(speaker),
                crate::word_as(target)
            )
        );
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
        e.vcall(
            process,
            0x2a4,
            &args![speaker, topic, say_flag, 0u32, 1u32, 1u32],
        );
    }
}

// Typed from 005c9530
pub fn reset_ai(e: &mut Engine, a: ScriptArgs) -> bool {
    evaluate_package_unless_busy(e, a, 1)
}

// Typed from 005c95a0
pub fn evaluate_package(e: &mut Engine, a: ScriptArgs) -> bool {
    evaluate_package_unless_busy(e, a, 0)
}

/// Says `topic` through `speaker`'s vtable slot +0x13c (with the sound handle `handle`, the
/// `listener` word and the flags), the topic and its info set on `this_obj` first
/// (`SetSayToTopic`, and `SetSayToTopicInfo` with the `0084e3a0` word of the dialogue item
/// `CreateDialogueItem` makes for `speaker`), then the handle's completion callback.
#[allow(clippy::too_many_arguments)]
fn say_through(
    e: &mut Engine,
    this_obj: u32,
    speaker: u32,
    listener: u32,
    topic: u32,
    subtitles: u32,
    flag_c: u32,
    flag_a: u32,
    handle: Ptr,
) {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ad20,
        crate::cell_refs::components::tesobjectrefr_set_say_to_topic(
            e,
            crate::word_as(this_obj),
            crate::word_as(topic)
        )
    );
    let item = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0061_b320, crate::forms::record_values::tes_topic_create_dialogue_item(e, crate::word_as(topic), crate::word_as(speaker), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32)); words topic, speaker, 0u32, 0u32, 0u32, 0u32)).u32();
    if item != 0 {
        let info = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_ace0,
            crate::cell_refs::components::tesobjectrefr_set_say_to_topic_info(
                e,
                crate::word_as(this_obj),
                crate::word_as(info)
            )
        );
    }
    e.vcall(
        speaker,
        0x13c,
        &args![handle, topic, listener, subtitles, flag_c, 0u32, 0u32, flag_a],
    );
    let word = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this_obj));
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8e60,
        crate::bs_audio::handle::set_completion_callback(
            e,
            crate::word_as(handle),
            crate::word_as(SAY_TO_COMPLETION_CALLBACK),
            crate::word_as(word)
        )
    );
}

// Typed from 005c8a50
/// A script command handler (the standard eight-word `cdecl` signature; no code reference, so
/// reached through the command table; its `CommandInfo` entry was not looked up): sets
/// `*result` to 0, parses a topic, an integer `a`, a reference, and the integers `b` and `c`,
/// false when they do not parse. With a topic, and the word `0043d4d0` answers for `011cd378`
/// saved and set to `0x7fffffff` (`0045ce80`) meanwhile:
///
/// - `thisObj` an actor (`__RTDynamicCast` to `Actor`) with a `008d8520` object whose slot
///   +0x22c(1) answers false: -1.0 at the actor's +0x78, the object's slots +0x370(0) and
///   +0xac; with process type 0 the object's slots +0x674(2), +0x648(0), +0x628 (with +0x674's
///   answer) and +0x224; otherwise, with `b` nonzero, the topic is said through the actor's
///   slot +0x408 (handle, topic, actor, `b != 0`, `c > 0`, 0, 0) with its completion callback,
///   and true is answered at once (the saved word is not restored on this path). Then the line
///   is run at once as a dialogue item (first response, both result scripts, the action flag
///   0x40000, deleted) when the player sleeps or rests, the object's `0045cd60` is nonzero, or
///   the actor is essential with `004f8960` = 6; else the object's slot +0x2a4 (actor, topic,
///   `a > 0`, 0, 1, 1).
/// - Such an actor whose slot +0x22c(1) answers true, or without the object: when it has the
///   object, the topic's action flag 0x40000 and the object's slot +0x88(0).
/// - A non-actor `thisObj` with a reference given: a temporary reference of form type 0x3b
///   (`CreateReference`) for that reference at `thisObj`'s slot +0x1f4 location says the topic
///   (slot +0x13c with itself as the listener), then is deleted (its slot +0x10 with 1).
/// - Otherwise, when `thisObj` (or its `005e3fa0` object) answers slot +0x1d0, `thisObj` says
///   it (slot +0x13c with no listener).
///
/// Then the saved word is restored; true.
pub fn fn_005c8a50(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    let Some([topic, int_a, reference, int_b, int_c]) = a.parse_into(e, [0, 0, 0, 0, 0]) else {
        return false;
    };
    let flag_a = u32::from(int_a as i32 > 0);
    let flag_b = u32::from(int_b != 0);
    let flag_c = u32::from(int_c as i32 > 0);
    let this_obj = a.this_obj.addr();
    let actor = e
        .call(
            DYNAMIC_CAST,
            &args![this_obj, 0u32, RTTI_TES_OBJECT_REFR, RTTI_ACTOR, 0u32],
        )
        .u32();
    let saved_word = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(SAY_TO_GUARD_OBJECT))
    );
    let saved = e.mem.u32(saved_word);
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_ce80,
        crate::game_update::tes_settings::set_word_4_through(
            e,
            crate::word_as(SAY_TO_GUARD_OBJECT),
            0x7fff_ffffu32
        )
    );

    if topic != 0 {
        if actor != 0 {
            let has_process =
                typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0;
            if has_process && !e.vcall(actor, 0x22c, &args![1u32]).bool() {
                let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
                e.mem.set_u32(actor + 0x78, minus_one);
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                e.vcall(process, 0x370, &args![0u32]);
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                e.vcall(process, 0xac, &args![]);
                if engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::ai::FAMILY,
                    0x0093_1850,
                    crate::ai::mobile_object::current_process_type(e, crate::word_as(actor))
                ))
                .u32()
                    == 0
                {
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    let value = e.vcall(process, 0x674, &args![2u32]).u32();
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    e.vcall(process, 0x648, &args![0u32]);
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    e.vcall(process, 0x628, &args![value]);
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    e.vcall(process, 0x224, &args![]);
                } else if int_b != 0 {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_ad20,
                        crate::cell_refs::components::tesobjectrefr_set_say_to_topic(
                            e,
                            crate::word_as(actor),
                            crate::word_as(topic)
                        )
                    );
                    let item = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0061_b320, crate::forms::record_values::tes_topic_create_dialogue_item(e, crate::word_as(topic), crate::word_as(actor), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32)); words topic, actor, 0u32, 0u32, 0u32, 0u32)).u32();
                    if item != 0 {
                        let info = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item));
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0057_ace0,
                            crate::cell_refs::components::tesobjectrefr_set_say_to_topic_info(
                                e,
                                crate::word_as(this_obj),
                                crate::word_as(info)
                            )
                        );
                    }
                    e.with_stack(SOUND_HANDLE_SIZE, |e, handle| {
                        e.vcall(
                            actor,
                            0x408,
                            &args![handle, topic, actor, flag_b, flag_c, 0u32, 0u32],
                        );
                        let word =
                            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this_obj));
                        engine_core::typed_call!(
                            crate::bs_audio::FAMILY,
                            0x00ad_8e60,
                            crate::bs_audio::handle::set_completion_callback(
                                e,
                                crate::word_as(handle),
                                crate::word_as(SAY_TO_COMPLETION_CALLBACK),
                                crate::word_as(word)
                            )
                        );
                        typed_call!(
                            crate::dispatch::FAMILY,
                            0x0048_3710,
                            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
                        );
                    });
                    return true;
                }
                let player = e.global::<u32>(PLAYER);
                let mut run_at_once = typed_call!(
                    crate::ai::FAMILY,
                    0x0094_df60,
                    crate::ai::movement::is_sleeping_or_resting(e, crate::word_as(player))
                );
                if !run_at_once {
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    run_at_once =
                        typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) != 0;
                }
                if !run_at_once
                    && typed_call!(
                        crate::ai::FAMILY,
                        0x0087_f3d0,
                        crate::ai::actor_core_values::get_essential(e, crate::word_as(actor))
                    )
                {
                    run_at_once = typed_call!(
                        crate::dispatch::FAMILY,
                        0x004f_8960,
                        crate::dispatch::refs::word_108(e, crate::word_as(actor))
                    ) == 6;
                }
                if run_at_once {
                    let item = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0061_b320, crate::forms::record_values::tes_topic_create_dialogue_item(e, crate::word_as(topic), crate::word_as(actor), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(1u32)); words topic, actor, 0u32, 0u32, 0u32, 1u32)).u32();
                    if item != 0 {
                        typed_call!(
                            crate::interface::FAMILY,
                            0x0083_c7b0,
                            crate::interface::dialogue_item::dialogue_item_first_response(
                                e,
                                crate::word_as(item)
                            )
                        );
                        typed_call!(
                            crate::interface::FAMILY,
                            0x0083_c820,
                            crate::interface::dialogue_item::dialogue_item_get_current_response(
                                e,
                                crate::word_as(item)
                            )
                        );
                        typed_call!(
                            crate::interface::FAMILY,
                            0x0083_c850,
                            crate::interface::dialogue_item::dialogue_item_run_result(
                                e,
                                crate::word_as(item),
                                0u32
                            )
                        );
                        typed_call!(
                            crate::interface::FAMILY,
                            0x0083_c850,
                            crate::interface::dialogue_item::dialogue_item_run_result(
                                e,
                                crate::word_as(item),
                                1u32
                            )
                        );
                        let flags = typed_call!(
                            crate::scripts::FAMILY,
                            0x005d_43c0,
                            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                                e,
                                crate::word_as(actor)
                            )
                        );
                        e.call(SCRIPT_SET_ACTION_FLAG, &args![topic, flags, 0x40000u32]);
                        typed_call!(
                            FAMILY,
                            0x005c_90d0,
                            dialogue_item_scalar_deleting_destructor(e, Ptr::new(item), 1)
                        );
                    }
                } else {
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    e.vcall(
                        process,
                        0x2a4,
                        &args![actor, topic, flag_a, 0u32, 1u32, 1u32],
                    );
                }
            } else if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
                let flags = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(actor)
                    )
                );
                e.call(SCRIPT_SET_ACTION_FLAG, &args![topic, flags, 0x40000u32]);
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                e.vcall(process, 0x88, &args![0u32]);
            }
        } else if this_obj != 0 && reference != 0 {
            let temporary = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_4480,
                crate::cell_refs::refr_lifecycle::create_reference(e, crate::word_as(0x3bu32), 0u8)
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0048_4490,
                crate::forms::tesform::set_temporary(e, crate::word_as(temporary))
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5690,
                crate::cell_refs::operations::tes_object_refr_set_object_reference(
                    e,
                    crate::word_as(temporary),
                    crate::word_as(reference)
                )
            );
            let location = e.vcall(this_obj, 0x1f4, &args![]).u32();
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5830,
                crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                    e,
                    crate::word_as(temporary),
                    crate::word_as(location)
                )
            );
            e.with_stack(SOUND_HANDLE_SIZE, |e, handle| {
                say_through(
                    e, this_obj, temporary, temporary, topic, flag_b, flag_c, flag_a, handle,
                );
                if temporary != 0 {
                    e.vcall(temporary, 0x10, &args![1u32]);
                }
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
                );
            });
        } else {
            let mut speaks = e.vcall(this_obj, 0x1d0, &args![]).u32() != 0;
            if !speaks && e.vcall(this_obj, 0xfc, &args![]).bool() {
                let object = typed_call!(
                    crate::forms::FAMILY,
                    0x005e_3fa0,
                    crate::forms::run_005e::explosion_id(e, crate::word_as(this_obj))
                );
                speaks = e.vcall(object, 0x1d0, &args![]).u32() != 0;
            }
            if speaks {
                e.with_stack(SOUND_HANDLE_SIZE, |e, handle| {
                    say_through(
                        e, this_obj, this_obj, 0, topic, flag_b, flag_c, flag_a, handle,
                    );
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0048_3710,
                        crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
                    );
                });
            }
        }
    }

    typed_call!(
        crate::game_update::FAMILY,
        0x0045_ce80,
        crate::game_update::tes_settings::set_word_4_through(
            e,
            crate::word_as(SAY_TO_GUARD_OBJECT),
            crate::word_as(saved)
        )
    );
    true
}

// Typed from 005c9610
pub fn player_command(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    let player: u32 = e.global(PLAYER);
    engine_core::typed_call!(crate::ai::FAMILY, 0x0095_2830, crate::ai::actor_state::playercharacter_test_frame_bytes(e, crate::word_as(player), crate::word_as(value), crate::word_as(1u32), crate::word_as(0u32)); words player, value, 1u32, 0u32);
    true
}
