//! The script command bodies of `tesscriptfunctions_p6.rs` from `005d21e0` to `005d4af0`: the
//! commands, their echoes and the small helpers between them, typed as members of the scripts
//! family. The water shader commands are in [`super::water`].
//!
//! A body is `cdecl`: the eight stack words ([`ScriptArgs`]), the result in `AL`. The bodies hand
//! their arguments to `Script::ParseParameters` (`005accb0`, by address) and read the game's
//! globals at their addresses. Every callee stays by address except the family's own typed ones.
//!
//! **Threads and floats.** The commands run where the script runs, on the main thread or an AI
//! thread (the family says `Threads::Both`): the doubles are computed as the translation does and
//! rounded where it stores a float.

pub mod a;
pub mod b;
pub mod c;

use super::run::{list_is_empty, list_item, list_next};
pub use super::script_args::ScriptArgs;
use super::FAMILY;
use crate::crt;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_step;
use engine_core::{args, typed_call, Engine};

// ---- Callees (by exe address) -----------------------------------------------------------

/// `Script::ParseParameters` (Xbox PDB), `cdecl`, varargs.
const PARSE_PARAMETERS: u32 = 0x005a_ccb0;
/// The console print: format address first, `double` arguments take two words (`cdecl`).
const CONSOLE_PRINT: u32 = 0x0070_3c00;
/// RTTI type descriptor of `TESObjectREFR` (`.?AVTESObjectREFR@@`).
const RTTI_TES_OBJECT_REFR: u32 = 0x0118_41cc;
/// RTTI type descriptor of `Actor` (`.?AVActor@@`).
const RTTI_ACTOR: u32 = 0x0118_46d4;
/// RTTI type descriptor of `TESObject` (`.?AVTESObject@@`).
const RTTI_TES_OBJECT: u32 = 0x0118_3128;
/// RTTI type descriptor of `TESValueForm` (`.?AVTESValueForm@@`).
const RTTI_TES_VALUE_FORM: u32 = 0x0118_6b6c;

/// `thiscall` on a reference: the name of the reference (the full name of its base form).
const GET_REFERENCE_NAME: u32 = 0x0055_d520;

/// `cdecl` (`p, q, r, s, v`), result in `ST0`: `((v - r) / (s - r)) * (q - p) + p`.
const LERP: u32 = 0x004b_3ab0;

/// `ImageSpaceModifierInstanceForm::Trigger` (Xbox PDB), `cdecl` (`modifier, strength, 0`).
/// `thiscall` on a reference, no arguments (`0055f970`): unloads its 3D.
const REFERENCE_UNLOAD_3D: u32 = 0x0055_f970;
/// `cdecl` (`owner, 0x1156, reference, double`).
const SEND_REFERENCE_EVENT: u32 = 0x0087_a8b0;

// ---- Globals ----------------------------------------------------------------------------

/// The `PlayerCharacter` singleton pointer.
const PLAYER: u32 = 0x011d_ea3c;
/// The TES singleton pointer.
const TES_SINGLETON: u32 = 0x011d_ea10;
/// The process lists singleton.
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// The model loader pointer.
const MODEL_LOADER: u32 = 0x011c_3b3c;
/// The data handler pointer (the quest list is at `+0x118`).
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The game setting `005d3b90` reads.
const EVENT_SETTING: u32 = 0x011c_3ea4;
/// `float` `-1.0`.
const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
/// `double` `0.0`.
const DOUBLE_ZERO: u32 = 0x0101_2060;
/// `double` `100.0`.
const DOUBLE_HUNDRED: u32 = 0x0101_7a40;
/// `float` the refraction power is limited to (`10.0`).
const REFRACTION_LIMIT: u32 = 0x0101_7b78;
/// `float` the refraction power of the player is set to in the first branch of `005d3f10`.
const PLAYER_REFRACTION: u32 = 0x0107_a214;
/// Byte at `+0x268` of the TLS block: commands echo to the console when set.
const TLS_ECHO: u32 = 0x268;
/// The table the entity lookup searches.
const ENTITY_TABLE: u32 = 0x0126_81c0;
/// Callback `005d3c20` hands to `00c68ec0`.
const ENTITY_CALLBACK: u32 = 0x005d_3c70;
/// Event code `005d3b90` sends.
const EVENT_CODE_1156: u32 = 0x1156;
/// Pointer to the object whose field `+0x128` `005d45c0` clears and for which `005d45e0` calls
/// `0079ffb0`.
const MAP_MENU: u32 = 0x011d_a368;
/// Byte: set by `005d4580` while it runs.
const MAP_MENU_BUSY_FLAG: u32 = 0x0120_04fc;
/// `int`: the maximum anisotropy level `005d4660` sets.
const MAX_ANISOTROPY: u32 = 0x011a_9608;
/// Byte: `005d47c0` clears the adapted light when it is set.
const HDR_ACTIVE_FLAG: u32 = 0x011f_941e;
/// Bit mask of the shadow categories `005d4870` toggles.
const SHADOW_CATEGORY_MASK: u32 = 0x011a_d82c;
/// Byte: `005d49c0` stores whether its parsed value is non-zero.
const SWITCH_FLAG: u32 = 0x0126_82f8;
/// Byte: `005d4a30` stores its argument.
const SWITCH_FLAG_SAVED: u32 = 0x011d_ea2a;

// ---- Virtual slots ----------------------------------------------------------------------

/// Virtual slot `0x14` of a model component (`form + 0x18`): the model path.
const MODEL_PATH_SLOT: u32 = 0x14;
/// Virtual slot `0x100` of a reference: whether it is an actor (`AL`).
const REFR_IS_ACTOR_SLOT: u32 = 0x100;
/// Virtual slot `0x48` (`flags`): marks the object changed.
const MARK_CHANGED_SLOT: u32 = 0x48;
/// Virtual slot `0x1d0` of a reference, no arguments: the object whose shader properties the
/// commands change.
const REFR_GET_TARGET_SLOT: u32 = 0x1d0;
/// Virtual slot `0x5b0` of the actor's process (`float`): sets the alpha.
const PROCESS_SET_ALPHA_SLOT: u32 = 0x5b0;
/// Virtual slot `0x5b8` of the actor's process (`float`): sets the refraction.
const PROCESS_SET_REFRACTION_SLOT: u32 = 0x5b8;
/// Virtual slot `0x384` of an `Actor` (`enable, power`).
const ACTOR_SET_REFRACTION_SLOT: u32 = 0x384;
/// Virtual slot `0x41c` of an `Actor` (`float`).
const ACTOR_SLOT_41C: u32 = 0x41c;
/// Virtual slot `0xc` of a character proxy's object (`float`).
const PROXY_OBJECT_SLOT_C: u32 = 0xc;
/// Virtual slot `0x10` of a reference (`1`): deletes it.
const REFR_DELETE_SLOT: u32 = 0x10;

// ---- String literals (addresses in the exe's data) --------------------------------------

/// `"Visual effect has been removed from reference"`
const MSG_EFFECT_REMOVED_UNNAMED: u32 = 0x0103_be28;
/// `"Visual effect has been removed from %s"`
const MSG_EFFECT_REMOVED: u32 = 0x0103_be58;
/// `"GetNoRumors >> %0.2f"`
const MSG_GET_NO_RUMORS: u32 = 0x0103_be80;
/// `"GetWhichSerivce >> %0.2f"`
const MSG_GET_WHICH_SERVICE: u32 = 0x0103_be98;
/// `"Is actor riding horse >> %0.2f"`
const MSG_IS_ACTOR_RIDING_HORSE: u32 = 0x0103_beb4;
/// `"Actor players last ridden horse >> %0.2f"`
const MSG_PLAYERS_LAST_RIDDEN_HORSE: u32 = 0x0103_bed4;
/// `"Actor is in lava >> %0.2f"`
const MSG_IN_LAVA: u32 = 0x0103_bf00;
/// `"All Quests Enabled."`
const MSG_ALL_QUESTS_ENABLED: u32 = 0x0103_c408;
/// `"All Quest Stages Completed."`
const MSG_ALL_STAGES_COMPLETED: u32 = 0x0103_c41c;
/// `"Deleted all non persistent actors in high process."`
const MSG_FLUSHED_ACTORS: u32 = 0x0103_c438;
/// `"No reference to flush"`
const MSG_NO_REFERENCE_TO_FLUSH: u32 = 0x0103_c46c;
/// `"Deleting reference %s"`
const MSG_DELETING_REFERENCE: u32 = 0x0103_c484;
/// `"Fog of war - %s."`
const MSG_FOG_OF_WAR: u32 = 0x0103_c49c;
/// `"ENABLED"`
const TEXT_ENABLED: u32 = 0x0103_c4b0;
/// `"DISABLED"`
const TEXT_DISABLED: u32 = 0x0103_c4b8;
/// `"Maxaniso set to %d"`
const MSG_MAX_ANISO: u32 = 0x0103_c4c4;
/// `"Shadows %s: %s"`
const MSG_SHADOWS: u32 = 0x0103_c4d8;
/// `"Shadow object type must be [0,6]"`
const MSG_SHADOW_TYPE_RANGE: u32 = 0x0103_c518;
/// The names of the shadow categories 0 to 6.
const SHADOW_CATEGORY_NAMES: [u32; 7] = [
    0x0103_c508,
    0x0103_c4f8,
    0x0102_94a4,
    0x0101_ec1c,
    0x0102_95c4,
    0x0103_c4f0,
    0x0103_c4e8,
];
/// `"Off"`
const TEXT_OFF: u32 = 0x0103_99b8;
/// `"On"`
const TEXT_ON: u32 = 0x0103_99bc;
/// `"%s"`
const FORMAT_STRING: u32 = 0x0101_9f08;
/// `"Actor counts friendly hits"`
const TEXT_COUNTS_FRIENDLY_HITS: u32 = 0x0103_c3ac;
/// `"Actor ignores friendly hits"`
const TEXT_IGNORES_FRIENDLY_HITS: u32 = 0x0103_c3c8;
/// `"%s has been set to a VALUE of %i"`
const MSG_SET_ITEM_VALUE: u32 = 0x0103_c3e4;
/// `"%s refraction has been set to %f"`
const MSG_REFRACTION_SET: u32 = 0x0103_9b40;
/// `"IsEssential >> %0.2f"`
const MSG_IS_ESSENTIAL: u32 = 0x0103_c53c;
/// `"IsActor >> %0.2f"`
const MSG_IS_ACTOR: u32 = 0x0103_c554;
/// `"Player is moving to new area >> %0.2f"`
const MSG_PLAYER_MOVING_TO_NEW_AREA: u32 = 0x0103_c568;

/// `Script::IsInInteriorConditionFunction` (Xbox PDB), `cdecl` (`thisObj, argument, 0, result`).
const IS_IN_INTERIOR_CONDITION: u32 = 0x005a_3270;
/// `Script::GetPCMiscStatConditionFunction` (Xbox PDB).
const GET_PC_MISC_STAT_CONDITION: u32 = 0x005a_3310;
/// `Script::IsActorEvilConditionFunction` (Xbox PDB).
const IS_ACTOR_EVIL_CONDITION: u32 = 0x005a_3390;
/// `Script::IsActorVictimConditionFunction` (Xbox PDB).
const IS_ACTOR_VICTIM_CONDITION: u32 = 0x005a_3460;
/// Condition function `005a3570`.
const PROCESS_TEST_60_CONDITION: u32 = 0x005a_3570;
/// Condition function `005a35f0` (`GetNoRumors`).
const GET_NO_RUMORS_CONDITION: u32 = 0x005a_35f0;
/// Condition function `005a3650` (`GetWhichService`).
const GET_WHICH_SERVICE_CONDITION: u32 = 0x005a_3650;
/// Condition function `005a3670` (`IsActorRidingHorse`).
const IS_ACTOR_RIDING_HORSE_CONDITION: u32 = 0x005a_3670;
/// Condition function `005a2a50` (the player's last ridden horse).
const IS_PLAYERS_LAST_RIDDEN_HORSE_CONDITION: u32 = 0x005a_2a50;
/// `Script::IsInDangerousWaterConditionFunction` (Xbox PDB).
const IS_IN_DANGEROUS_WATER_CONDITION: u32 = 0x005a_36b0;
/// Condition function `005a3760` (`GetIgnoreFriendlyHits`).
const GET_IGNORE_FRIENDLY_HITS_CONDITION: u32 = 0x005a_3760;
/// `Script::IsEssentialConditionFunction` (Xbox PDB).
const IS_ESSENTIAL_CONDITION: u32 = 0x005a_3980;
/// Condition function `005a39d0` (`IsActor`).
const IS_ACTOR_CONDITION: u32 = 0x005a_39d0;
/// Condition function `005a3a00` (`IsPlayerMovingIntoNewSpace`).
const IS_PLAYER_MOVING_INTO_NEW_SPACE_CONDITION: u32 = 0x005a_3a00;

// ---- Helpers ---------------------------------------------------------------------------

/// `Script::ParseParameters` with the seven fixed words and the given output addresses: its `AL`.
pub(crate) fn parse(e: &mut Engine, a: ScriptArgs, outs: &[u32]) -> bool {
    a.parse(e, outs)
}

/// [`parse`] with `N` word-sized locals (the stack slots the game passes by address) initialised
/// to `init`. `None` when the parameters do not parse, otherwise the values left in the locals.
pub(crate) fn parse_params<const N: usize>(
    e: &mut Engine,
    a: ScriptArgs,
    init: [u32; N],
) -> Option<[u32; N]> {
    a.parse_into(e, init)
}

pub(crate) fn console_print(e: &mut Engine, words: &[u32]) {
    e.call(CONSOLE_PRINT, words);
}

pub(super) fn on_off(enabled: bool) -> u32 {
    if enabled {
        TEXT_ON
    } else {
        TEXT_OFF
    }
}

/// Whether the TLS echo flag (commands print their result) is set.
pub(crate) fn echo_enabled(e: &mut Engine) -> bool {
    let tls = e.tls();
    e.mem.u8(tls + TLS_ECHO) != 0
}

/// The player pointer.
pub(super) fn player(e: &Engine) -> Ptr {
    Ptr::new(e.global::<u32>(PLAYER))
}

/// `__RTDynamicCast` of `object` from `TESObjectREFR` to `Actor`.
fn actor_of(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            0u32,
            crate::word_as(RTTI_TES_OBJECT_REFR),
            crate::word_as(RTTI_ACTOR),
            0u32
        )
    )
}

/// Calls a condition function with the command's `thisObj`, `argument`, 0 and the result double:
/// its `AL`.
pub(super) fn call_condition(e: &mut Engine, function: u32, a: ScriptArgs, argument: u32) -> bool {
    e.call(function, &args![a.this_obj, argument, 0u32, a.result])
        .bool()
}

/// [`call_condition`], echoing the result double with `format` when the TLS flag is set.
fn condition_with_echo(e: &mut Engine, a: ScriptArgs, function: u32, format: u32) -> bool {
    let verdict = call_condition(e, function, a, 0);
    echo_condition(e, a, format);
    verdict
}

pub(super) fn echo_condition(e: &mut Engine, a: ScriptArgs, format: u32) {
    if echo_enabled(e) {
        let value = e.mem.f64(a.result.addr());
        console_print(e, &args![format, value]);
    }
}

/// [`condition_with_echo`] for the commands that always answer true.
fn condition_echo_then_true(e: &mut Engine, a: ScriptArgs, function: u32, format: u32) -> bool {
    condition_with_echo(e, a, function, format);
    true
}

/// The CRT's `_ftol2` of a `float`, as the signed integer the exe compares it as.
#[allow(clippy::cast_possible_truncation)]
pub(crate) fn float_to_int(e: &mut Engine, value: f32) -> i32 {
    let long: u64 = typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, f64::from(value))
    );
    long as u32 as i32
}

/// `FLOAT_MIN(upper, FLOAT_MAX(0.0, value))`.
fn limit_to(e: &mut Engine, value: f32, upper: f32) -> f32 {
    let floor = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, 0.0f32, crate::word_as(value))
    );
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(e, crate::word_as(upper), crate::word_as(floor))
    )
}

// ---- The typed functions ---------------------------------------------------------------

// Typed from 005d21e0
/// `Script::StopMagicEffect` (Xbox PDB): parses a form and a `float` (which starts at -1.0 and is
/// not used). When the form's model component has a path, the process lists remove its visual
/// effect from `thisObj` (the player when none). With the TLS echo flag set, the console says the
/// visual effect has been removed from the reference's name, or from "reference" when it has none.
pub fn script_stop_magic_effect(e: &mut Engine, a: ScriptArgs) -> bool {
    let minus_one = e.global::<u32>(FLOAT_MINUS_ONE);
    let Some([form, _unused_scale]) = parse_params(e, a, [0, minus_one]) else {
        return false;
    };
    let mut this_obj = a.this_obj;
    if this_obj.is_null() {
        this_obj = player(e);
    }
    if form != 0 {
        // The model component of the form, `TESForm + 0x18`.
        let model = form + 0x18;
        if typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(e, crate::word_as(model))
        ) > 0
        {
            let path = e.vcall(model, MODEL_PATH_SLOT, &args![]).u32();
            typed_call!(
                crate::ai::FAMILY,
                0x0097_4b80,
                crate::ai::process_lists::fn_00974b80(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(this_obj),
                    crate::word_as(path)
                )
            );
        }
    }
    if echo_enabled(e) {
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(this_obj))
        ) == 0
        {
            console_print(e, &args![MSG_EFFECT_REMOVED_UNNAMED]);
        } else {
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(this_obj))
            );
            console_print(e, &args![MSG_EFFECT_REMOVED, name]);
        }
    }
    true
}

// Typed from 005d22d0
/// `Script::PreloadMagicEffect` (Xbox PDB): parses a form; when its model component has a path and
/// `ModelLoader::FindModel` does not already know it, queues the model
/// (`QueueModel(path, 5, 0, 0, 1, 0, 0)`). The key slot `FindModel` is given is a 4-byte stack
/// local.
pub fn script_preload_magic_effect(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([form]) = parse_params(e, a, [0]) else {
        return false;
    };
    if form == 0 {
        return true;
    }
    let model = form + 0x18;
    if typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(model))
    ) == 0
    {
        return true;
    }
    e.with_stack(4, |e, key| {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(key),
                engine_core::Ptr::new(0)
            )
        );
        let loader = e.global::<u32>(MODEL_LOADER);
        let path = e.vcall(model, MODEL_PATH_SLOT, &args![]).u32();
        if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_72a0,
            crate::cell_refs::model_requests::model_loader_find_model(
                e,
                crate::word_as(loader),
                crate::word_as(path),
                crate::word_as(key)
            )
        ))
        .bool()
        {
            let path = e.vcall(model, MODEL_PATH_SLOT, &args![]).u32();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_4040,
                crate::cell_refs::reference_queries::model_loader_queue_model_by_name(
                    e,
                    crate::word_as(loader),
                    crate::word_as(path),
                    crate::word_as(5u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(1u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
        }
        typed_call!(
            crate::magic::FAMILY,
            0x0040_c110,
            crate::magic::operations::invoke_2(e, crate::word_as(key))
        );
    });
    true
}

// Typed from 005d23d0
/// An alpha command: parses a `float`, takes `thisObj` (the player when none) and, when it is an
/// actor with a process, limits the value to 0..1, hands it to slot `0x5b0` of the process and
/// calls `Actor::UpdateAlpha`. Always succeeds once the parameters parse.
pub fn fn_005d23d0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = parse_params(e, a, [0.0f32.to_bits()]) else {
        return false;
    };
    let mut this_obj = a.this_obj;
    if this_obj.is_null() {
        this_obj = player(e);
    }
    if !e
        .vcall(this_obj.addr(), REFR_IS_ACTOR_SLOT, &args![])
        .bool()
        || typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this_obj)) == 0
    {
        return true;
    }
    let value = limit_to(e, f32::from_bits(value), 1.0);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this_obj));
    e.vcall(process, PROCESS_SET_ALPHA_SLOT, &args![value]);
    typed_call!(
        crate::ai::FAMILY,
        0x008c_4640,
        crate::ai::actor_magic::update_alpha(e, crate::word_as(this_obj))
    );
    true
}

// Typed from 005d24a0
/// Parses an object; when it is not null calls `00546b10` with `-1, 0`.
pub fn fn_005d24a0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([object]) = parse_params(e, a, [0]) else {
        return false;
    };
    if object != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6b10,
            crate::cell_refs::reference_queries::tes_object_cell_set_detach_time(
                e,
                crate::word_as(object),
                crate::word_as(0xffff_ffffu32),
                crate::word_as(0u32)
            )
        );
    }
    true
}

// Typed from 005d2500
/// Calls `IsInInteriorConditionFunction(thisObj, 0, 0, result)` and always succeeds.
pub fn fn_005d2500(e: &mut Engine, a: ScriptArgs) -> bool {
    call_condition(e, IS_IN_INTERIOR_CONDITION, a, 0);
    true
}

// Typed from 005d2520
pub fn script_mod_pc_misc_stat(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([stat, amount]) = parse_params(e, a, [0, 0]) else {
        return false;
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_5e10,
        crate::forms::record_values::misc_stat_manager_mod_val(
            e,
            crate::word_as(stat),
            crate::word_as(amount)
        )
    );
    true
}

// Typed from 005d2590
pub fn script_get_pc_misc_stat(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([stat]) = parse_params(e, a, [0]) else {
        return false;
    };
    call_condition(e, GET_PC_MISC_STAT_CONDITION, a, stat);
    true
}

// Typed from 005d25f0
/// The `IsActorEvil` body: `IsActorEvilConditionFunction(thisObj, 0, 0, result)`.
pub fn fn_005d25f0(e: &mut Engine, a: ScriptArgs) -> bool {
    call_condition(e, IS_ACTOR_EVIL_CONDITION, a, 0)
}

// Typed from 005d2610
/// The `IsActorAVictim` body: `IsActorVictimConditionFunction(thisObj, 0, 0, result)`.
pub fn fn_005d2610(e: &mut Engine, a: ScriptArgs) -> bool {
    call_condition(e, IS_ACTOR_VICTIM_CONDITION, a, 0)
}

// Typed from 005d2630
/// The condition function `005a3570(thisObj, 0, 0, result)`.
pub fn fn_005d2630(e: &mut Engine, a: ScriptArgs) -> bool {
    call_condition(e, PROCESS_TEST_60_CONDITION, a, 0)
}

// Typed from 005d2650
pub fn script_get_no_rumors_function(e: &mut Engine, a: ScriptArgs) -> bool {
    condition_with_echo(e, a, GET_NO_RUMORS_CONDITION, MSG_GET_NO_RUMORS)
}

// Typed from 005d26b0
/// Parses a flag; when `thisObj` is an actor, compares the flag with the `0x2000` flag of the
/// actor's base data (`005d2780` on `base form + 0x30`): when they agree the list at `actor + 0x44`
/// is cleared, otherwise it is set to the flag. Then slot `0x48` of the actor is called with
/// `0x80000000`.
pub fn fn_005d26b0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([flag_value]) = parse_params(e, a, [0]) else {
        return false;
    };
    let actor = actor_of(e, a.this_obj.addr());
    if actor != 0 {
        let flag = (flag_value != 0) as u32;
        let base_form = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(actor))
        );
        // The actor base data inside the base form, `+0x30` on PC.
        let current = typed_call!(
            FAMILY,
            0x005d_2780,
            fn_005d2780(e, Ptr::new(base_form + 0x30))
        ) as u32;
        if flag == current {
            let list = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(actor)
                )
            );
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_16b0,
                crate::extra_data::followers::remove_no_rumors(e, crate::word_as(list))
            );
        } else {
            let list = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(actor)
                )
            );
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_1600,
                crate::extra_data::followers::set_no_rumors(
                    e,
                    crate::word_as(list),
                    crate::word_as(flag)
                )
            );
        }
        e.vcall(actor, MARK_CHANGED_SLOT, &args![0x8000_0000u32]);
    }
    true
}

// Typed from 005d2780
/// Whether the flag `0x2000` is set in the flags word at `this + 4` (the base data block of an
/// actor).
pub fn fn_005d2780(e: &mut Engine, this: Ptr) -> u8 {
    typed_call!(crate::forms::FAMILY, 0x0046_1580, crate::forms::methods::tesdatahandler_get_offset(e, crate::word_as(this), 0x2000u32); registers this, 0x2000u32).u8()
}

// Typed from 005d27a0
pub fn script_get_which_service_function(e: &mut Engine, a: ScriptArgs) -> bool {
    condition_with_echo(e, a, GET_WHICH_SERVICE_CONDITION, MSG_GET_WHICH_SERVICE)
}

// Typed from 005d2800
/// `Script::TriggerHitShaderFunction` (Xbox PDB): parses a `float` (default 1.0) and triggers the
/// image space modifier `005d2860` returns with that strength (`Trigger(modifier, strength, 0)`).
pub fn script_trigger_hit_shader_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([strength]) = parse_params(e, a, [1.0f32.to_bits()]) else {
        return false;
    };
    // By address, as the exe calls it (`005d2845`): JIP LN NVSE replaces the function (G123).
    let modifier = e.call(0x005d_2860, &args![]).u32();
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0052_99a0,
        crate::cell_refs::scene_effects::form_trigger(
            e,
            crate::word_as(modifier),
            crate::word_as(f32::from_bits(strength)),
            crate::word_as(0u32)
        )
    ));
    true
}

// Typed from 005d28b0
pub fn script_is_actor_riding_horse_function(e: &mut Engine, a: ScriptArgs) -> bool {
    condition_with_echo(
        e,
        a,
        IS_ACTOR_RIDING_HORSE_CONDITION,
        MSG_IS_ACTOR_RIDING_HORSE,
    )
}

// Typed from 005d2910
pub fn script_is_players_last_ridden_horse_function(e: &mut Engine, a: ScriptArgs) -> bool {
    condition_with_echo(
        e,
        a,
        IS_PLAYERS_LAST_RIDDEN_HORSE_CONDITION,
        MSG_PLAYERS_LAST_RIDDEN_HORSE,
    )
}

// Typed from 005d2970
pub fn script_is_in_dangerous_water_function(e: &mut Engine, a: ScriptArgs) -> bool {
    condition_with_echo(e, a, IS_IN_DANGEROUS_WATER_CONDITION, MSG_IN_LAVA)
}

// Typed from 005d3ae0
/// `Script::Reset3DStateFunction` (Xbox PDB): for a `thisObj`, unloads its 3D and removes the
/// saved animation and the saved Havok data from its extra data list. Always succeeds.
pub fn script_reset_3d_state_function(e: &mut Engine, a: ScriptArgs) -> bool {
    if !a.this_obj.is_null() {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_f970,
            crate::cell_refs::object_refr::fn_0055f970(e, crate::word_as(a.this_obj))
        );
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, a.this_obj.addr())
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_2aa0,
            crate::extra_data::followers::remove_saved_animation(e, crate::word_as(list))
        );
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, a.this_obj.addr())
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_2c20,
            crate::extra_data::followers::remove_saved_havok_data(e, crate::word_as(list))
        );
    }
    true
}

// Typed from 005d3b90
/// Parses a `float`; fails without a `thisObj`. When the integer game setting `011c3ea4` is at
/// most 1 the value goes to [`fn_005d3c20`]; otherwise `0087a8b0(owner, 0x1156, thisObj, value as a
/// double)` is called, `owner` being what `004537b0` returns.
pub fn fn_005d3b90(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = parse_params(e, a, [0]) else {
        return false;
    };
    if a.this_obj.is_null() {
        return false;
    }
    let value = f32::from_bits(value);
    let setting = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(EVENT_SETTING))
    );
    if e.mem.i32(setting) > 1 {
        let owner = typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        );
        e.call(
            SEND_REFERENCE_EVENT,
            &args![owner, EVENT_CODE_1156, a.this_obj, f64::from(value)],
        );
    } else {
        typed_call!(FAMILY, 0x005d_3c20, fn_005d3c20(e, a.this_obj, value));
    }
    true
}

// Typed from 005d3c20
/// Builds a 16-byte stack block (a zero word, a byte 1, the word `0x12`, the `float`) and calls
/// `00c68ec0(object, block, callback)` with `object` the result of slot `0x1d0` of `reference` and
/// the callback [`fn_005d3c70`].
pub fn fn_005d3c20(e: &mut Engine, reference: Ptr, value: f32) {
    e.with_stack(16, |e, block| {
        e.mem.set_u32(block.addr(), 0);
        // Only the low byte of this word is written by the code.
        e.mem.set_u8(block.addr() + 4, 1);
        e.mem.set_u32(block.addr() + 8, 0x12);
        e.mem.set_f32(block.addr() + 12, value);
        let object = e
            .vcall(reference.addr(), REFR_GET_TARGET_SLOT, &args![])
            .u32();
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_8ec0,
            crate::havok::operations::bhkworld_test_offset(
                e,
                crate::word_as(object),
                crate::word_as(block),
                crate::word_as(ENTITY_CALLBACK)
            )
        );
    });
}

// Typed from 005d3c70
/// The callback of [`fn_005d3c20`] (`cdecl`, `entity, block`): finds the object registered for the
/// entity's key; when there is one, hands it the `float` at `block + 0xc` ([`fn_005d3ce0`]) and
/// passes the same `float` to slot `0xc` of the object [`fn_005d3d10`] returns, if any.
pub fn fn_005d3c70(e: &mut Engine, entity: u32, block: Ptr) {
    let key = typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_a820,
        crate::distant_terrain::runs::held_at_10(e, crate::word_as(entity))
    );
    let registered = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(e, crate::word_as(ENTITY_TABLE), crate::word_as(key))
    );
    if registered != 0 {
        let value = e.mem.f32(block.addr() + 0xc);
        typed_call!(FAMILY, 0x005d_3ce0, fn_005d3ce0(e, registered, value));
        let object = typed_call!(FAMILY, 0x005d_3d10, fn_005d3d10(e, registered));
        if object != 0 {
            let value = e.mem.f32(block.addr() + 0xc);
            e.vcall(object, PROXY_OBJECT_SLOT_C, &args![value]);
        }
    }
}

// Typed from 005d3ce0
pub fn fn_005d3ce0(e: &mut Engine, this: u32, value: f32) {
    let proxy = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if proxy != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00ca_88c0,
            crate::havok::rigid_body::rigid_body_set_motion_float_c(
                e,
                crate::word_as(proxy),
                crate::word_as(value)
            )
        );
    }
}

// Typed from 005d3d10
pub fn fn_005d3d10(e: &mut Engine, this: u32) -> u32 {
    let proxy = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if proxy != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00ca_86c0,
            crate::havok::bodies::keyframed_word(e, crate::word_as(proxy))
        )
    } else {
        0
    }
}

// Typed from 005d3d50
/// Parses an integer (default -1); unless it is -1 sets or clears the form flag `0x100000` of
/// `thisObj` and calls its virtual slot `0x48` with 1. Always succeeds once the parameters parse.
pub fn fn_005d3d50(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = parse_params(e, a, [0xffff_ffff]) else {
        return false;
    };
    if value as i32 != -1 {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4990,
            crate::forms::tesform::set_flag_100000(
                e,
                crate::word_as(a.this_obj),
                crate::word_as((value != 0) as u32)
            )
        );
        e.vcall(a.this_obj.addr(), MARK_CHANGED_SLOT, &args![1u32]);
    }
    true
}

// Typed from 005d3dc0
/// `Script::GetIgnoreFriendlyHitsFunction` (Xbox PDB): the condition function `005a3760(thisObj,
/// 0, 0, result)`; with the TLS echo flag set the console says "Actor counts friendly hits" when
/// the result is 0.0 and "Actor ignores friendly hits" otherwise. Returns the condition's `AL`.
pub fn script_get_ignore_friendly_hits_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let verdict = call_condition(e, GET_IGNORE_FRIENDLY_HITS_CONDITION, a, 0);
    if echo_enabled(e) {
        let text = if e.mem.f64(a.result.addr()) == 0.0 {
            TEXT_COUNTS_FRIENDLY_HITS
        } else {
            TEXT_IGNORES_FRIENDLY_HITS
        };
        console_print(e, &args![FORMAT_STRING, text]);
    }
    verdict
}

// Typed from 005d3e30
/// `Script::SetItemValueFunction` (Xbox PDB): parses an integer; when `thisObj`'s base form casts
/// from `TESObject` to `TESValueForm`, sets its value, echoes "<name> has been set to a VALUE of
/// <value>" and calls `00730690(0)`. Always succeeds once the parameters parse.
pub fn script_set_item_value_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = parse_params(e, a, [0]) else {
        return false;
    };
    if !a.this_obj.is_null() {
        let base_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, a.this_obj));
        if base_form != 0 {
            let value_form = typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(base_form),
                    0u32,
                    crate::word_as(RTTI_TES_OBJECT),
                    crate::word_as(RTTI_TES_VALUE_FORM),
                    0u32
                )
            );
            if value_form != 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_e960,
                    crate::forms::methods::tesvalueform_update_rt_cast(
                        e,
                        crate::word_as(value_form),
                        crate::word_as(value)
                    )
                );
                if echo_enabled(e) {
                    let name = engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0055_d520,
                        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(a.this_obj))
                    );
                    console_print(e, &args![MSG_SET_ITEM_VALUE, name, value]);
                }
                typed_call!(
                    crate::interface::FAMILY,
                    0x0073_0690,
                    crate::interface::barter_menu::fn_00730690(e, 0u8)
                );
            }
        }
    }
    true
}

// Typed from 005d3f10
/// Sets the refraction of an actor: parses a `float`, takes `thisObj` (the player when none),
/// limits the value to `0..` the `float` at `01017b78` and, for an actor with a process, hands it
/// to slot `0x5b8` of the process. When `005b9b00` allows, the actor's refraction (slot `0x384`)
/// is set: a positive value as `(1, value)`, otherwise `(0, 0.0)` and `Actor::UpdateAlpha`. With
/// the TLS echo flag set the console says "<name> refraction has been set to <value>". Always
/// succeeds once the parameters parse.
#[allow(clippy::cast_possible_truncation)]
pub fn fn_005d3f10(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = parse_params(e, a, [0.0f32.to_bits()]) else {
        return false;
    };
    let mut this_obj = a.this_obj;
    if this_obj.is_null() {
        this_obj = player(e);
    }
    let limit = e.global::<f32>(REFRACTION_LIMIT);
    let smaller = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(
            e,
            crate::word_as(f32::from_bits(value)),
            crate::word_as(limit)
        )
    );
    let value = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, crate::word_as(smaller), 0.0f32)
    );
    let actor = actor_of(e, this_obj.addr());
    if actor == 0 || typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) == 0 {
        return true;
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.vcall(process, PROCESS_SET_REFRACTION_SLOT, &args![value]);
    if typed_call!(
        crate::scripts::FAMILY,
        0x005b_9b00,
        crate::scripts::methods::tesscriptfunctions_test_limit(e)
    ) {
        // The two locals of the code; neither is written again.
        let first_local = 0.0f32;
        let second_local = limit_to(e, 0.0, 1.0);
        let zero = e.global::<f64>(DOUBLE_ZERO);
        if f64::from(first_local) > zero && actor == player(e).addr() {
            e.vcall(actor, ACTOR_SLOT_41C, &args![1.0f32]);
            let power = e.global::<f32>(PLAYER_REFRACTION);
            e.vcall(actor, ACTOR_SET_REFRACTION_SLOT, &args![1u32, power]);
        } else if f64::from(second_local) > zero {
            e.vcall(actor, ACTOR_SLOT_41C, &args![1.0f32]);
            let hundred = e.global::<f64>(DOUBLE_HUNDRED);
            let blend = (x87_step(1.0) - x87_step(f64::from(second_local)) / hundred).single();
            let first = typed_call!(
                crate::magic::FAMILY,
                0x0040_df50,
                crate::magic::components::query_float_setting(e)
            );
            let second = typed_call!(
                crate::magic::FAMILY,
                0x0040_df70,
                crate::magic::components::query_float_setting_2(e)
            );
            let power = e
                .call(LERP, &args![second, first, 0.0f32, 1.0f32, blend])
                .f32();
            e.vcall(actor, ACTOR_SET_REFRACTION_SLOT, &args![1u32, power]);
        } else if f64::from(value) > zero {
            e.vcall(actor, ACTOR_SET_REFRACTION_SLOT, &args![1u32, value]);
        } else {
            e.vcall(actor, ACTOR_SET_REFRACTION_SLOT, &args![0u32, 0.0f32]);
            typed_call!(
                crate::ai::FAMILY,
                0x008c_4640,
                crate::ai::actor_magic::update_alpha(e, crate::word_as(actor))
            );
        }
    }
    if echo_enabled(e) {
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(this_obj))
        );
        console_print(e, &args![MSG_REFRACTION_SET, name, f64::from(value)]);
    }
    true
}

// Typed from 005d4190
pub fn script_run_cell_test(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = parse_params(e, a, [0]) else {
        return false;
    };
    let tes = e.global::<u32>(TES_SINGLETON);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_9ae0,
        crate::cell_refs::tes_p2::tes_run_cell_test(
            e,
            crate::word_as(tes),
            crate::word_as(argument)
        )
    );
    true
}

// Typed from 005d41f0
pub fn script_start_all_quests(e: &mut Engine, a: ScriptArgs) -> bool {
    let handler = e.global::<u32>(DATA_HANDLER);
    let mut node = typed_call!(
        crate::game_update::FAMILY,
        0x0045_5600,
        crate::game_update::scripts::quest_list(e, crate::word_as(handler))
    );
    while node != 0 {
        if list_is_empty(e, node) {
            break;
        }
        let quest = list_item(e, node);
        typed_call!(
            crate::scripts::FAMILY,
            0x0060_c9c0,
            crate::scripts::quest::fn_0060c9c0(e, crate::word_as(quest), 1u8)
        );
        node = list_next(e, node);
    }
    if echo_enabled(e) {
        let value = e.mem.f64(a.result.addr());
        console_print(e, &args![MSG_ALL_QUESTS_ENABLED, value]);
    }
    true
}

// Typed from 005d4280
/// `Script::CompleteAllQuestStages` (Xbox PDB): with script processing switched off for the
/// duration, walks the data handler's quest list; for every quest walks the list at `quest + 0x44`
/// calling `0060f4a0(stage, quest, 1)` and the list at `quest + 0x4c` calling `005ec5d0(target, 1)`
/// and `005ec5d0(target, 3)`. With the TLS echo flag set prints "All Quest Stages Completed." with
/// the result double. Always succeeds.
pub fn script_complete_all_quest_stages(e: &mut Engine, a: ScriptArgs) -> bool {
    let processing = typed_call!(
        crate::scripts::FAMILY,
        0x005a_c740,
        crate::scripts::tesscript::script_get_process_scripts(e)
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_c730,
        crate::scripts::tesscript::script_set_process_scripts(e, 0u8)
    );
    let handler = e.global::<u32>(DATA_HANDLER);
    let mut quest_node = typed_call!(
        crate::game_update::FAMILY,
        0x0045_5600,
        crate::game_update::scripts::quest_list(e, crate::word_as(handler))
    );
    while quest_node != 0 {
        if list_is_empty(e, quest_node) {
            break;
        }
        let quest = list_item(e, quest_node);
        let mut stage_node = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(quest)
            )
        );
        while stage_node != 0 {
            if list_is_empty(e, stage_node) {
                break;
            }
            let stage = list_item(e, stage_node);
            typed_call!(
                crate::scripts::FAMILY,
                0x0060_f4a0,
                crate::scripts::quest_state::quest_stage_mark_done(
                    e,
                    crate::word_as(stage),
                    crate::word_as(quest),
                    1u8
                )
            );
            stage_node = list_next(e, stage_node);
        }
        let mut target_node = typed_call!(FAMILY, 0x005d_43e0, fn_005d43e0(e, quest));
        while target_node != 0 {
            if list_is_empty(e, target_node) {
                break;
            }
            let target = list_item(e, target_node);
            typed_call!(
                crate::forms::FAMILY,
                0x005e_c5d0,
                crate::forms::operations::player_character_update_quest_test(
                    e,
                    crate::word_as(target),
                    1u32
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x005e_c5d0,
                crate::forms::operations::player_character_update_quest_test(
                    e,
                    crate::word_as(target),
                    3u32
                )
            );
            target_node = list_next(e, target_node);
        }
        quest_node = list_next(e, quest_node);
    }
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_c730,
        crate::scripts::tesscript::script_set_process_scripts(e, crate::word_as(processing as u32))
    );
    if echo_enabled(e) {
        let value = e.mem.f64(a.result.addr());
        console_print(e, &args![MSG_ALL_STAGES_COMPLETED, value]);
    }
    true
}

// Typed from 005d43e0
pub fn fn_005d43e0(_e: &mut Engine, this: u32) -> u32 {
    this.wrapping_add(0x4c)
}

// Typed from 005d4400
pub fn script_flush_persistant_actors(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        crate::ai::FAMILY,
        0x0097_6030,
        crate::ai::process_lists::processlists_flush_non_persistent_actors(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(argument)
        )
    );
    if echo_enabled(e) {
        console_print(e, &args![MSG_FLUSHED_ACTORS]);
    }
    true
}

// Typed from 005d4480
pub fn script_delete_reference(e: &mut Engine, a: ScriptArgs) -> bool {
    let reference = a.this_obj;
    if echo_enabled(e) {
        if reference.is_null() {
            console_print(e, &args![MSG_NO_REFERENCE_TO_FLUSH]);
        } else {
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(reference))
            );
            console_print(e, &args![MSG_DELETING_REFERENCE, name]);
        }
    }
    if reference.is_null() {
        return true;
    }
    e.vcall(reference.addr(), REFR_DELETE_SLOT, &args![1u32]);
    false
}

// Typed from 005d4510
/// `Script::ToggleFogOfWar` (Xbox PDB): reads whether the fog of war is on and sets the opposite;
/// with the TLS echo flag set prints "Fog of war - ENABLED." or "DISABLED." according to a second
/// read. Always succeeds.
pub fn script_toggle_fog_of_war(e: &mut Engine, _args: ScriptArgs) -> bool {
    let enabled = (typed_call!(
        crate::interface::FAMILY,
        0x0070_43d0,
        crate::interface::interface_ranges::fn_007043d0(e)
    ) != 0);
    typed_call!(
        crate::interface::FAMILY,
        0x0070_4420,
        crate::interface::interface_ranges::fn_00704420(e, crate::word_as(!enabled))
    );
    if echo_enabled(e) {
        let enabled = (typed_call!(
            crate::interface::FAMILY,
            0x0070_43d0,
            crate::interface::interface_ranges::fn_007043d0(e)
        ) != 0);
        let text = if enabled { TEXT_ENABLED } else { TEXT_DISABLED };
        console_print(e, &args![MSG_FOG_OF_WAR, text]);
    }
    true
}

// Typed from 005d4580
pub fn fn_005d4580(e: &mut Engine, _args: ScriptArgs) -> bool {
    e.mem.set_u8(MAP_MENU_BUSY_FLAG, 1);
    typed_call!(FAMILY, 0x005d_45c0, fn_005d45c0(e));
    for _ in 0..0x19 {
        typed_call!(FAMILY, 0x005d_45e0, fn_005d45e0(e));
    }
    e.mem.set_u8(MAP_MENU_BUSY_FLAG, 0);
    true
}

// Typed from 005d45c0
/// When the object at `011da368` exists, clears its word at `+0x128`.
pub fn fn_005d45c0(e: &mut Engine) {
    let object = e.global::<u32>(MAP_MENU);
    if object != 0 {
        e.mem.set_u32(object + 0x128, 0);
    }
}

// Typed from 005d45e0
/// When the object at `011da368` exists, calls `0079ffb0(1)`.
pub fn fn_005d45e0(e: &mut Engine) {
    if e.global::<u32>(MAP_MENU) != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x0079_ffb0,
            crate::interface::map_menu_p3::fn_0079ffb0(e, 1u8)
        );
    }
}

// Typed from 005d4600
pub fn fn_005d4600(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c2d0,
        crate::cell_refs::reference_updates::renderer_initialize_gamma(e, crate::word_as(value))
    );
    true
}

// Typed from 005d4660
/// The engine map names it `Script::SetDepthOfField`, but the body sets the maximum anisotropy:
/// parses a `float`, truncates it and maps it to a level (below 2: 1, below 4: 2, below 8: 4, below
/// 12: 8, below 16: 12, otherwise 16). With the TLS echo flag set prints "Maxaniso set to %d". The
/// level goes to the integer at `011a9608`.
pub fn fn_005d4660(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = parse_params(e, a, [0]) else {
        return false;
    };
    let requested = float_to_int(e, f32::from_bits(value));
    let level: u32 = if requested < 2 {
        1
    } else if requested < 4 {
        2
    } else if requested < 8 {
        4
    } else if requested < 12 {
        8
    } else if requested < 16 {
        12
    } else {
        16
    };
    if echo_enabled(e) {
        console_print(e, &args![MSG_MAX_ANISO, level]);
    }
    e.mem.set_u32(MAX_ANISOTROPY, level);
    true
}

// Typed from 005d4740
/// Parses a `float` (default 0.0) and does nothing with it: the code's conversion only reaches
/// locals that are never read. Fails when the parameters do not parse.
pub fn fn_005d4740(e: &mut Engine, a: ScriptArgs) -> bool {
    parse_params(e, a, [0]).is_some()
}

// Typed from 005d47c0
pub fn fn_005d47c0(e: &mut Engine, _args: ScriptArgs) -> bool {
    if e.mem.u8(HDR_ACTIVE_FLAG) != 0 {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00ba_d4a0,
            crate::shader::hdr::clear_adapted_light(e)
        );
    }
    true
}

// Typed from 005d47e0
pub fn fn_005d47e0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([target]) = parse_params(e, a, [0]) else {
        return false;
    };
    let actor = actor_of(e, a.this_obj.addr());
    if target != 0 && actor != 0 {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
        typed_call!(
            crate::ai::FAMILY,
            0x008c_0ec0,
            crate::ai::actor_p7::faction_attacks_player(
                e,
                crate::word_as(target),
                crate::word_as(actor),
                crate::word_as(form),
                0xffff_ffffu32
            )
        );
    }
    true
}

// Typed from 005d4870
pub fn script_toggle_cast_shadows(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([category]) = parse_params(e, a, [0]) else {
        return false;
    };
    let category = category as i32;
    if !(0..=6).contains(&category) {
        if echo_enabled(e) {
            console_print(e, &args![MSG_SHADOW_TYPE_RANGE]);
        }
        return true;
    }
    let bit = 1u32 << category;
    let mask = e.mem.u32(SHADOW_CATEGORY_MASK);
    let toggled = if mask & bit != 0 {
        mask & !bit
    } else {
        mask | bit
    };
    e.mem.set_u32(SHADOW_CATEGORY_MASK, toggled);
    if echo_enabled(e) {
        let name = SHADOW_CATEGORY_NAMES[category as usize];
        let state = on_off(e.mem.u32(SHADOW_CATEGORY_MASK) & bit != 0);
        console_print(e, &args![MSG_SHADOWS, name, state]);
    }
    true
}

// Typed from 005d49c0
pub fn fn_005d49c0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = parse_params(e, a, [0]) else {
        return false;
    };
    let flag = (value != 0) as u8;
    typed_call!(FAMILY, 0x005d_4a30, fn_005d4a30(e, flag));
    e.mem.set_u8(SWITCH_FLAG, flag);
    true
}

// Typed from 005d4a30
/// `cdecl` (`byte`): stores the byte at `011dea2a`.
pub fn fn_005d4a30(e: &mut Engine, value: u8) {
    e.mem.set_u8(SWITCH_FLAG_SAVED, value);
}

// Typed from 005d4a40
/// Returns 1 in `AL`.
pub fn fn_005d4a40(_e: &mut Engine) -> u8 {
    1
}

// Typed from 005d4a50
pub fn script_is_essential_function(e: &mut Engine, a: ScriptArgs) -> bool {
    condition_echo_then_true(e, a, IS_ESSENTIAL_CONDITION, MSG_IS_ESSENTIAL)
}

// Typed from 005d4aa0
pub fn script_is_actor_function(e: &mut Engine, a: ScriptArgs) -> bool {
    condition_echo_then_true(e, a, IS_ACTOR_CONDITION, MSG_IS_ACTOR)
}

// Typed from 005d4af0
pub fn script_is_player_moving_into_new_space_function(e: &mut Engine, a: ScriptArgs) -> bool {
    condition_echo_then_true(
        e,
        a,
        IS_PLAYER_MOVING_INTO_NEW_SPACE_CONDITION,
        MSG_PLAYER_MOVING_TO_NEW_AREA,
    )
}

/// A small count (a loop step, a parameter number) as the word the exe's index arithmetic uses.
#[allow(clippy::cast_possible_truncation)] // Counts far below 2^32.
#[inline]
pub(crate) fn word_index(i: usize) -> u32 {
    i as u32
}

/// The low byte of a word, as the exe's byte store keeps it.
#[allow(clippy::cast_possible_truncation)] // A byte store keeps the low byte.
#[inline]
pub(crate) fn low_byte(word: u32) -> u8 {
    word as u8
}

/// `Script::ParseParameters` with `N` word-sized locals (the stack slots the game passes by
/// address) initialised to `init`: `None` when the parameters do not parse, otherwise the values
/// left in the locals.
pub(crate) fn parse_into<const N: usize>(
    e: &mut Engine,
    a: ScriptArgs,
    init: [u32; N],
) -> Option<[u32; N]> {
    let (ok, values) = parse_into_unchecked(e, a, init);
    ok.then_some(values)
}

/// [`parse_into`] for the commands that ignore the parser's answer: whether it parsed, and the
/// values left in the locals either way.
pub(crate) fn parse_into_unchecked<const N: usize>(
    e: &mut Engine,
    a: ScriptArgs,
    init: [u32; N],
) -> (bool, [u32; N]) {
    // The locals are on the stack, as the game's are.
    e.with_stack(4 * word_index(N), |e, block| {
        let block = block.addr();
        let mut outs = [0u32; N];
        for (i, value) in init.iter().enumerate() {
            outs[i] = block + 4 * word_index(i);
            e.mem.set_u32(outs[i], *value);
        }
        let mut words = args![
            a.param_info,
            a.script_data,
            a.opcode_offset,
            a.this_obj,
            a.containing_obj,
            a.script_obj,
            a.event_list
        ];
        words.extend_from_slice(&outs);
        let ok = e.call(PARSE_PARAMETERS, &words).bool();
        let mut values = init;
        for (i, value) in values.iter_mut().enumerate() {
            *value = e.mem.u32(outs[i]);
        }
        (ok, values)
    })
}

/// `__RTDynamicCast(object, TESObjectREFR -> Actor)`: the actor, or 0.
pub(crate) fn cast_to_actor(e: &mut Engine, object: Ptr) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            0u32,
            crate::word_as(RTTI_TES_OBJECT_REFR),
            crate::word_as(RTTI_ACTOR),
            0u32
        )
    )
}

/// The actor's process (`MiddleHighProcess::GetSavedAcquireObject`).
pub(crate) fn saved_acquire_object(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

/// The twin of a condition function without arguments: calls
/// `callee(thisObj, 0, 0, result)` and returns its `AL`.
pub(crate) fn plain_condition(e: &mut Engine, a: ScriptArgs, callee: u32) -> bool {
    e.call(callee, &args![a.this_obj, 0u32, 0u32, a.result])
        .bool()
}

/// Parses one argument and returns `callee(thisObj, argument, 0, result)`.
pub(crate) fn one_argument_condition(e: &mut Engine, a: ScriptArgs, callee: u32) -> bool {
    let Some([argument]) = parse_into(e, a, [0]) else {
        return false;
    };
    e.call(callee, &args![a.this_obj, argument, 0u32, a.result])
        .bool()
}

/// The command is the null check of `thisObj` followed by
/// `callee(thisObj, 0, 0, result)`: true without a call when there is no
/// `thisObj`.
pub(crate) fn this_condition(e: &mut Engine, a: ScriptArgs, callee: u32) -> bool {
    if a.this_obj.is_null() {
        return true;
    }
    plain_condition(e, a, callee)
}

/// Like [`this_condition`], but false (instead of true) when there is no
/// `thisObj`.
pub(crate) fn this_condition_or_false(e: &mut Engine, a: ScriptArgs, callee: u32) -> bool {
    if a.this_obj.is_null() {
        return false;
    }
    plain_condition(e, a, callee)
}

/// `__RTDynamicCast(object, 0, source, target, 0)`: the cast object, or 0.
pub(crate) fn cast_form(e: &mut Engine, object: u32, source: u32, target: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            0u32,
            crate::word_as(source),
            crate::word_as(target),
            0u32
        )
    )
}

/// `Script::ParseParameters` with one text parameter written into `buffer`
/// (the game's stack buffer): whether it parsed.
pub(crate) fn parse_text(e: &mut Engine, a: ScriptArgs, buffer: Ptr) -> bool {
    e.call(
        PARSE_PARAMETERS,
        &args![
            a.param_info,
            a.script_data,
            a.opcode_offset,
            a.this_obj,
            a.containing_obj,
            a.script_obj,
            a.event_list,
            buffer
        ],
    )
    .bool()
}
