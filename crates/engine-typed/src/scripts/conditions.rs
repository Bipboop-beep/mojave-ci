//! The condition functions of `engine-fallout-script`'s `tesconditionfunctions.rs`, `0059bfa0`
//! to `005a29d0`: one small function per condition command (distance, position, actor values,
//! locks, quests, weather, factions, cells, classes and races), the shared helpers they read
//! (the result store, the debug lines, the actor and form tests), the line-of-sight test with its
//! ray-hit collector, and the quest, weather and cache accessors between them. Typed as members
//! of the scripts family.
//!
//! A body is `cdecl` with the exe's four stack words: the reference, a second parameter (or a
//! second reference), a number and the result `double*`. Every callee stays by address except
//! the family's own typed ones.
//!
//! **Threads and floats.** Conditions run where the script runs, on the main thread or an AI
//! thread (the family says `Threads::Both`): the doubles are computed as the translation does
//! and rounded where it stores a float. The line-of-sight test's height fractions are x87
//! steps in the translation; they are f64 here, rounded to a float at the store.

use crate::{dispatch, game_update};
use engine_core::abi::RetVal;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_step;
use engine_core::{args, typed_call, Engine};

// ---- Exe data, globals and virtual slots ------------------------------------------------

/// Offset in the TLS block of the byte that turns on the condition functions' debug lines.
const TLS_TRACE_FLAG: u32 = 0x268;
/// The debug print (varargs).
const DEBUG_PRINT: u32 = 0x0070_3c00;
/// `PlayerCharacter*` global.
const PLAYER: u32 = 0x011d_ea3c;
/// `TES*` global.
const TES: u32 = 0x011d_ea10;
/// The `Calendar` singleton.
const CALENDAR: u32 = 0x011d_e7b8;
/// The save/load global data object `GetSecondsPassed` falls back on.
const SECONDS_PASSED_SOURCE: u32 = 0x011f_6394;

/// Value of virtual `IsActor` (vtable `+0x100`).
const VSLOT_IS_ACTOR: u32 = 0x100;
/// Virtual `IsBoundObject` (vtable `+0xe4`).
const VSLOT_IS_BOUND_OBJECT: u32 = 0xe4;
/// Virtual `IsMobileObject` (vtable `+0xfc`).
const VSLOT_IS_MOBILE_OBJECT: u32 = 0xfc;
/// Virtual on `TESObjectREFR` returning a pointer to its position (3 floats).
const VSLOT_GET_POSITION: u32 = 0x1f4;

/// `57.295776` (`double`): degrees per radian.
const DEGREES_PER_RADIAN: u32 = 0x0102_f248;
/// `1.0` (`double`), the constant `GetSleeping` and `GetSitting` add.
const DOUBLE_ONE: u32 = 0x0101_2070;
/// The `float` constants of the rain / snow tests.
const WEATHER_RAIN_FROM: u32 = 0x0102_31e0;
const WEATHER_RAIN_TO: u32 = 0x0101_7d00;

/// `TESObjectREFR::GetDistanceFromReference`: `this` and (other, flag, flag).
const REF_GET_DISTANCE_FROM_REFERENCE: u32 = 0x0057_23b0;
/// `InventoryChanges::GetObjectCount`, `this` the inventory changes, one item form argument.
const INVENTORY_GET_OBJECT_COUNT: u32 = 0x004c_8f30;

/// Form types the functions test.
const FORM_TYPE_CLASS: u32 = 7;
const FORM_TYPE_FACTION: u32 = 8;
const FORM_TYPE_RACE: u32 = 0xc;
const FORM_TYPE_VOICE_SOURCE: u32 = 0x16;
const FORM_TYPE_FURNITURE: u32 = 0x27;
const FORM_TYPE_NPC: u32 = 0x2a;
const FORM_TYPE_CREATURE: u32 = 0x2b;
const FORM_TYPE_WEATHER: u32 = 0x35;
const FORM_TYPE_CELL: u32 = 0x39;
const FORM_TYPE_WORLDSPACE: u32 = 0x41;
const FORM_TYPE_QUEST: u32 = 0x47;
const FORM_TYPE_FORM_LIST: u32 = 0x55;
const FORM_TYPE_TERMINAL: u32 = 0x17;
/// The range of placed reference types, and the one more type the reference tests accept.
const FORM_TYPE_REFERENCE_FIRST: u32 = 0x3a;
const FORM_TYPE_REFERENCE_LAST: u32 = 0x40;
const FORM_TYPE_REFERENCE_EXTRA: u32 = 0x69;
/// The two types `GetShouldAttack` accepts for its target.
const FORM_TYPE_ACTOR_FIRST: u32 = 0x3b;
const FORM_TYPE_ACTOR_LAST: u32 = 0x3c;

/// `ExtraDataList::GetReferencePointer`.
const EXTRA_DATA_LIST_GET_REFERENCE_POINTER: u32 = 0x0041_c8d0;
/// `TESObjectREFR::GetInventoryItem`: `this` and (base form, item id).
const REF_GET_INVENTORY_ITEM: u32 = 0x0057_6260;
/// Destructor with a delete flag: `this` the `ItemChange`, flag 1.
/// `ScriptLocals::GetVariable`: `this` and (variable, 0), the value in ST0.
const SCRIPT_LOCALS_GET_VARIABLE: u32 = 0x005a_9140;

/// `TESWeather`: interpolates a per-weather byte and returns the `float` in ST0.
const WEATHER_INTERPOLATE: u32 = 0x004e_d230;

/// `Actor::LineOfSight`: `this` and (0, target, 1, 0, 0), byte result.
const ACTOR_LINE_OF_SIGHT: u32 = 0x0088_b880;

/// Virtual on `Actor` (vtable `+0x214`): the sit / sleep state, 0 for none.
const VSLOT_SIT_SLEEP_STATE: u32 = 0x214;
/// Virtuals of the actor's middle-high process: the furniture marker id and the furniture
/// reference the actor uses.
const VSLOT_PROCESS_FURNITURE_MARKER_ID: u32 = 0x4c4;
const VSLOT_PROCESS_FURNITURE_REFERENCE: u32 = 0x4c8;
/// Virtual on `TESObjectREFR` behind `GetTalkedToPC` (bool).
const VSLOT_TALKED_TO_PC: u32 = 0x98;
/// Virtual on `Actor` behind `GetAttacked` (bool).
const VSLOT_ATTACKED: u32 = 0x470;
/// Virtual on `Actor` that `GetShouldAttack` calls with (target, 0) before its checks.
const VSLOT_ACTOR_PREPARE_ATTACK_CHECK: u32 = 0x344;
/// Virtual on the target of `GetShouldAttack`; non-zero lets the combat manager answer first.
const VSLOT_TARGET_COMBAT_CHECK: u32 = 0x428;
/// Virtual on `TESForm` returning a name string (`GetInCell` compares them).
const VSLOT_FORM_GET_NAME: u32 = 0x130;
/// Virtual `+0x68` of the component at `+0x30` of an `NPC_` / `CREA` base form: its voice type.
const VSLOT_BASE_COMPONENT_VOICE_TYPE: u32 = 0x68;

const COMBAT_MANAGER: u32 = 0x011f_1958;
/// `TESActorBaseData::GetFactionRank` on `base + 0x30`: (faction, is the player), -1 when not a
/// member.
const ACTOR_BASE_DATA_GET_FACTION_RANK: u32 = 0x0047_d680;
/// `_stricmp` and `_strnicmp`.
const STRING_COMPARE_NO_CASE: u32 = 0x0040_4dc0;
const STRING_COMPARE_N_NO_CASE: u32 = 0x00ec_7ec0;
/// Number of characters of a cell's name to compare.
const CELL_GET_NAME_LENGTH: u32 = 0x0047_4cb0;

/// `GetInCell`'s cache: the last reference, cell and result (`float`).
const IN_CELL_CACHE_REFERENCE: u32 = 0x011c_aaf4;
const IN_CELL_CACHE_CELL: u32 = 0x011c_aaf8;
const IN_CELL_CACHE_RESULT: u32 = 0x011c_aafc;
/// `GetIsVoiceType`'s cache: the last reference and its voice type.
const VOICE_TYPE_CACHE_VOICE: u32 = 0x011c_ab14;
const VOICE_TYPE_CACHE_REFERENCE: u32 = 0x011c_ab18;

// ---- Shared helpers --------------------------------------------------------------------

/// The byte at `TLS + 0x268`: whether the debug lines print.
pub(super) fn trace_enabled(e: &mut Engine) -> bool {
    let tls = e.tls();
    e.mem.u8(tls + TLS_TRACE_FLAG) != 0
}

/// The debug line `format(*result)`.
pub(super) fn trace_result(e: &mut Engine, format: u32, result: Ptr) {
    let value = e.mem.f64(result.addr());
    e.call(DEBUG_PRINT, &args![format, value]);
}

/// The debug line `format(label, *result)`.
fn trace_labeled_result(e: &mut Engine, format: u32, label: u32, result: Ptr) {
    let value = e.mem.f64(result.addr());
    e.call(DEBUG_PRINT, &args![format, label, value]);
}

pub(super) fn set_result(e: &mut Engine, result: Ptr, value: f64) {
    e.mem.set_f64(result.addr(), value);
}

/// `ref` when it is non-null and virtual `IsActor` says so, else null.
pub(super) fn actor_of(e: &mut Engine, reference: Ptr) -> Ptr {
    if !reference.is_null() && e.vcall(reference.addr(), VSLOT_IS_ACTOR, &args![]).bool() {
        reference
    } else {
        Ptr::NULL
    }
}

/// The reference's base form when its type is `NPC_`, else null.
fn npc_base_form_of(e: &mut Engine, reference: Ptr) -> Ptr {
    if reference.is_null() {
        return Ptr::NULL;
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
        .into_ret()
        .ptr::<()>();
    if u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
    )) == FORM_TYPE_NPC
    {
        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
            .into_ret()
            .ptr()
    } else {
        Ptr::NULL
    }
}

/// `form` when it is non-null and has the given `TESForm::cFormType`, else null.
fn form_of_type(e: &mut Engine, form: Ptr, form_type: u32) -> Ptr {
    if !form.is_null()
        && u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
        )) == form_type
    {
        form
    } else {
        Ptr::NULL
    }
}

/// `form` when it is non-null and one of the placed reference types, else null.
fn placed_reference_of(e: &mut Engine, form: Ptr) -> Ptr {
    if form.is_null() {
        return Ptr::NULL;
    }
    let form_type = u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    ));
    if (FORM_TYPE_REFERENCE_FIRST..=FORM_TYPE_REFERENCE_LAST).contains(&form_type)
        || form_type == FORM_TYPE_REFERENCE_EXTRA
    {
        form
    } else {
        Ptr::NULL
    }
}

/// The reference's base form when its type is `form_type`, else null.
fn base_form_of_type(e: &mut Engine, reference: Ptr, form_type: u32) -> Ptr {
    if reference.is_null() {
        return Ptr::NULL;
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
        .into_ret()
        .ptr::<()>();
    if u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
    )) == form_type
    {
        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
            .into_ret()
            .ptr()
    } else {
        Ptr::NULL
    }
}

/// Adds `1.0` (the `double` at [`DOUBLE_ONE`]) to `*result` `times` times, one x87 add and store
/// each, as the fall-through `switch` of `GetSleeping` and `GetSitting` does.
fn add_ones_to_result(e: &mut Engine, result: Ptr, times: u32) {
    for _ in 0..times {
        let one = e.global::<f64>(DOUBLE_ONE);
        let sum = (x87_step(e.mem.f64(result.addr())) + one).value();
        set_result(e, result, sum);
    }
}

/// JIP LN NVSE's G70: JIP's answer for `BGSTerminal::IsUnlocked(terminal, reference)`. The
/// fixes' bit is tested first; then JIP's handler at `0x59D0B3` gets the terminal and the
/// reference (`None`: the exe's call).
fn jip_terminal_unlocked(e: &mut Engine, terminal: u32, reference: u32) -> Option<u32> {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES == 0 {
        return None;
    }
    e.site(0x0059_d0b3, &[terminal, reference])
}

/// JIP LN NVSE's G71: the actor's process tested for null before its furniture slot is called.
/// The fixes' bit is tested first; then JIP's handler at `0x59E034` gets the process and answers
/// the furniture (0) for a null one (`None`: the exe's call).
fn jip_furniture_process(e: &mut Engine, process: u32) -> Option<u32> {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES == 0 {
        return None;
    }
    e.site(0x0059_e034, &[process])
}

// ---- The condition functions -----------------------------------------------------------

// Typed from 0059bfa0
/// `Script::GetDistanceConditionFunction`: the distance between the two references. Writes
/// nothing when either is null.
pub fn script_get_distance_condition_function(
    e: &mut Engine,
    reference: Ptr,
    other: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    if !reference.is_null() && !other.is_null() {
        let distance = e
            .call(
                REF_GET_DISTANCE_FROM_REFERENCE,
                &args![reference, other, 1u32, 0u32],
            )
            .f64();
        set_result(e, result, distance);
    }
    if trace_enabled(e) {
        // "GetDistance >> %0.2f"
        trace_result(e, 0x0103_4d0c, result);
    }
    true
}

// Typed from 0059c010
/// `Script::GetInZoneConditionFunction`: 1.0 when the reference's cell (or, failing that, its
/// worldspace's cell) is the given one.
pub fn script_get_in_zone_condition_function(
    e: &mut Engine,
    reference: Ptr,
    zone: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !reference.is_null() && !zone.is_null() {
        let mut found = Ptr::NULL;
        let parent_cell = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        ))
        .ptr::<()>();
        if !parent_cell.is_null() {
            found = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6c20,
                crate::cell_refs::components::tesobjectcell_query_cell_extra_data_list(
                    e,
                    crate::word_as(parent_cell)
                )
            ))
            .ptr();
        }
        if found.is_null() {
            // TESObjectREFR::GetWorldSpace
            let worldspace = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(e, crate::word_as(reference)); registers reference).ptr::<()>();
            if !worldspace.is_null() {
                found = engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_8400,
                    crate::cell_refs::tes_p2::fn_00458400(e, crate::word_as(worldspace))
                ))
                .ptr();
            }
        }
        if found == zone {
            set_result(e, result, 1.0);
        }
    }
    if trace_enabled(e) {
        // "GetInZone >> %0.2f"
        trace_result(e, 0x0103_4d24, result);
    }
    true
}

// Typed from 0059c0c0
/// `Script::GetPosConditionFunction`: one coordinate of the reference's position, selected by
/// the axis letter `'X'` (0x58), `'Y'` or `'Z'`. Any other letter leaves `*result` as it was.
pub fn script_get_pos_condition_function(
    e: &mut Engine,
    reference: Ptr,
    axis: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    if !reference.is_null() {
        let position = e
            .vcall(reference.addr(), VSLOT_GET_POSITION, &args![])
            .u32();
        let coordinates = [
            e.mem.f32(position),
            e.mem.f32(position + 4),
            e.mem.f32(position + 8),
        ];
        match axis {
            0x58 => set_result(e, result, coordinates[0] as f64),
            0x59 => set_result(e, result, coordinates[1] as f64),
            0x5a => set_result(e, result, coordinates[2] as f64),
            _ => {}
        }
        if trace_enabled(e) {
            // "GetPos: %c >> %0.2f"
            trace_labeled_result(e, 0x0103_4d38, axis, result);
        }
    }
    true
}

// Typed from 0059c170
/// `Script::GetAngleConditionFunction`: one component of the reference's rotation
/// (`00430830` returns the three radians), in degrees.
pub fn script_get_angle_condition_function(
    e: &mut Engine,
    reference: Ptr,
    axis: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    if !reference.is_null() {
        let rotation = typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, crate::word_as(reference))
        );
        let angles = [
            e.mem.f32(rotation),
            e.mem.f32(rotation + 4),
            e.mem.f32(rotation + 8),
        ];
        let degrees_per_radian: f64 = e.global(DEGREES_PER_RADIAN);
        match axis {
            0x58 => set_result(
                e,
                result,
                (x87_step(angles[0] as f64) * degrees_per_radian).value(),
            ),
            0x59 => set_result(
                e,
                result,
                (x87_step(angles[1] as f64) * degrees_per_radian).value(),
            ),
            0x5a => set_result(
                e,
                result,
                (x87_step(angles[2] as f64) * degrees_per_radian).value(),
            ),
            _ => {}
        }
        if trace_enabled(e) {
            // "GetAngle: %c >> %0.2f"
            trace_labeled_result(e, 0x0103_4d4c, axis, result);
        }
    }
    true
}

// Typed from 0059c230
/// `Script::GetStartingPosConditionFunction`: one coordinate of the position the reference was
/// placed at (virtual `+0x170` fills a 3-float out buffer).
pub fn script_get_starting_pos_condition_function(
    e: &mut Engine,
    reference: Ptr,
    axis: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    if !reference.is_null() {
        let coordinates = e.with_stack(12, |e, buffer| {
            e.vcall(reference.addr(), 0x170, &args![buffer]);
            [
                e.mem.f32(buffer.addr()),
                e.mem.f32(buffer.addr() + 4),
                e.mem.f32(buffer.addr() + 8),
            ]
        });
        match axis {
            0x58 => set_result(e, result, coordinates[0] as f64),
            0x59 => set_result(e, result, coordinates[1] as f64),
            0x5a => set_result(e, result, coordinates[2] as f64),
            _ => {}
        }
        if trace_enabled(e) {
            // "GetStartingPos: %c >> %0.2f"
            trace_labeled_result(e, 0x0103_4d64, axis, result);
        }
    }
    true
}

// Typed from 0059c2d0
/// `Script::GetStartingAngleConditionFunction`: one component of the rotation the reference was
/// placed with (virtual `+0x16c` fills a 3-float out buffer), in degrees.
pub fn script_get_starting_angle_condition_function(
    e: &mut Engine,
    reference: Ptr,
    axis: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    if !reference.is_null() {
        let angles = e.with_stack(12, |e, buffer| {
            e.vcall(reference.addr(), 0x16c, &args![buffer]);
            [
                e.mem.f32(buffer.addr()),
                e.mem.f32(buffer.addr() + 4),
                e.mem.f32(buffer.addr() + 8),
            ]
        });
        let degrees_per_radian: f64 = e.global(DEGREES_PER_RADIAN);
        match axis {
            0x58 => set_result(
                e,
                result,
                (x87_step(angles[0] as f64) * degrees_per_radian).value(),
            ),
            0x59 => set_result(
                e,
                result,
                (x87_step(angles[1] as f64) * degrees_per_radian).value(),
            ),
            0x5a => set_result(
                e,
                result,
                (x87_step(angles[2] as f64) * degrees_per_radian).value(),
            ),
            _ => {}
        }
        if trace_enabled(e) {
            // "GetStartingAngle: %c >> %0.2f"
            trace_labeled_result(e, 0x0103_4d80, axis, result);
        }
    }
    true
}

// Typed from 0059c430
/// `Script::GetSecondsPassedConditionFunction`: when the second argument (`source`) is set, the
/// byte at `+0x28` of it (`00500940` returns `source + 0x18`, the byte is at `+0x10` of that) is
/// non-zero and the float `00598040` reads from it (`[source + 0x3c]`) is positive, that float;
/// otherwise the value `0084d030` returns for the global data object `011f6394`. The first
/// argument is unused.
pub fn script_get_seconds_passed_condition_function(
    e: &mut Engine,
    _reference: Ptr,
    source: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    let mut from_source = false;
    if !source.is_null() {
        let record = typed_call!(
            crate::scripts::FAMILY,
            0x0050_0940,
            crate::scripts::run::plus_18(e, crate::word_as(source))
        );
        // Byte at +0x10 of the object 00500940 returns (source + 0x18).
        if e.mem.u8(record + 0x10) != 0 {
            let value = f64::from(typed_call!(
                crate::forms::FAMILY,
                0x0059_8040,
                crate::forms::media::level_float(e, crate::word_as(source))
            ));
            let zero: f64 = e.global(0x0101_2060);
            if value > zero {
                let value = f64::from(typed_call!(
                    crate::forms::FAMILY,
                    0x0059_8040,
                    crate::forms::media::level_float(e, crate::word_as(source))
                ));
                set_result(e, result, value);
                from_source = true;
            }
        }
    }
    if !from_source {
        let value = typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(SECONDS_PASSED_SOURCE))
        );
        set_result(e, result, value);
    }
    if trace_enabled(e) {
        // "GetSecondsPassed >> %0.2f"
        trace_result(e, 0x0103_4db8, result);
    }
    true
}

// Typed from 0059c4c0
pub fn fn_0059c4c0(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !reference.is_null() && e.vcall(reference.addr(), 0x1d0, &args![]).u32() != 0 {
        set_result(e, result, 1.0);
    }
    true
}

// Typed from 0059c4f0
pub fn fn_0059c4f0(
    e: &mut Engine,
    reference: Ptr,
    actor_value: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let value = if !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor)) {
            // ActorValueOwner at Actor+0xa4
            e.vcall(actor.addr() + 0xa4, 0xc, &args![actor_value]).f64()
        } else {
            let base = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(actor))
            );
            // ActorValueOwner at TESActorBase+0x100
            e.vcall(base + 0x100, 0xc, &args![actor_value]).f64()
        };
        set_result(e, result, value);
        if trace_enabled(e) {
            let name = typed_call!(
                crate::forms::FAMILY,
                0x0066_eac0,
                crate::forms::actorvalue::actor_value_get_actor_value_script_name(
                    e,
                    crate::word_as(actor_value)
                )
            );
            // "GetActorValue: %s >> %0.2f"
            trace_labeled_result(e, 0x0103_4dd4, name, result);
        }
    }
    true
}

// Typed from 0059c5d0
/// `Script::GetBaseActorValueConditionFunction`: the actor's base value of an actor value (the
/// integer returned by the `ActorValueOwner` at `+0xa4`, virtual `+0x0`). Writes nothing for a
/// non-actor.
pub fn script_get_base_actor_value_condition_function(
    e: &mut Engine,
    reference: Ptr,
    actor_value: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let value = e.vcall(actor.addr() + 0xa4, 0, &args![actor_value]).i32();
        set_result(e, result, value as f64);
        if trace_enabled(e) {
            let name = typed_call!(
                crate::forms::FAMILY,
                0x0066_eac0,
                crate::forms::actorvalue::actor_value_get_actor_value_script_name(
                    e,
                    crate::word_as(actor_value)
                )
            );
            // "GetBaseActorValue: %s >> %0.2f"
            trace_labeled_result(e, 0x0103_4df0, name, result);
        }
    }
    true
}

// Typed from 0059c680
pub fn fn_0059c680(
    e: &mut Engine,
    reference: Ptr,
    actor_value: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let value = if !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor)) {
            e.vcall(actor.addr() + 0xa4, 0x20, &args![actor_value])
                .f64()
        } else {
            let base = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(actor))
            );
            e.vcall(base + 0x100, 0x20, &args![actor_value]).f64()
        };
        set_result(e, result, value);
        if trace_enabled(e) {
            let name = typed_call!(
                crate::forms::FAMILY,
                0x0066_eac0,
                crate::forms::actorvalue::actor_value_get_actor_value_script_name(
                    e,
                    crate::word_as(actor_value)
                )
            );
            // "GetActorValue: %s >> %0.2f"
            trace_labeled_result(e, 0x0103_4dd4, name, result);
        }
    }
    true
}

// Typed from 0059c760
/// `Script::GetFatiguePercentageConditionFunction`: the actor's fatigue percentage
/// (`Actor::GetFatiguePercentage`). Writes nothing for a non-actor.
pub fn script_get_fatigue_percentage_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let value = f64::from(typed_call!(
            crate::ai::FAMILY,
            0x0089_3530,
            crate::ai::actor_p3::actor_get_fatigue_percentage(e, crate::word_as(actor))
        ));
        set_result(e, result, value);
        if trace_enabled(e) {
            // "GetFatiguePercentage >> %0.2f"
            trace_result(e, 0x0103_4e10, result);
        }
    }
    true
}

// Typed from 0059c7e0
/// `Script::GetHealthPercentageConditionFunction`: the actor's health percentage
/// (`Actor::GetHealthPercentage`). Writes nothing for a non-actor.
pub fn script_get_health_percentage_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let value = f64::from(typed_call!(
            crate::ai::FAMILY,
            0x0089_3590,
            crate::ai::actor_p3::actor_get_health_percentage(e, crate::word_as(actor))
        ));
        set_result(e, result, value);
        if trace_enabled(e) {
            // "GetHealthPercentage >> %0.2f"
            trace_result(e, 0x0103_4e30, result);
        }
    }
    true
}

// Typed from 0059c860
/// `Script::GetWalkSpeedConditionFunction`: the actor's walk speed (`Actor::GetWalkSpeed`).
/// Writes nothing for a non-actor.
pub fn script_get_walk_speed_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let value = typed_call!(
            crate::ai::FAMILY,
            0x0088_4dc0,
            crate::ai::actor_p2_speed::walk_speed(e, crate::word_as(actor))
        );
        set_result(e, result, value);
        if trace_enabled(e) {
            // "GetWalkSpeed >> %0.2f"
            trace_result(e, 0x0103_4e50, result);
        }
    }
    true
}

// Typed from 0059c8e0
/// `Script::GetCurrentTimeConditionFunction`: the game hour (`Calendar::GetHour` on the
/// calendar singleton). Uses no parameter.
pub fn script_get_current_time_condition_function(
    e: &mut Engine,
    _reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let hour = f64::from(typed_call!(
        crate::save::FAMILY,
        0x0086_7da0,
        crate::save::calendar::calendar_get_hour(e, crate::word_as(CALENDAR))
    ));
    set_result(e, result, hour);
    if trace_enabled(e) {
        // "GetCurrentTime >> %0.2f"
        trace_result(e, 0x0103_4e68, result);
    }
    true
}

// Typed from 0059c930
/// `Script::GetScaleConditionFunction`: the reference's own scale (`[ref + 0x3c]`); the debug
/// line also prints `TESObjectREFR::GetScale`.
pub fn script_get_scale_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    if !reference.is_null() {
        let scale = f64::from(typed_call!(
            crate::forms::FAMILY,
            0x0059_8040,
            crate::forms::media::level_float(e, crate::word_as(reference))
        ));
        set_result(e, result, scale);
        if trace_enabled(e) {
            let with_base = f64::from(typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_7400,
                crate::cell_refs::refr_ownership::scale(e, crate::word_as(reference))
            ));
            let shown = e.mem.f64(result.addr());
            // "GetScale >> %0.2f (with base %0.2f)"
            e.call(DEBUG_PRINT, &args![0x0103_4e80u32, shown, with_base]);
        }
    }
    true
}

/// The player case of `GetLOS` (the body of `if (actor == PlayerCharacter)` in `0059c990`): the
/// player sees `target` when the target is in the player's view (an animation-data test on the
/// target's bound, or on a bound built from its position), and then a ray from the player's eye
/// is not blocked at one of three heights, or `Actor::LineOfSight` holds.
///
/// `frame` is the game's stack frame: the original keeps these locals at fixed `ebp` offsets,
/// and this keeps them there so that the blocks are as far apart as the game lays them out.
fn get_los_player_case(e: &mut Engine, player: Ptr, target: Ptr, result: Ptr) {
    let mut visible = false;
    let tes_singleton = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    let tes_cell = typed_call!(
        crate::game_update::FAMILY,
        0x0055_8310,
        crate::game_update::readers::first_child(e, crate::word_as(tes_singleton))
    );
    let tes_singleton = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    // BSFaceGenNiNode::GetAnimationData on that object.
    let animation_data = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(tes_singleton))
    );

    let bound_owner = if e.vcall(target.addr(), 0x1d0, &args![]).u32() != 0 {
        let owner = e.vcall(target.addr(), 0x1d0, &args![]).u32();
        e.vcall(owner, 0xc, &args![]).u32()
    } else {
        0
    };
    if bound_owner != 0
        && typed_call!(
            crate::dispatch::FAMILY,
            0x004b_5fc0,
            crate::dispatch::scene::bound_in_frustum(
                e,
                crate::word_as(bound_owner),
                crate::word_as(animation_data)
            )
        )
    {
        visible = true;
    } else if (typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_4ed0,
        crate::cell_refs::methods::modelloader_query_reference_process_slot(
            e,
            crate::word_as(target)
        )
    ) != 0)
    {
        // A 16-byte bound (centre and radius) built on the stack.
        e.with_stack(0x10, |e, bound| {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x0062_40d0,
                crate::havok::collision_listener::construct_record(e, crate::word_as(bound))
            );
            let position = e.vcall(target.addr(), VSLOT_GET_POSITION, &args![]).u32();
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0098_ddd0,
                crate::ai::combat_behavior::combatgroup_initialize(
                    e,
                    crate::word_as(bound),
                    crate::word_as(position)
                )
            );
            typed_call!(
                crate::sky::FAMILY,
                0x0063_f790,
                crate::sky::runs::store_float_at_0c(e, crate::word_as(bound), 1.0f32)
            );
            if typed_call!(
                crate::dispatch::FAMILY,
                0x004b_5ff0,
                crate::dispatch::scene::in_frustum(
                    e,
                    crate::word_as(bound),
                    crate::word_as(animation_data)
                )
            ) {
                visible = true;
            }
        });
    }
    if !visible {
        return;
    }

    let mut found = false;
    e.with_stack(0x200, |e, frame| {
        let ebp = frame.addr() + 0x200;
        let ray_origin = ebp - 0x50;
        let pick_data = ebp - 0x100;
        let filter_target = ebp - 0x104;
        let collector = ebp - 0x190;
        let ray_end = ebp - 0x19c;
        let ray_end_z = ebp - 0x194;
        let filter_bits = ebp - 0x1a0;
        let filter_info = ebp - 0x1a4;
        let bound_max_buffer = ebp - 0x1b0;
        let bound_min_buffer = ebp - 0x1bc;

        let origin = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c490,
            crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(tes_cell))
        )
        .addr();
        for i in 0..3 {
            let word = e.mem.u32(origin + 4 * i);
            e.mem.set_u32(ray_origin + 4 * i, word);
        }
        // The pick data (a 0xb0-byte object, constructed by 004a3c20).
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3c20,
            crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(pick_data))
        ));
        e.mem.set_u32(filter_target, 0);
        if e.vcall(target.addr(), VSLOT_IS_MOBILE_OBJECT, &args![])
            .bool()
        {
            e.mem.set_u32(filter_target, target.addr());
        }
        let filter = e.mem.u32(filter_target);
        // The ray-hit collector built for collision layer 0x25 and the filter.
        typed_call!(
            crate::havok::FAMILY,
            0x0062_a190,
            crate::havok::ray_collector::construct_query(
                e,
                crate::word_as(collector),
                0x25u32,
                crate::word_as(filter)
            )
        );
        typed_call!(
            super::FAMILY,
            0x0059_ceb0,
            fn_0059ceb0(e, Ptr::new(pick_data), Ptr::new(collector))
        );

        let position = e.vcall(target.addr(), VSLOT_GET_POSITION, &args![]).u32();
        for i in 0..3 {
            let word = e.mem.u32(position + 4 * i);
            e.mem.set_u32(ray_end + 4 * i, word);
        }
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3da0,
            crate::cell_refs::decal_picks::fn_004a3da0(
                e,
                crate::word_as(pick_data),
                crate::word_as(ray_origin)
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0093_1ed0,
            crate::ai::movement::controller_word(
                e,
                crate::word_as(player),
                crate::word_as(filter_bits)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(e, crate::word_as(filter_info), 0u32)
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_39f0,
            crate::cell_refs::methods::bgsdecalmanager_set_mask(
                e,
                crate::word_as(filter_info),
                0x25u32
            )
        );
        let high_bits = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3a20,
            crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(filter_bits))
        );
        typed_call!(
            super::FAMILY,
            0x0059_ce80,
            fn_0059ce80(e, Ptr::new(filter_info), high_bits)
        );
        let info = e.mem.u32(filter_info);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f70,
            crate::cell_refs::reference_lifecycle::initialize_frame_bytes(
                e,
                crate::word_as(pick_data),
                crate::word_as(info)
            )
        );

        let bound_max = e
            .vcall(target.addr(), 0x1dc, &args![bound_max_buffer])
            .u32();
        let bound_min = e
            .vcall(target.addr(), 0x1d8, &args![bound_min_buffer])
            .u32();
        let height = crate::native::to_float(
            e.mem.f32(bound_max + 8) as f64 - e.mem.f32(bound_min + 8) as f64,
        );
        let eye_z = e.mem.f32(ray_end_z);
        let fractions = [0x0101_de30u32, 0x0101_1588, 0x0102_90b0];
        let mut heights = [0f32; 3];
        for (slot, fraction) in heights.iter_mut().zip(fractions) {
            let fraction: f64 = e.global(fraction);
            *slot = (x87_step(height as f64) * fraction + eye_z as f64).single();
        }

        let tes: u32 = e.global(TES);
        for height in heights {
            e.mem.set_f32(ray_end_z, height);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3eb0,
                crate::cell_refs::decal_picks::fn_004a3eb0(
                    e,
                    crate::word_as(pick_data),
                    crate::word_as(ray_end)
                )
            );
            let picked = typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8420,
                crate::cell_refs::tes_p2::tes_pick(
                    e,
                    crate::word_as(tes),
                    crate::word_as(pick_data)
                )
            );
            let picked_reference = if picked != 0 {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0056_f930,
                    crate::scene::helpers::reference_for_3d(e, crate::word_as(picked))
                )
            } else {
                0
            };
            if picked == 0 || picked_reference == target.addr() {
                found = true;
                break;
            }
        }

        if found {
            set_result(e, result, 1.0);
        } else {
            let seen = e
                .call(
                    ACTOR_LINE_OF_SIGHT,
                    &args![player, 0u32, target, 1u32, 0u32, 0u32],
                )
                .u8();
            set_result(e, result, seen as f64);
        }
        typed_call!(
            super::FAMILY,
            0x0059_cee0,
            fn_0059cee0(e, Ptr::new(collector))
        );
    });
}

// Typed from 0059c990
/// `Script::GetLOSConditionFunction`: 1.0 when the reference (an actor) has line of sight to
/// the target. For the player this is first a view test and ray casts
/// ([`get_los_player_case`]); for any other actor it is `Actor::LineOfSight`. Writes 0.0
/// otherwise.
///
/// The compiler's exception-unwinding frame and the stack cookie are not translated.
pub fn script_get_los_condition_function(
    e: &mut Engine,
    reference: Ptr,
    target: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if reference.is_null() {
        return true;
    }
    let viewer = actor_of(e, reference);
    if viewer.is_null() || target.is_null() {
        return true;
    }
    let player: u32 = e.global(PLAYER);
    if viewer.addr() == player {
        get_los_player_case(e, viewer, target, result);
    } else {
        let seen = e
            .call(
                ACTOR_LINE_OF_SIGHT,
                &args![viewer, 0u32, target, 1u32, 0u32, 0u32],
            )
            .u8();
        set_result(e, result, seen as f64);
    }
    if trace_enabled(e) {
        let sees = e.mem.f64(result.addr()) != 0.0;
        let target_name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(target))
        );
        let viewer_name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(viewer))
        );
        // "%s sees %s" / "%s can't see %s"
        let format = if sees { 0x0103_4eb4u32 } else { 0x0103_4ea4 };
        e.call(DEBUG_PRINT, &args![format, viewer_name, target_name]);
    }
    true
}

// Typed from 0059ce80
pub fn fn_0059ce80(e: &mut Engine, this: Ptr, high: u32) {
    let low = e.mem.u32(this.addr()) & 0xffff;
    e.mem.set_u32(this.addr(), low);
    e.mem.set_u32(this.addr(), (high << 16) | low);
}

// Typed from 0059ceb0
pub fn fn_0059ceb0(e: &mut Engine, this: Ptr, collector: Ptr) {
    e.mem.set_u32(this.addr() + 0xa4, collector.addr());
    e.mem.set_u32(this.addr() + 0xa8, 0);
}

// Typed from 0059cee0
/// Destructor of the ray-hit collector `GetLOS` builds (calls `0059cf00`).
pub fn fn_0059cee0(e: &mut Engine, this: Ptr) {
    typed_call!(super::FAMILY, 0x0059_cf00, fn_0059cf00(e, this));
}

// Typed from 0059cf00
pub fn fn_0059cf00(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0103_4ec4);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3ae0,
        crate::cell_refs::fields::bgsdecalmanager_write_collector_base_vtable(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 0059cf20
pub fn fn_0059cf20(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0059_cf00, fn_0059cf00(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0059cf50
/// `Script::GetDisabledConditionFunction`: with a reference, 1.0 when it is disabled (form flag
/// `0x800` and not pending enable, or pending disable). Without one, bit 0 of the byte at
/// `+0x04` of the parameter record.
pub fn script_get_disabled_condition_function(
    e: &mut Engine,
    reference: Ptr,
    record: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    if !reference.is_null() {
        set_result(e, result, 0.0);
        let disabled = (typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference))
            && !typed_call!(
                crate::scripts::FAMILY,
                0x005a_a680,
                crate::scripts::tesscript::script_is_pending_enabled_reference(
                    e,
                    crate::word_as(reference)
                )
            ))
            || typed_call!(
                crate::scripts::FAMILY,
                0x005a_a630,
                crate::scripts::tesscript::script_is_pending_disabled_reference(
                    e,
                    crate::word_as(reference)
                )
            );
        if disabled {
            set_result(e, result, 1.0);
        }
    } else if !record.is_null() {
        // Byte at +0x04 of the record (where TESForm::cFormType sits).
        let bit = e.mem.u8(record.addr() + 4) & 1 != 0;
        set_result(e, result, bit as u8 as f64);
    }
    if trace_enabled(e) {
        // "GetDisabled >> %0.f"
        trace_result(e, 0x0103_4ecc, result);
    }
    true
}

// Typed from 0059d010
/// `Script::GetLockedConditionFunction`: 2.0 for a broken lock (or a terminal the player has
/// fully hacked into), 1.0 for a locked lock (or a terminal that is not unlocked), else 0.0.
pub fn script_get_locked_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !reference.is_null() {
        let lock = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9160,
            crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(reference))
        ))
        .ptr::<()>();
        if !lock.is_null() {
            // REFR_LOCK::IsBroken
            if typed_call!(
                crate::extra_data::FAMILY,
                0x0043_0ae0,
                crate::extra_data::objects::lock_is_broken(e, crate::word_as(lock))
            ) {
                let two: f64 = e.global(0x0101_1590);
                set_result(e, result, two);
            } else if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_21a0,
                crate::forms::unplaced_a_004::flag_bit_0_at_8(e, crate::word_as(lock))
            ) {
                set_result(e, result, 1.0);
            }
        } else {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
                .into_ret()
                .ptr::<()>();
            if u32::from(typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
            )) == FORM_TYPE_TERMINAL
            {
                // PlayerCharacter::GetTerminalAccess
                let player: u32 = e.global(PLAYER);
                let access = typed_call!(
                    crate::ai::FAMILY,
                    0x0096_6c60,
                    crate::ai::playercharacter_p3::player_character_get_terminal_access(
                        e,
                        crate::word_as(player),
                        crate::word_as(reference)
                    )
                );
                if access == 2 {
                    let two: f64 = e.global(0x0101_1590);
                    set_result(e, result, two);
                } else {
                    let terminal =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                    // BGSTerminal::IsUnlocked, or JIP's answer (G70)
                    let unlocked = match jip_terminal_unlocked(e, terminal, reference.addr()) {
                        Some(unlocked) => unlocked != 0,
                        None => engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0050_1ae0,
                            crate::forms::terminal::is_unlocked(
                                e,
                                crate::word_as(terminal),
                                crate::word_as(reference)
                            )
                        ),
                    };
                    if !unlocked {
                        set_result(e, result, 1.0);
                    }
                }
            }
        }
    }
    if trace_enabled(e) {
        // "GetLocked >> %0.f"
        trace_result(e, 0x0103_4ee0, result);
    }
    true
}

// Typed from 0059d100
/// `Script::GetLockLevelConditionFunction`: the lock's level (`REFR_LOCK::GetLevel`), or for a
/// terminal -1.0 when unlocked and its hack difficulty's lock level otherwise. 0.0 for
/// anything else.
pub fn script_get_lock_level_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !reference.is_null() {
        let lock = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9160,
            crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(reference))
        ))
        .ptr::<()>();
        if !lock.is_null() {
            // REFR_LOCK::GetLevel, with the reference
            let level = typed_call!(
                crate::extra_data::FAMILY,
                0x0043_0a10,
                crate::extra_data::objects::lock_base_level(
                    e,
                    crate::word_as(lock),
                    crate::word_as(reference)
                )
            );
            set_result(e, result, level as f64);
        } else {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
                .into_ret()
                .ptr::<()>();
            if u32::from(typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
            )) == FORM_TYPE_TERMINAL
            {
                let terminal =
                    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                // BGSTerminal::IsUnlocked
                if engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0050_1ae0,
                    crate::forms::terminal::is_unlocked(
                        e,
                        crate::word_as(terminal),
                        crate::word_as(reference)
                    )
                ) {
                    let minus_one: f64 = e.global(0x0101_a6b0);
                    set_result(e, result, minus_one);
                } else {
                    // BGSTerminal::GetHackDifficultyLockLevel
                    let level = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0050_11a0,
                        crate::forms::terminal::hack_lock_level(
                            e,
                            crate::word_as(terminal),
                            crate::word_as(reference)
                        )
                    ))
                    .i32();
                    set_result(e, result, level as f64);
                }
            }
        }
    }
    if trace_enabled(e) {
        // "GetLockLevel >> %0.f"
        trace_result(e, 0x0103_4ef4, result);
    }
    true
}

// Typed from 0059d1d0
/// `Script::GetIsLockBrokenConditionFunction`: 1.0 when the reference has a broken lock, else
/// 0.0.
pub fn script_get_is_lock_broken_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !reference.is_null() {
        let lock = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9160,
            crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(reference))
        ))
        .ptr::<()>();
        if !lock.is_null() {
            // REFR_LOCK::IsBroken
            let broken = u8::from(typed_call!(
                crate::extra_data::FAMILY,
                0x0043_0ae0,
                crate::extra_data::objects::lock_is_broken(e, crate::word_as(lock))
            ));
            set_result(e, result, broken as f64);
        }
    }
    if trace_enabled(e) {
        // "GetIsLockBroken >> %0.f"
        trace_result(e, 0x0103_4f0c, result);
    }
    true
}

// Typed from 0059d250
/// `Script::GetDiseaseConditionFunction`: not implemented in the game, always 0.0 (its debug
/// line says `UNIMPLEMENTED`).
pub fn script_get_disease_condition_function(
    e: &mut Engine,
    _reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if trace_enabled(e) {
        // "UNIMPLEMENTED: GetDisease >> %0.2f"
        trace_result(e, 0x0103_4f24, result);
    }
    true
}

// Typed from 0059d2a0
/// `Script::GetVampireConditionFunction`: 1.0 when the actor is a vampire (`0047c850`), else
/// 0.0.
pub fn script_get_vampire_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && typed_call!(
            crate::draw::FAMILY,
            0x0047_c850,
            crate::draw::shapes::answers_false(e, crate::word_as(actor))
        )
    {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "GetVampire >> %0.2f"
        trace_result(e, 0x0103_4f48, result);
    }
    true
}

// Typed from 0059d320
/// `Script::GetClothingValueConditionFunction`: the character's clothing value
/// (`Character::GetClothingValue`) when the reference's base form is an `NPC_`; leaves
/// `*result` as it was otherwise.
pub fn script_get_clothing_value_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let mut character = Ptr::NULL;
    if !reference.is_null() {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
            .into_ret()
            .ptr::<()>();
        if u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
        )) == FORM_TYPE_NPC
        {
            character = reference;
        }
    }
    if !character.is_null() {
        let value = f64::from(typed_call!(
            crate::ai::FAMILY,
            0x008d_3110,
            crate::ai::character::clothing_value(e, crate::word_as(character))
        ));
        set_result(e, result, value);
    }
    if trace_enabled(e) {
        // "GetClothingValue >> %0.2f"
        trace_result(e, 0x0103_4f5c, result);
    }
    true
}

// Typed from 0059d3a0
pub fn fn_0059d3a0(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let player = Ptr::new(e.global::<u32>(PLAYER));
    typed_call!(
        super::FAMILY,
        0x0059_d400,
        script_same_faction_condition_function(e, reference, player, 0, result)
    )
}

// Typed from 0059d3c0
pub fn fn_0059d3c0(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let player = Ptr::new(e.global::<u32>(PLAYER));
    typed_call!(
        super::FAMILY,
        0x0059_d540,
        script_same_race_condition_function(e, reference, player, 0, result)
    )
}

// Typed from 0059d3e0
pub fn fn_0059d3e0(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let player = Ptr::new(e.global::<u32>(PLAYER));
    typed_call!(
        super::FAMILY,
        0x0059_d610,
        script_same_sex_condition_function(e, reference, player, 0, result)
    )
}

// Typed from 0059d400
/// `Script::SameFactionConditionFunction`: 1.0 when some faction of the first actor's base
/// data has a rank (not -1) in the second actor's base data (`TESActorBaseData::GetFactionRank`,
/// which takes whether the second reference is the player). Returns without a debug line when
/// either reference is not usable.
pub fn script_same_faction_condition_function(
    e: &mut Engine,
    reference: Ptr,
    other: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if actor.is_null() || other.is_null() {
        return true;
    }
    let actor_base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(actor))
    );
    let other_base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(other))
    );
    if actor_base != 0 && other_base != 0 {
        // The faction list of the actor's base data (+0x30).
        let mut node = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x005d_8a70,
            engine_core::typed::shared::address_plus_2c(e, actor_base + 0x30)
        ))
        .ptr::<()>();
        while !node.is_null()
            && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
            && e.mem.f64(result.addr()) != 1.0
        {
            let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            // The node's item is a faction rank record whose first field is the faction (read
            // without a null check, as the game does).
            let faction_rank = e.mem.u32(item_address);
            let faction = e.mem.u32(faction_rank);
            if faction != 0 {
                let is_player = other.addr() == e.global::<u32>(PLAYER);
                let rank = e
                    .call(0x0047_d680, &args![other_base + 0x30, faction, is_player])
                    .i32();
                if rank != -1 {
                    set_result(e, result, 1.0);
                }
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
                .into_ret()
                .ptr();
        }
    }
    if trace_enabled(e) {
        // "SameFaction >> %0.2f"
        trace_result(e, 0x0103_4f78, result);
    }
    true
}

// Typed from 0059d540
/// `Script::SameRaceConditionFunction`: 1.0 when both references are `NPC_`s of the same race
/// (`004ac110`).
pub fn script_same_race_condition_function(
    e: &mut Engine,
    reference: Ptr,
    other: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let first = npc_base_form_of(e, reference);
    let second = npc_base_form_of(e, other);
    if !first.is_null() && !second.is_null() {
        let first_race = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_c110,
            crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(first))
        );
        let second_race = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_c110,
            crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(second))
        );
        if first_race == second_race {
            set_result(e, result, 1.0);
        }
    }
    if trace_enabled(e) {
        // "SameRace >> %0.2f"
        trace_result(e, 0x0103_4f90, result);
    }
    true
}

// Typed from 0059d610
/// `Script::SameSexConditionFunction`: 1.0 when both references are `NPC_`s of the same sex
/// (`TESActorBase::GetSex`, `005f0cc0`).
pub fn script_same_sex_condition_function(
    e: &mut Engine,
    reference: Ptr,
    other: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let first = npc_base_form_of(e, reference);
    let second = npc_base_form_of(e, other);
    if !first.is_null() && !second.is_null() {
        let first_sex = typed_call!(
            crate::forms::FAMILY,
            0x005f_0cc0,
            crate::forms::actor_base::get_sex(e, crate::word_as(first))
        );
        let second_sex = typed_call!(
            crate::forms::FAMILY,
            0x005f_0cc0,
            crate::forms::actor_base::get_sex(e, crate::word_as(second))
        );
        if first_sex == second_sex {
            set_result(e, result, 1.0);
        }
    }
    if trace_enabled(e) {
        // "SameSex >> %0.2f"
        trace_result(e, 0x0103_4fa4, result);
    }
    true
}

// Typed from 0059d6e0
/// `Script::GetDetectedConditionFunction`: 1.0 when the first actor detects the second
/// (`Actor::GetDetectionLevelAgainstActor` above 0). The debug line also prints the second
/// actor's light level (virtual `+0x734` of its process, truncated).
pub fn script_get_detected_condition_function(
    e: &mut Engine,
    reference: Ptr,
    target: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let mut detection_level = 0i32;
    let mut light_level = -1i32;
    let detector = actor_of(e, reference);
    let subject = actor_of(e, target);
    if !detector.is_null()
        && !subject.is_null()
        && !typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, detector))
            .into_ret()
            .ptr::<()>()
            .is_null()
        && !typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, subject))
            .into_ret()
            .ptr::<()>()
            .is_null()
    {
        let player: u32 = e.global(PLAYER);
        // Two out bytes on the stack: the detection call's flag at +0 and the player's
        // in-combat out flag at +2.
        detection_level = e.with_stack(4, |e, out| {
            let in_combat = if subject.addr() == player {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0095_3c50,
                    crate::ai::actor_steps::player_in_combat(
                        e,
                        crate::word_as(player),
                        crate::word_as(out.byte_add(2))
                    )
                )
            } else {
                typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0049_3bb0,
                    crate::ai_queries::queries::byte_at_104(e, crate::word_as(subject))
                )
            };
            typed_call!(
                crate::ai::FAMILY,
                0x008a_0d10,
                crate::ai::actor_p3::actor_get_detection_level_against_actor(
                    e,
                    crate::word_as(detector),
                    0u8,
                    crate::word_as(subject),
                    crate::word_as(out),
                    0u8,
                    crate::word_as(in_combat),
                    0u32,
                    engine_core::Ptr::new(0)
                )
            )
        });
        if detection_level > 0 {
            set_result(e, result, 1.0);
        }
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, subject));
        let light = e.vcall(process, 0x734, &args![]).f64();
        light_level = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, light)
        ))
        .i32();
    }
    if trace_enabled(e) {
        // "GetDetected >> %i and light %i"
        e.call(
            DEBUG_PRINT,
            &args![0x0103_4fb8u32, detection_level, light_level],
        );
    }
    true
}

// Typed from 0059d840
/// `Script::GetDeadConditionFunction`: 1.0 when the actor is dead (virtual `+0x22c` with 1).
pub fn script_get_dead_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() && e.vcall(actor.addr(), 0x22c, &args![1u32]).bool() {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "GetDead >> %0.2f"
        trace_result(e, 0x0103_4fd8, result);
    }
    true
}

// Typed from 0059d8e0
/// `Script::GetItemCountConditionFunction`: how many of an item the container reference holds
/// (`InventoryChanges::GetObjectCount`); for a form list the sum over its items. A reference
/// without a container leaves `*result` at 0.0 and prints "Calling Reference is not a Container
/// Object".
pub fn script_get_item_count_condition_function(
    e: &mut Engine,
    reference: Ptr,
    form: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d310,
        crate::cell_refs::script::has_container(e, crate::word_as(reference))
    ) == 0
    {
        if trace_enabled(e) {
            // "Calling Reference is not a Container Object ..."
            e.call(DEBUG_PRINT, &args![0x0103_5004u32]);
        }
        return true;
    }
    let mut item = Ptr::NULL;
    if !form.is_null() && e.vcall(form.addr(), VSLOT_IS_BOUND_OBJECT, &args![]).bool() {
        item = form;
    }
    let inventory = if reference.is_null() {
        Ptr::NULL
    } else {
        engine_core::Ptr::<()>::new(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(reference)
            )
        ))
    };
    if !inventory.is_null() {
        if !item.is_null() {
            let count = e
                .call(INVENTORY_GET_OBJECT_COUNT, &args![inventory, item])
                .u32();
            let count = typed_call!(
                crate::dispatch::FAMILY,
                0x00ec_7d40,
                crate::dispatch::methods::object_get_2(e, crate::word_as(count))
            );
            set_result(e, result, count as f64);
        } else if !form.is_null()
            && u32::from(typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
            )) == FORM_TYPE_FORM_LIST
        {
            let mut node = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::scripts::FAMILY,
                0x0050_0940,
                crate::scripts::run::plus_18(e, crate::word_as(form))
            ))
            .ptr::<()>();
            while !node.is_null()
                && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
            {
                let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let entry = e.mem.u32(item_address);
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
                    .into_ret()
                    .ptr();
                if e.vcall(entry, VSLOT_IS_BOUND_OBJECT, &args![]).bool() {
                    let count = e
                        .call(INVENTORY_GET_OBJECT_COUNT, &args![inventory, entry])
                        .u32();
                    let count = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00ec_7d40,
                        crate::dispatch::methods::object_get_2(e, crate::word_as(count))
                    );
                    let total = (x87_step(count as f64) + e.mem.f64(result.addr())).value();
                    set_result(e, result, total);
                }
            }
        }
    }
    if trace_enabled(e) {
        // "GetItemCount >> %0.2f"
        trace_result(e, 0x0103_4fec, result);
    }
    true
}

// Typed from 0059da90
/// `Script::GetEquippedConditionFunction`: 1.0 when the actor wears or wields the item, or any
/// item of the form list (`InventoryChanges::WearingObject`).
pub fn script_get_equipped_condition_function(
    e: &mut Engine,
    reference: Ptr,
    form: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    let mut item = form;
    if !actor.is_null() && !item.is_null() {
        let mut node: Ptr = Ptr::NULL;
        if u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(item))
        )) == FORM_TYPE_FORM_LIST
        {
            node = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::scripts::FAMILY,
                0x0050_0940,
                crate::scripts::run::plus_18(e, crate::word_as(item))
            ))
            .ptr();
            let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            item = Ptr::new(e.mem.u32(item_address));
        }
        while !item.is_null() {
            if e.vcall(item.addr(), VSLOT_IS_BOUND_OBJECT, &args![]).bool() {
                let inventory = engine_core::Ptr::<()>::new(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_f220,
                    crate::forms::component_queries::inventory_changes_get_inventory_changes(
                        e,
                        crate::word_as(actor)
                    )
                ));
                // InventoryChanges::WearingObject
                if !inventory.is_null()
                    && engine_core::typed_call!(crate::forms::FAMILY, 0x004b_fda0, crate::forms::inventory_stacks::inventory_changes_wearing_object(e, crate::word_as(inventory), crate::word_as(item), 0u8); words inventory, item, 0u32)
                        != 0
                {
                    set_result(e, result, 1.0);
                    break;
                }
            }
            if !node.is_null() {
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
                    .into_ret()
                    .ptr();
            }
            item = if node.is_null() {
                Ptr::NULL
            } else {
                let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                Ptr::new(e.mem.u32(item_address))
            };
        }
    }
    if trace_enabled(e) {
        // "GetEquipped >> %0.2f"
        trace_result(e, 0x0103_5030, result);
    }
    true
}

// Typed from 0059dbe0
/// `Script::GetGoldConditionFunction`: how many caps (the form `004839c0(0xf)` returns) the
/// container reference holds.
pub fn script_get_gold_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let gold = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, 0xfu32)
    ))
    .ptr::<()>();
    if !reference.is_null()
        && !gold.is_null()
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d310,
            crate::cell_refs::script::has_container(e, crate::word_as(reference))
        ) != 0
    {
        let inventory = engine_core::Ptr::<()>::new(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(reference)
            )
        ));
        if !inventory.is_null() {
            let count = e
                .call(INVENTORY_GET_OBJECT_COUNT, &args![inventory, gold])
                .i32();
            set_result(e, result, count as f64);
        }
    }
    if trace_enabled(e) {
        // "GetGold >> %0.2f"
        trace_result(e, 0x0103_5048, result);
    }
    true
}

// Typed from 0059dc90
/// `Script::GetSleepingConditionFunction`: the actor's sleep state (virtual `+0x214`) as 0 to
/// 4: states 6 / 7 and 8 / 9 / 10 map to 1 / 2 / 2 / 3 / 4.
pub fn script_get_sleeping_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let state = e.vcall(actor.addr(), VSLOT_SIT_SLEEP_STATE, &args![]).u32();
        let additions = match state {
            10 => 4,
            9 => 3,
            7 | 8 => 2,
            6 => 1,
            _ => 0,
        };
        add_ones_to_result(e, result, additions);
    }
    if trace_enabled(e) {
        // "GetSleeping >> %0.2f"
        trace_result(e, 0x0103_505c, result);
    }
    true
}

// Typed from 0059dd90
/// `Script::GetSittingConditionFunction`: the actor's sit state (virtual `+0x214`) as 0 to 4:
/// states 1 / 2 / 3 / 4 / 5 map to 1 / 2 / 2 / 3 / 4.
pub fn script_get_sitting_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let state = e.vcall(actor.addr(), VSLOT_SIT_SLEEP_STATE, &args![]).u32();
        let additions = match state {
            5 => 4,
            4 => 3,
            2 | 3 => 2,
            1 => 1,
            _ => 0,
        };
        add_ones_to_result(e, result, additions);
    }
    if trace_enabled(e) {
        // "GetSitting >> %0.2f"
        trace_result(e, 0x0103_5074, result);
    }
    true
}

// Typed from 0059de90
/// `Script::GetFurnitureMarkerIDConditionFunction`: the marker id (virtual `+0x4c4` of the
/// actor's process) of the furniture the actor uses. The result is left alone for a non-actor.
pub fn script_get_furniture_marker_id_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
            .into_ret()
            .ptr::<()>();
        let marker_id = e
            .vcall(process.addr(), VSLOT_PROCESS_FURNITURE_MARKER_ID, &args![])
            .u32();
        set_result(e, result, marker_id as f64);
    }
    if trace_enabled(e) {
        // "GetFurnitureMarkerID >> %0.2f"
        trace_result(e, 0x0103_5088, result);
    }
    true
}

// Typed from 0059df40
/// `Script::IsCurrentFurnitureRefConditionFunction`: 1.0 when the furniture reference the actor
/// uses (virtual `+0x4c8` of its process) is the given reference.
pub fn script_is_current_furniture_ref_condition_function(
    e: &mut Engine,
    reference: Ptr,
    furniture: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
            .into_ret()
            .ptr::<()>();
        let current = e
            .vcall(process.addr(), VSLOT_PROCESS_FURNITURE_REFERENCE, &args![])
            .ptr::<()>();
        if current == furniture {
            set_result(e, result, 1.0);
        }
    }
    if trace_enabled(e) {
        // "IsCurrentFurnitureRef>> %0.2f"
        trace_result(e, 0x0103_50a8, result);
    }
    true
}

// Typed from 0059dfe0
/// `Script::IsCurrentFurnitureObjConditionFunction`: 1.0 when the base form of the furniture
/// the actor uses is the given `FURN`, or is in the given form list.
pub fn script_is_current_furniture_obj_condition_function(
    e: &mut Engine,
    reference: Ptr,
    form: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() && !form.is_null() {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
            .into_ret()
            .ptr::<()>();
        let furniture = match jip_furniture_process(e, process.addr()) {
            Some(none) => Ptr::new(none),
            None => e
                .vcall(process.addr(), VSLOT_PROCESS_FURNITURE_REFERENCE, &args![])
                .ptr::<()>(),
        };
        if !furniture.is_null() {
            if u32::from(typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
            )) == FORM_TYPE_FURNITURE
            {
                let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, furniture))
                    .into_ret()
                    .ptr::<()>();
                if base == form {
                    set_result(e, result, 1.0);
                }
            } else if u32::from(typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
            )) == FORM_TYPE_FORM_LIST
            {
                let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, furniture));
                let listed = e.with_stack(4, |e, local| {
                    e.mem.set_u32(local.addr(), base);
                    let list = engine_core::abi::RetVal::into_ret(typed_call!(
                        crate::scripts::FAMILY,
                        0x0050_0940,
                        crate::scripts::run::plus_18(e, crate::word_as(form))
                    ))
                    .ptr::<()>();
                    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x005f_65d0,
                        crate::forms::record_values::list_contains(
                            e,
                            crate::word_as(list),
                            crate::word_as(local)
                        )
                    ))
                    .bool()
                });
                if listed {
                    set_result(e, result, 1.0);
                }
            }
        }
    }
    if trace_enabled(e) {
        // "IsCurrentFurnitureObj>> %0.2f"
        trace_result(e, 0x0103_50c8, result);
    }
    true
}

// Typed from 0059e0f0
/// `Script::GetTalkedToPCConditionFunction`: 1.0 when virtual `+0x98` of the actor says it has
/// talked to the player. A null reference falls back on the first parameter as the actor
/// candidate (which is then not tested for being an actor).
pub fn script_get_talked_to_pc_condition_function(
    e: &mut Engine,
    reference: Ptr,
    fallback: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let subject = if reference.is_null() {
        fallback
    } else {
        actor_of(e, reference)
    };
    if !subject.is_null() && e.vcall(subject.addr(), VSLOT_TALKED_TO_PC, &args![]).bool() {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "GetTalkedToPC >> %0.2f"
        trace_result(e, 0x0103_50e8, result);
    }
    true
}

// Typed from 0059e1a0
pub fn fn_0059e1a0(e: &mut Engine, _reference: Ptr, form: Ptr, variable: u32, result: Ptr) -> bool {
    set_result(e, result, 0.0);
    if form.is_null() {
        return true;
    }
    let mut locals: Ptr = Ptr::NULL;
    let form_type = u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    ));
    if (FORM_TYPE_REFERENCE_FIRST..=FORM_TYPE_REFERENCE_LAST).contains(&form_type)
        || form_type == FORM_TYPE_REFERENCE_EXTRA
    {
        let extra_list = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(form)
            )
        ))
        .ptr::<()>();
        let carried_by = e
            .call(EXTRA_DATA_LIST_GET_REFERENCE_POINTER, &args![extra_list])
            .ptr::<()>();
        if carried_by.is_null() {
            locals = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_73e0,
                crate::cell_refs::refr_ownership::script_variables(e, crate::word_as(form))
            ))
            .ptr();
        } else {
            let extra_list = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(form)
                )
            ))
            .ptr::<()>();
            let owner = e
                .call(EXTRA_DATA_LIST_GET_REFERENCE_POINTER, &args![extra_list])
                .ptr::<()>();
            let item_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, form));
            let item = e
                .call(REF_GET_INVENTORY_ITEM, &args![owner, base, item_id])
                .ptr::<()>();
            if !item.is_null() {
                locals = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_dea0,
                    crate::forms::record_streams::item_change_get_script_locals(
                        e,
                        crate::word_as(item)
                    )
                ))
                .ptr();
            }
            if !item.is_null() {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_59e0,
                    crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                        e,
                        crate::word_as(item),
                        1u32
                    )
                );
            }
        }
    } else if form_type == FORM_TYPE_QUEST {
        locals = Ptr::new(typed_call!(
            super::FAMILY,
            0x0059_e300,
            fn_0059e300(e, form)
        ));
    }
    if !locals.is_null() && e.mem.u32(locals.addr()) != 0 {
        let value = e
            .call(SCRIPT_LOCALS_GET_VARIABLE, &args![locals, variable, 0u32])
            .f64();
        set_result(e, result, value);
    }
    true
}

// Typed from 0059e300
/// `[this + 0x5c]` of a quest: its script locals pointer.
pub fn fn_0059e300(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x5c)
}

// Typed from 0059e320
/// `Script::GetQuestRunningConditionFunction`: 1.0 when the quest is running
/// (`00455620`).
pub fn script_get_quest_running_condition_function(
    e: &mut Engine,
    _reference: Ptr,
    quest: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !quest.is_null()
        && typed_call!(
            crate::game_update::FAMILY,
            0x0045_5620,
            crate::game_update::scripts::quest_running(e, crate::word_as(quest))
        )
    {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "GetQuestRunning >> %0.2f"
        trace_result(e, 0x0103_5100, result);
    }
    true
}

// Typed from 0059e390
/// `Script::GetQuestCompletedConditionFunction`: 1.0 when the quest's flag byte has bit 2
/// set ([`fn_0059e400`]).
pub fn script_get_quest_completed_condition_function(
    e: &mut Engine,
    _reference: Ptr,
    quest: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !quest.is_null() && typed_call!(super::FAMILY, 0x0059_e400, fn_0059e400(e, quest)) {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "GetQuestCompleted >> %0.2f"
        trace_result(e, 0x0103_511c, result);
    }
    true
}

// Typed from 0059e400
/// True when bit 2 of the quest's flag byte (at `this + 0x3c`) is set.
pub fn fn_0059e400(e: &mut Engine, this: Ptr) -> bool {
    let flags = typed_call!(
        crate::multibound::FAMILY,
        0x005a_8080,
        crate::multibound::getters::address_3c(e, crate::word_as(this))
    );
    e.mem.u8(flags) & 2 != 0
}

// Typed from 0059e420
/// `Script::GetStageConditionFunction`: the quest's current stage.
pub fn script_get_stage_condition_function(
    e: &mut Engine,
    _reference: Ptr,
    quest: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !quest.is_null() {
        let stage = u32::from(typed_call!(
            crate::scripts::FAMILY,
            0x0060_d700,
            crate::scripts::quest_state::tes_quest_current_stage(e, crate::word_as(quest))
        ));
        set_result(e, result, stage as f64);
    }
    if trace_enabled(e) {
        // "GetStage >> %0.2f"
        trace_result(e, 0x0103_5138, result);
    }
    true
}

// Typed from 0059e490
/// `Script::GetStageDoneConditionFunction`: 1.0 when the quest has completed the stage (low
/// byte of the second parameter).
pub fn script_get_stage_done_condition_function(
    e: &mut Engine,
    _reference: Ptr,
    quest: Ptr,
    stage: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !quest.is_null()
        && (typed_call!(
            crate::scripts::FAMILY,
            0x0060_d600,
            crate::scripts::quest_state::tes_quest_stage_done_byte(
                e,
                crate::word_as(quest),
                crate::word_as(stage & 0xff)
            )
        ) != 0)
    {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "GetStageDone >> %0.2f"
        trace_result(e, 0x0103_514c, result);
    }
    true
}

// Typed from 0059e510
/// `Script::GetFactionRankDifferenceConditionFunction`: the faction rank of the actor minus
/// that of the other reference, when both are members. Returns without a debug line when the
/// actor or the other reference is missing.
pub fn script_get_faction_rank_difference_condition_function(
    e: &mut Engine,
    reference: Ptr,
    faction: Ptr,
    other: Ptr,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if actor.is_null() || other.is_null() {
        return true;
    }
    let actor_base = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(actor))
    ))
    .ptr::<()>();
    let other_base = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(other))
    ))
    .ptr::<()>();
    let faction = form_of_type(e, faction, FORM_TYPE_FACTION);
    if !actor_base.is_null() && !other_base.is_null() && !faction.is_null() {
        let player = e.global::<u32>(PLAYER);
        let actor_is_player = (actor.addr() == player) as u32;
        let actor_rank = e
            .call(
                ACTOR_BASE_DATA_GET_FACTION_RANK,
                &args![actor_base.addr() + 0x30, faction, actor_is_player],
            )
            .i32();
        let other_is_player = (other.addr() == player) as u32;
        let other_rank = e
            .call(
                ACTOR_BASE_DATA_GET_FACTION_RANK,
                &args![other_base.addr() + 0x30, faction, other_is_player],
            )
            .i32();
        if actor_rank != -1 && other_rank != -1 {
            set_result(e, result, actor_rank.wrapping_sub(other_rank) as f64);
        }
    }
    if trace_enabled(e) {
        // "GetFactionRankDifference >> %0.2f"
        trace_result(e, 0x0103_5164, result);
    }
    true
}

// Typed from 0059e650
/// `Script::GetAlarmedConditionFunction`: 1.0 when the actor's current procedure name
/// (`0088b7f0`) is "Alarm" (case-insensitive).
pub fn script_get_alarmed_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && typed_call!(
            crate::ai::FAMILY,
            0x0088_b7f0,
            crate::ai::actor_p2_sight::procedure_name(e, crate::word_as(actor))
        ) != 0
    {
        let name = typed_call!(
            crate::ai::FAMILY,
            0x0088_b7f0,
            crate::ai::actor_p2_sight::procedure_name(e, crate::word_as(actor))
        );
        // "Alarm"
        if e.call(STRING_COMPARE_NO_CASE, &args![name, 0x0103_519cu32])
            .i32()
            == 0
        {
            set_result(e, result, 1.0);
        }
    }
    if trace_enabled(e) {
        // "GetAlarmed >> %0.2f"
        trace_result(e, 0x0103_5188, result);
    }
    true
}

/// The shared body of `GetIsPleasant` and `GetIsCloudy`: the current weather's share of the
/// sky when it has the flag, plus the share of the weather it is changing from (one minus the
/// share) when that one has the flag.
fn sky_weather_flag_share(
    e: &mut Engine,
    result: Ptr,
    weather_test: fn(&mut Engine, Ptr) -> bool,
    format: u32,
) {
    let sky = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::game_update::FAMILY,
        0x0046_dd00,
        crate::game_update::cell_frame::sky_instance(e)
    ))
    .ptr::<()>();
    let current = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(sky))
    ))
    .ptr::<()>();
    let current_share = if !current.is_null() && weather_test(e, current) {
        typed_call!(
            crate::forms::FAMILY,
            0x0064_47d0,
            crate::forms::fields::combatformulas_read_f32_at_f4(e, crate::word_as(sky))
        ) as f64
    } else {
        0.0
    };
    set_result(e, result, current_share);
    let last = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(sky))
    ))
    .ptr::<()>();
    let last_share = if !last.is_null() && weather_test(e, last) {
        (x87_step(1.0)
            - typed_call!(
                crate::forms::FAMILY,
                0x0064_47d0,
                crate::forms::fields::combatformulas_read_f32_at_f4(e, crate::word_as(sky))
            ) as f64)
            .value()
    } else {
        0.0
    };
    let total = (x87_step(e.mem.f64(result.addr())) + last_share).value();
    set_result(e, result, total);
    if trace_enabled(e) {
        trace_result(e, format, result);
    }
}

// Typed from 0059e700
/// `Script::GetIsPleasantConditionFunction`: how much of the sky is pleasant weather
/// ([`fn_0059e7d0`]).
pub fn script_get_is_pleasant_condition_function(
    e: &mut Engine,
    _reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    // "GetIsPleasant >> %0.2f"
    sky_weather_flag_share(
        e,
        result,
        |e, weather| typed_call!(super::FAMILY, 0x0059_e7d0, fn_0059e7d0(e, weather)),
        0x0103_51a4,
    );
    true
}

// Typed from 0059e7d0
/// True when flag 1 of the `TESWeather` byte at `+0xeb` is set (pleasant).
pub fn fn_0059e7d0(e: &mut Engine, weather: Ptr) -> bool {
    e.mem.u8(weather.addr() + 0xeb) & 1 != 0
}

// Typed from 0059e7f0
/// `Script::GetIsCloudyConditionFunction`: how much of the sky is cloudy weather
/// ([`fn_0059e8c0`]).
pub fn script_get_is_cloudy_condition_function(
    e: &mut Engine,
    _reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    // "GetIsCloudy >> %0.2f"
    sky_weather_flag_share(
        e,
        result,
        |e, weather| typed_call!(super::FAMILY, 0x0059_e8c0, fn_0059e8c0(e, weather)),
        0x0103_51bc,
    );
    true
}

// Typed from 0059e8c0
/// True when flag 2 of the `TESWeather` byte at `+0xeb` is set (cloudy).
pub fn fn_0059e8c0(e: &mut Engine, weather: Ptr) -> bool {
    e.mem.u8(weather.addr() + 0xeb) & 2 != 0
}

// Typed from 0059e8e0
/// `Script::GetIsRainingConditionFunction`: 1.0 when [`fn_0059e950`] says it rains.
pub fn script_get_is_raining_condition_function(
    e: &mut Engine,
    _reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let sky = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::game_update::FAMILY,
        0x0046_dd00,
        crate::game_update::cell_frame::sky_instance(e)
    ))
    .ptr::<()>();
    let raining = typed_call!(super::FAMILY, 0x0059_e950, fn_0059e950(e, sky));
    set_result(e, result, if raining { 1.0 } else { 0.0 });
    if trace_enabled(e) {
        // "GetIsRaining >> %0.2f"
        trace_result(e, 0x0103_51d4, result);
    }
    true
}

/// The test behind `GetIsRaining` and `GetIsSnowing`: the weather being shown (`weather_test` on
/// `Sky::pCurrentWeather`) has passed the threshold at which that weather's precipitation
/// starts (`WEATHER_INTERPOLATE` of its entry 6 below the current weather percentage), or the
/// weather being left (`Sky::pLastWeather`) has not yet fallen below the one of its entry 7.
fn sky_precipitation_active(
    e: &mut Engine,
    sky: Ptr,
    weather_test: fn(&mut Engine, Ptr) -> bool,
) -> bool {
    // Sky::pCurrentWeather +0x10, pLastWeather +0x14, fCurrentWeatherPct +0xf4.
    let current = Ptr::new(e.mem.u32(sky.addr() + 0x10));
    if !current.is_null() && weather_test(e, current) {
        let from = e.global::<f32>(WEATHER_RAIN_FROM);
        let limit = e
            .call(WEATHER_INTERPOLATE, &args![current, 6u32, from, 0.0f32])
            .f32();
        let percent = e.mem.f32(sky.addr() + 0xf4);
        if percent as f64 > limit as f64 {
            return true;
        }
    }
    let last = Ptr::new(e.mem.u32(sky.addr() + 0x14));
    if !last.is_null() && weather_test(e, last) {
        let to = e.global::<f32>(WEATHER_RAIN_TO);
        let limit = e
            .call(WEATHER_INTERPOLATE, &args![last, 7u32, 1.0f32, to])
            .f32();
        let percent = e.mem.f32(sky.addr() + 0xf4);
        if (percent as f64) < limit as f64 {
            return true;
        }
    }
    false
}

// Typed from 0059e950
pub fn fn_0059e950(e: &mut Engine, sky: Ptr) -> bool {
    sky_precipitation_active(e, sky, |e, weather| {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_d270,
            crate::cell_refs::fields::teswater_test_bit_2_at_eb(e, crate::word_as(weather))
        )
    })
}

// Typed from 0059ea10
/// `Script::GetIsSnowingConditionFunction`: 1.0 when [`fn_0059ea80`] says it snows.
pub fn script_get_is_snowing_condition_function(
    e: &mut Engine,
    _reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let sky = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::game_update::FAMILY,
        0x0046_dd00,
        crate::game_update::cell_frame::sky_instance(e)
    ))
    .ptr::<()>();
    let snowing = typed_call!(super::FAMILY, 0x0059_ea80, fn_0059ea80(e, sky));
    set_result(e, result, if snowing { 1.0 } else { 0.0 });
    if trace_enabled(e) {
        // "GetIsSnowing >> %0.2f"
        trace_result(e, 0x0103_51ec, result);
    }
    true
}

// Typed from 0059ea80
pub fn fn_0059ea80(e: &mut Engine, sky: Ptr) -> bool {
    sky_precipitation_active(e, sky, |e, weather| {
        typed_call!(super::FAMILY, 0x0059_eb40, fn_0059eb40(e, weather))
    })
}

// Typed from 0059eb40
/// True when flag 8 of the `TESWeather` byte at `+0xeb` is set (snow).
pub fn fn_0059eb40(e: &mut Engine, weather: Ptr) -> bool {
    e.mem.u8(weather.addr() + 0xeb) & 8 != 0
}

// Typed from 0059eb60
/// `Script::GetWeatherPercentConditionFunction`: the sky's current weather percentage.
pub fn script_get_weather_percent_condition_function(
    e: &mut Engine,
    _reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let sky = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::game_update::FAMILY,
        0x0046_dd00,
        crate::game_update::cell_frame::sky_instance(e)
    ))
    .ptr::<()>();
    let percent = typed_call!(
        crate::forms::FAMILY,
        0x0064_47d0,
        crate::forms::fields::combatformulas_read_f32_at_f4(e, crate::word_as(sky))
    );
    set_result(e, result, percent as f64);
    if trace_enabled(e) {
        // "GetCurrentWeatherPercent >> %0.2f"
        trace_result(e, 0x0103_5204, result);
    }
    true
}

// Typed from 0059ebb0
/// `Script::GetIsCurrentWeatherConditionFunction`: 1.0 when the given `WTHR` is the sky's
/// current weather (a null weather matches when the sky has none).
pub fn script_get_is_current_weather_condition_function(
    e: &mut Engine,
    _reference: Ptr,
    weather: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let weather = form_of_type(e, weather, FORM_TYPE_WEATHER);
    let sky = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::game_update::FAMILY,
        0x0046_dd00,
        crate::game_update::cell_frame::sky_instance(e)
    ))
    .ptr::<()>();
    let current = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(sky))
    ))
    .ptr::<()>();
    if weather == current {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "GetIsCurrentWeather >> %0.2f"
        trace_result(e, 0x0103_5228, result);
    }
    true
}

// Typed from 0059ec30
/// `Script::GetAttackedConditionFunction`: the actor's virtual `+0x470` (a byte). Unlike its
/// neighbours it does not zero the result first: a non-actor leaves `*result` as it was.
pub fn script_get_attacked_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let attacked = e.vcall(actor.addr(), VSLOT_ATTACKED, &args![]).u8();
        set_result(e, result, attacked as f64);
    }
    if trace_enabled(e) {
        // "GetAttacked >> %0.2f"
        trace_result(e, 0x0103_5248, result);
    }
    true
}

// Typed from 0059ecc0
/// `Script::GetIsCreatureConditionFunction`: 1.0 when the reference's base form is a `CREA`.
pub fn script_get_is_creature_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !reference.is_null() {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
            .into_ret()
            .ptr::<()>();
        if u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
        )) == FORM_TYPE_CREATURE
        {
            set_result(e, result, 1.0);
        }
    }
    if trace_enabled(e) {
        // "GetIsCreature >> %0.2f"
        trace_result(e, 0x0103_5260, result);
    }
    true
}

// Typed from 0059ed30
/// `Script::GetShouldAttackConditionFunction`: 100 when the actor should attack the target (an
/// `ACHR` / `ACRE`), else 0. The result is written only when both are valid and the combat
/// manager has not already answered yes, in which case the function returns without a debug
/// line.
pub fn script_get_should_attack_condition_function(
    e: &mut Engine,
    reference: Ptr,
    target: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    let mut verdict = 0u32;
    let mut attack_target = Ptr::NULL;
    if !target.is_null() {
        let target_type = u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(target))
        ));
        if (FORM_TYPE_ACTOR_FIRST..=FORM_TYPE_ACTOR_LAST).contains(&target_type) {
            attack_target = target;
        }
    }
    let actor = actor_of(e, reference);
    if !actor.is_null() && !attack_target.is_null() {
        let flagged = (typed_call!(
            crate::ai_queries::FAMILY,
            0x0049_3bb0,
            crate::ai_queries::queries::byte_at_104(e, crate::word_as(attack_target))
        ) != 0);
        e.vcall(
            actor.addr(),
            VSLOT_ACTOR_PREPARE_ATTACK_CHECK,
            &args![attack_target, 0u32],
        );
        if flagged
            && e.vcall(attack_target.addr(), VSLOT_TARGET_COMBAT_CHECK, &args![])
                .u32()
                != 0
        {
            let manager = e.global::<u32>(COMBAT_MANAGER);
            if engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0099_2640,
                crate::ai::combat_groups::combatmanager_test_group_target_count(
                    e,
                    crate::word_as(manager),
                    crate::word_as(actor),
                    crate::word_as(attack_target)
                )
            ) {
                return true;
            }
        }
        // The out structure on the game's stack: 16 bytes, zeroed.
        let should_attack = e.with_stack(16, |e, out| {
            typed_call!(
                crate::ai::FAMILY,
                0x008b_06d0,
                crate::ai::actor_reactions::should_attack_actor(
                    e,
                    crate::word_as(actor),
                    crate::word_as(attack_target),
                    false,
                    crate::word_as(out),
                    false
                )
            )
        });
        if should_attack {
            verdict = 100;
        }
        set_result(e, result, verdict as f64);
    }
    if trace_enabled(e) {
        // "GetShouldAttack >> %i"
        e.call(DEBUG_PRINT, &args![0x0103_5278u32, verdict]);
    }
    true
}

// Typed from 0059ee80
/// `Script::GetInSameCellConditionFunction`: 1.0 when the reference and the other (placed)
/// reference are in the same parent cell.
pub fn script_get_in_same_cell_condition_function(
    e: &mut Engine,
    reference: Ptr,
    other: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let other = placed_reference_of(e, other);
    let reference_cell = if reference.is_null() {
        Ptr::NULL
    } else {
        engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        ))
        .ptr::<()>()
    };
    let other_cell = if other.is_null() {
        Ptr::NULL
    } else {
        engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(other))
        ))
        .ptr::<()>()
    };
    if !reference_cell.is_null() && !other_cell.is_null() && reference_cell == other_cell {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "GetInSameCell >> %0.2f"
        trace_result(e, 0x0103_5290, result);
    }
    true
}

// Typed from 0059ef60
/// `Script::GetInCellConditionFunction`: 1.0 when the (second parameter or calling)
/// reference's parent cell has a name starting with the given cell's. The last (reference,
/// cell, answer) is cached in globals.
pub fn script_get_in_cell_condition_function(
    e: &mut Engine,
    reference: Ptr,
    cell: Ptr,
    other: Ptr,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let cell = form_of_type(e, cell, FORM_TYPE_CELL);
    let mut subject = placed_reference_of(e, other);
    if subject.is_null() {
        subject = reference;
    }
    if !subject.is_null() {
        if subject.addr() == e.global::<u32>(IN_CELL_CACHE_REFERENCE)
            && e.global::<u32>(IN_CELL_CACHE_CELL) == cell.addr()
        {
            let cached = e.global::<f32>(IN_CELL_CACHE_RESULT);
            set_result(e, result, cached as f64);
        } else {
            let parent_cell = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(subject))
            ))
            .ptr::<()>();
            if !parent_cell.is_null() && !cell.is_null() {
                let length = e.call(CELL_GET_NAME_LENGTH, &args![cell]).u32();
                let cell_name = e.vcall(cell.addr(), VSLOT_FORM_GET_NAME, &args![]).u32();
                let parent_name = e
                    .vcall(parent_cell.addr(), VSLOT_FORM_GET_NAME, &args![])
                    .u32();
                let same = e
                    .call(
                        STRING_COMPARE_N_NO_CASE,
                        &args![parent_name, cell_name, length],
                    )
                    .i32();
                if same == 0 {
                    set_result(e, result, 1.0);
                }
            }
            e.set_global::<u32>(IN_CELL_CACHE_REFERENCE, subject.addr());
            e.set_global::<u32>(IN_CELL_CACHE_CELL, cell.addr());
            let answer = e.mem.f64(result.addr());
            e.set_global::<f32>(IN_CELL_CACHE_RESULT, crate::native::to_float(answer));
        }
    }
    if trace_enabled(e) {
        // "GetInCell >> %0.2f"
        trace_result(e, 0x0103_52a8, result);
    }
    true
}

// Typed from 0059f0c0
/// `Script::GetInWorldspaceConditionFunction`: 1.0 when the (second parameter or calling)
/// reference is in the given worldspace.
pub fn script_get_in_worldspace_condition_function(
    e: &mut Engine,
    reference: Ptr,
    worldspace: Ptr,
    other: Ptr,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let worldspace = form_of_type(e, worldspace, FORM_TYPE_WORLDSPACE);
    let mut subject = placed_reference_of(e, other);
    if subject.is_null() {
        subject = reference;
    }
    if !worldspace.is_null()
        && engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(e, crate::word_as(subject)); registers subject).ptr::<()>() == worldspace
    {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "GetInWorldspace >> %0.2f"
        trace_result(e, 0x0103_52bc, result);
    }
    true
}

// Typed from 0059f180
/// `Script::GetIsClassConditionFunction`: 1.0 when the `NPC_`'s class is the given `CLAS`.
pub fn script_get_is_class_condition_function(
    e: &mut Engine,
    reference: Ptr,
    class: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let npc = npc_base_form_of(e, reference);
    let class = form_of_type(e, class, FORM_TYPE_CLASS);
    if !npc.is_null()
        && !class.is_null()
        && engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai::FAMILY,
            0x0050_2430,
            crate::ai::actor_step::fire_node(e, crate::word_as(npc))
        ))
        .ptr::<()>()
            == class
    {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "GetIsClass >> %0.2f"
        trace_result(e, 0x0103_52d8, result);
    }
    true
}

// Typed from 0059f240
/// `Script::GetIsRaceConditionFunction`: 1.0 when the `NPC_`'s race is the given `RACE`.
pub fn script_get_is_race_condition_function(
    e: &mut Engine,
    reference: Ptr,
    race: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let npc = npc_base_form_of(e, reference);
    let race = form_of_type(e, race, FORM_TYPE_RACE);
    if !npc.is_null()
        && !race.is_null()
        && engine_core::abi::RetVal::into_ret(typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_c110,
            crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(npc))
        ))
        .ptr::<()>()
            == race
    {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "GetIsRace >> %0.2f"
        trace_result(e, 0x0103_52ec, result);
    }
    true
}

// Typed from 0059f300
/// `Script::GetIsCreatureTypeConditionFunction`: 1.0 when the `CREA`'s type byte
/// ([`fn_0059f3a0`], sign-extended) is the given number.
pub fn script_get_is_creature_type_condition_function(
    e: &mut Engine,
    reference: Ptr,
    creature_type: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let creature = base_form_of_type(e, reference, FORM_TYPE_CREATURE);
    if !creature.is_null() {
        let kind =
            typed_call!(super::FAMILY, 0x0059_f3a0, fn_0059f3a0(e, creature)) as i8 as i32 as u32;
        if kind == creature_type {
            set_result(e, result, 1.0);
        }
    }
    if trace_enabled(e) {
        // "GetIsCreatureType >> %0.2f"
        trace_result(e, 0x0103_5300, result);
    }
    true
}

// Typed from 0059f3a0
/// The type byte of a creature form (`this + 0x12c`).
pub fn fn_0059f3a0(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x12c)
}

// Typed from 0059f3c0
/// `Script::GetIsSexConditionFunction`: 1.0 when the `NPC_`'s sex is the given number.
pub fn script_get_is_sex_condition_function(
    e: &mut Engine,
    reference: Ptr,
    sex: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let npc = npc_base_form_of(e, reference);
    if !npc.is_null()
        && engine_core::abi::RetVal::into_ret(typed_call!(
            crate::forms::FAMILY,
            0x005f_0cc0,
            crate::forms::actor_base::get_sex(e, crate::word_as(npc))
        ))
        .u32()
            == sex
    {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "GetIsSex >> %0.2f"
        trace_result(e, 0x0103_531c, result);
    }
    true
}

// Typed from 0059f450
/// `Script::GetIsVoiceTypeConditionFunction`: 1.0 when the voice type of the reference's base
/// form is the given one. The last (reference, voice type) is cached in globals.
pub fn script_get_is_voice_type_condition_function(
    e: &mut Engine,
    reference: Ptr,
    voice_type: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !reference.is_null() {
        let voice = if reference.addr() == e.global::<u32>(VOICE_TYPE_CACHE_REFERENCE) {
            e.global::<u32>(VOICE_TYPE_CACHE_VOICE)
        } else {
            let mut found = 0u32;
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
                .into_ret()
                .ptr::<()>();
            let base_type = i32::from(typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
            ));
            if base_type == FORM_TYPE_VOICE_SOURCE as i32 {
                let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
                    .into_ret()
                    .ptr::<()>();
                found = typed_call!(
                    crate::ai::FAMILY,
                    0x0091_85e0,
                    crate::ai::operations::middlehighprocess_get_u32(e, crate::word_as(base))
                );
            } else if base_type > 0x29 && base_type <= FORM_TYPE_CREATURE as i32 {
                // The component at +0x30 of the NPC_ / CREA base form.
                let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
                    .into_ret()
                    .ptr::<()>();
                found = e
                    .vcall(
                        base.addr() + 0x30,
                        VSLOT_BASE_COMPONENT_VOICE_TYPE,
                        &args![],
                    )
                    .u32();
            }
            e.set_global::<u32>(VOICE_TYPE_CACHE_REFERENCE, reference.addr());
            e.set_global::<u32>(VOICE_TYPE_CACHE_VOICE, found);
            found
        };
        if voice == voice_type {
            set_result(e, result, 1.0);
        }
    }
    if trace_enabled(e) {
        // "GetIsVoiceType >> %0.2f"
        trace_result(e, 0x0103_5330, result);
    }
    true
}

// ---- The condition functions from 0059f540 on ---------------------------------------------

/// Caches of the last (reference, parameter, answer) of `GetIsPlayableRace`, `GetInFaction`,
/// `GetIsID` and `GetDisposition`.
const PLAYABLE_RACE_CACHE_REFERENCE: u32 = 0x011c_ab1c;
const PLAYABLE_RACE_CACHE_RESULT: u32 = 0x011c_ab20;
const IN_FACTION_CACHE_FACTION: u32 = 0x011c_ab00;
const IN_FACTION_CACHE_REFERENCE: u32 = 0x011c_ab04;
const IN_FACTION_CACHE_RESULT: u32 = 0x011c_ab08;
const IS_ID_CACHE_BASE: u32 = 0x011c_ab0c;
const IS_ID_CACHE_REFERENCE: u32 = 0x011c_ab10;
const DISPOSITION_CACHE_ACTOR: u32 = 0x011c_aae8;
const DISPOSITION_CACHE_TARGET: u32 = 0x011c_aaec;
const DISPOSITION_CACHE_RESULT: u32 = 0x011c_aaf0;

/// `-1.0` (`double`): the start of `GetFactionRank` and `GetGlobalValue`, and the default of the
/// package and procedure switches.
const DOUBLE_MINUS_ONE: u32 = 0x0101_a6b0;
/// `-pi`, `pi` and `2 * pi` as `double`s (`GetHeadingAngle`).
const DOUBLE_MINUS_PI: u32 = 0x0101_ff58;
const DOUBLE_PI: u32 = 0x0101_ff40;
const DOUBLE_TWO_PI: u32 = 0x0101_ff48;

/// Virtual slots the condition functions call.
const VSLOT_FORM_COMPARES_USED_ITEM: u32 = 0xe8;
const VSLOT_REF_IS_CHILD: u32 = 0x1a0;
const VSLOT_MOBILE_Z_ANGLE: u32 = 0x2bc;
const VSLOT_ACTOR_DISPOSITION_TOWARD: u32 = 0x344;
const VSLOT_KNOCKED_STATE: u32 = 0x40c;
const VSLOT_PROCESS_WEAPON_DATA: u32 = 0x148;
const VSLOT_PROCESS_PROCEDURE_OBJECT: u32 = 0x274;
const VSLOT_PROCESS_PROCEDURE_INDEX: u32 = 0x280;
const VSLOT_REF_GET_ANIMATION: u32 = 0x1e4;
const VSLOT_ACTOR_GET_MAGIC_TARGET: u32 = 0x19c;
const VSLOT_ACTOR_IS_TRESPASSING: u32 = 0x448;
const VSLOT_REF_GET_NODE: u32 = 0x1d0;
const VSLOT_NODE_FLAMES_ARGUMENT: u32 = 0xc;
const VSLOT_PLAYER_SANDMAN: u32 = 0x36c;
const VSLOT_PLAYER_CANNIBAL: u32 = 0x364;
const VSLOT_BASE_FORM_BODY_PART_DATA: u32 = 0x180;

const ACTOR_GET_DETECTION_LEVEL: u32 = 0x008a_81e0;
const ACTOR_GET_FACTION_RANK: u32 = 0x008b_8290;
const ACTOR_GET_PACKAGE_SET_AS_CURRENT: u32 = 0x0088_1510;
const ACTOR_IS_CONTINUING_PACKAGE_FOR_PC: u32 = 0x008a_69d0;
const ANIMATION_SPECIAL_IDLE_DONE_PLAYING: u32 = 0x0049_85f0;
const BODY_PART_DATA_GET_BODY_PART: u32 = 0x005e_5130;
const EXTRA_DATA_CAST: u32 = 0x0065_3270;
const EXTRA_DATA_LIST_GET_LEV_CREA_ORIGINAL_BASE: u32 = 0x0042_16f0;
const MAGIC_TARGET_GET_USAGE_MONITOR_MAGNITUDE: u32 = 0x0082_2eb0;
const NODE_FIND_BY_NAME: u32 = 0x004a_ae30;
const NODE_GET_WORLD_POSITION: u32 = 0x0045_bb80;
const REF_FIND_NODE: u32 = 0x0057_1530;
const REF_FIND_NODE_BY_NAME: u32 = 0x0049_0310;
const REF_GET_MOBILE_OBJECT_EXTRA: u32 = 0x0057_8970;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;

/// Globals and exe data the condition functions read.
const ACTOR_MAGIC_TARGET_OFFSET: u32 = 0x94;
const CONTROL_NAMES: u32 = 0x0118_c608;
const CRIT_STAGE_NAMES: u32 = 0x0119_bbb0;
const FALLBACK_WEAPON: u32 = 0x011c_a278;
const FLAMES_EXTRA_DATA_TYPE: u32 = 0x0120_2de0;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const SPINE_NODE_NAME: u32 = 0x0103_5604;
const UNKNOWN_NAME: u32 = 0x0101_5890;
const VATS: u32 = 0x011f_2250;
const WEAPON_ANIM_TYPE_TABLE: u32 = 0x0118_a838;
const TYPE_SOURCE_OF_KNOCKED_STATE_CAST: u32 = 0x0118_a6b8;
const TYPE_TARGET_OF_KNOCKED_STATE_CAST: u32 = 0x0118_c64c;
const PROCEDURE_TABLES: u32 = 0x011a_3ff0;
const PROCEDURE_SPECIAL_DEFAULT: u32 = 0x0103_57e8;
const PROCEDURE_SPECIAL_TABLE_BY_TYPE: u32 = 0x0103_57b8;
const PROCEDURE_SPECIAL_TABLE_BY_VALUE: u32 = 0x0103_57c8;

/// Form types and numbers the condition functions test.
const FORM_TYPE_GLOBAL: u32 = 6;
const FORM_TYPE_WEAPON: u32 = 0x28;
const FORM_TYPE_PACKAGE: u32 = 0x49;
const PACKAGE_TYPE_COMBAT: u32 = 0x12;
const PACKAGE_TYPE_WITH_NUMBER: u32 = 0x17;
const PACKAGE_TYPE_WITH_PROCESS_OBJECT: u32 = 0xe;
const PROCEDURE_FLEEING: u32 = 10;
const PROCEDURE_SPECIAL: u32 = 0x2a;
const VATS_MODE_TARGETING: u32 = 4;

/// `GetCurrentAIPackage`'s value for each package type 0 to 31: the address of a `double` in the
/// exe's data, or 0 for the types handled in code.
const PACKAGE_VALUE_ADDRESS: [u32; 32] = [
    0,
    0,
    0x0101_1590,
    0x0102_1928,
    0x0101_db80,
    0x0103_5708,
    0x0103_5700,
    0x0101_5a38,
    0x0102_40b8,
    0x0103_56f8,
    0x0103_56f0,
    0x0103_56e8,
    0x0103_56a8,
    0x0103_56a0,
    0x0103_56b0,
    0x0103_56b8,
    0x0103_56c0,
    0,
    0x0102_0998,
    0x0102_fc70,
    0x0101_5a40,
    0x0102_40b0,
    0x0102_0758,
    0x0103_5718,
    0x0102_e438,
    0x0103_5710,
    0x0103_56e0,
    0x0103_56d8,
    0x0103_4208,
    0x0103_56d0,
    0x0103_56c8,
    0x0102_f070,
];

/// `fn_005a1210`'s table: for each procedure number 0 to `0x36`, the address of the `double` it
/// yields in the exe's data, or 0 for the numbers handled in code.
const PROCEDURE_VALUE_ADDRESS: [u32; 0x37] = [
    0,
    0x0101_5a40,
    0,
    0x0101_1590,
    0x0102_40b0,
    0x0102_0758,
    0x0103_5718,
    0x0103_5710,
    0x0103_5700,
    0x0103_5708,
    0x0102_40b8,
    0x0103_56f0,
    0x0101_db80,
    0x0102_1928,
    0x0103_56e8,
    0x0101_5a38,
    0x0102_0998,
    0x0102_fc70,
    0x0102_e438,
    0,
    0x0103_4208,
    0,
    0x0103_56e0,
    0x0103_5840,
    0x0103_5838,
    0x0103_56d8,
    0,
    0x0103_5830,
    0x0103_56d0,
    0x0103_56c8,
    0x0101_db88,
    0x0103_5828,
    0x0102_f070,
    0x0103_56c0,
    0x0103_56b8,
    0x0103_56b0,
    0x0103_56a8,
    0x0103_56a0,
    0x0103_5820,
    0x0103_5818,
    0x0103_5810,
    0x0103_57a8,
    0,
    0x0103_57b0,
    0x0103_5808,
    0,
    0,
    0x0103_57f0,
    0,
    0x0103_57f8,
    0x0103_5800,
    0x0103_57a0,
    0x0101_e2c0,
    0,
    0x0103_56f8,
];

// ---- Helpers of the second half ---------------------------------------------------------

/// A computed double stored into a `float` field (the exe's `FSTP dword`).
#[allow(clippy::cast_possible_truncation)]
fn to_float(value: f64) -> f32 {
    value as f32
}

/// The low 16 bits of a word read as a signed `short` (the exe's `MOVSX AX`).
#[allow(clippy::cast_possible_truncation)]
fn low_i16(word: u32) -> i16 {
    word as u16 as i16
}

/// The reference as a mobile object (virtual `+0xfc`), else null.
fn mobile_object_of(e: &mut Engine, reference: Ptr) -> Ptr {
    if !reference.is_null()
        && e.vcall(reference.addr(), VSLOT_IS_MOBILE_OBJECT, &args![])
            .bool()
    {
        reference
    } else {
        Ptr::NULL
    }
}

/// The form of the weapon the process has out: the weapon data ([`VSLOT_PROCESS_WEAPON_DATA`])
/// form when that is a `WEAP`, else null (the part `IsWeaponInList` and `GetWeaponAnimType`
/// share).
fn equipped_weapon_of(e: &mut Engine, process: Ptr) -> Ptr {
    let data = e
        .vcall(process.addr(), VSLOT_PROCESS_WEAPON_DATA, &args![])
        .ptr::<()>();
    let mut weapon = Ptr::NULL;
    if !data.is_null() && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, data)) != 0 {
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, data))
            .into_ret()
            .ptr::<()>();
        if u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
        )) == FORM_TYPE_WEAPON
        {
            weapon = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, data))
                .into_ret()
                .ptr();
        }
    }
    weapon
}

// ---- The condition functions (second half) ---------------------------------------------

// Typed from 0059f540
/// `Script::GetIsPlayableRaceConditionFunction` (Xbox PDB): 1.0 when the `NPC_`'s race has its
/// playable flag ([`fn_0059f610`]). The last (reference, answer) is cached in globals and answers
/// first (the debug line is still printed).
pub fn script_get_is_playable_race_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    if e.global::<u32>(PLAYABLE_RACE_CACHE_REFERENCE) == reference.addr() {
        let cached = e.global::<f32>(PLAYABLE_RACE_CACHE_RESULT);
        set_result(e, result, cached as f64);
    } else {
        set_result(e, result, 0.0);
        let npc = npc_base_form_of(e, reference);
        if !npc.is_null() {
            let race = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_c110,
                crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(npc))
            ))
            .ptr::<()>();
            if !race.is_null() && typed_call!(super::FAMILY, 0x0059_f610, fn_0059f610(e, race)) {
                set_result(e, result, 1.0);
            }
        }
        e.set_global::<u32>(PLAYABLE_RACE_CACHE_REFERENCE, reference.addr());
        let answer = e.mem.f64(result.addr());
        e.set_global::<f32>(PLAYABLE_RACE_CACHE_RESULT, to_float(answer));
    }
    if trace_enabled(e) {
        // "GetIsPlayableRace >> %0.2f"
        trace_result(e, 0x0103_5348, result);
    }
    true
}

// Typed from 0059f610
/// True when bit 1 of the `RACE`'s flags (`this + 0x70`) is set: the race is playable.
pub fn fn_0059f610(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr() + 0x70) & 1 != 0
}

// Typed from 0059f630
pub fn script_get_in_faction_condition_function(
    e: &mut Engine,
    reference: Ptr,
    faction_form: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let faction = form_of_type(e, faction_form, FORM_TYPE_FACTION);
    if reference.addr() == e.global::<u32>(IN_FACTION_CACHE_REFERENCE)
        && faction.addr() == e.global::<u32>(IN_FACTION_CACHE_FACTION)
    {
        let cached = e.global::<f32>(IN_FACTION_CACHE_RESULT);
        set_result(e, result, cached as f64);
    } else {
        let actor = actor_of(e, reference);
        if actor.is_null() {
            return true;
        }
        if typed_call!(
            crate::ai::FAMILY,
            0x008b_8e90,
            crate::ai::movement::is_in_faction(e, crate::word_as(actor), crate::word_as(faction))
        ) {
            set_result(e, result, 1.0);
        }
        e.set_global::<u32>(IN_FACTION_CACHE_REFERENCE, reference.addr());
        e.set_global::<u32>(IN_FACTION_CACHE_FACTION, faction.addr());
        let answer = e.mem.f64(result.addr());
        e.set_global::<f32>(IN_FACTION_CACHE_RESULT, to_float(answer));
    }
    if trace_enabled(e) {
        // "GetInFaction >> %0.2f"
        trace_result(e, 0x0103_5364, result);
    }
    true
}

// Typed from 0059f730
pub fn fn_0059f730(e: &mut Engine, _reference: u32, class: Ptr, param2: u32, result: Ptr) -> bool {
    let player = Ptr::new(e.global::<u32>(PLAYER));
    typed_call!(
        super::FAMILY,
        0x0059_f180,
        script_get_is_class_condition_function(e, player, class, param2, result)
    )
}

// Typed from 0059f750
pub fn fn_0059f750(e: &mut Engine, _reference: u32, race: Ptr, param2: u32, result: Ptr) -> bool {
    let player = Ptr::new(e.global::<u32>(PLAYER));
    typed_call!(
        super::FAMILY,
        0x0059_f240,
        script_get_is_race_condition_function(e, player, race, param2, result)
    )
}

// Typed from 0059f770
pub fn fn_0059f770(e: &mut Engine, _reference: u32, sex: u32, param2: u32, result: Ptr) -> bool {
    let player = Ptr::new(e.global::<u32>(PLAYER));
    typed_call!(
        super::FAMILY,
        0x0059_f3c0,
        script_get_is_sex_condition_function(e, player, sex, param2, result)
    )
}

// Typed from 0059f790
pub fn fn_0059f790(
    e: &mut Engine,
    _reference: u32,
    faction: Ptr,
    param2: u32,
    result: Ptr,
) -> bool {
    let player = Ptr::new(e.global::<u32>(PLAYER));
    typed_call!(
        super::FAMILY,
        0x0059_f630,
        script_get_in_faction_condition_function(e, player, faction, param2, result)
    )
}

// Typed from 0059f7b0
pub fn script_get_is_id_condition_function(
    e: &mut Engine,
    reference: Ptr,
    form: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let mut bound = Ptr::NULL;
    if !form.is_null() && e.vcall(form.addr(), VSLOT_IS_BOUND_OBJECT, &args![]).bool() {
        bound = form;
    }
    if !reference.is_null() && !bound.is_null() {
        let base = if reference.addr() == e.global::<u32>(IS_ID_CACHE_REFERENCE) {
            e.global::<u32>(IS_ID_CACHE_BASE)
        } else {
            let extra_list = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(reference)
                )
            ))
            .ptr::<()>();
            let mut base = e
                .call(
                    EXTRA_DATA_LIST_GET_LEV_CREA_ORIGINAL_BASE,
                    &args![extra_list],
                )
                .u32();
            if base == 0 {
                base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            }
            e.set_global::<u32>(IS_ID_CACHE_REFERENCE, reference.addr());
            e.set_global::<u32>(IS_ID_CACHE_BASE, base);
            base
        };
        if base == bound.addr() {
            set_result(e, result, 1.0);
        }
    }
    if trace_enabled(e) {
        // "GetIsID >> %0.2f"
        trace_result(e, 0x0103_537c, result);
    }
    true
}

// Typed from 0059f890
pub fn script_is_in_list_condition_function(
    e: &mut Engine,
    reference: Ptr,
    list_form: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !reference.is_null() && !list_form.is_null() {
        let extra_list = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        ))
        .ptr::<()>();
        let mut base = e
            .call(
                EXTRA_DATA_LIST_GET_LEV_CREA_ORIGINAL_BASE,
                &args![extra_list],
            )
            .u32();
        if base == 0 {
            base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        }
        if base != 0 {
            let listed = e.with_stack(4, |e, local| {
                e.mem.set_u32(local.addr(), base);
                let list = engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::scripts::FAMILY,
                    0x0050_0940,
                    crate::scripts::run::plus_18(e, crate::word_as(list_form))
                ))
                .ptr::<()>();
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005f_65d0,
                    crate::forms::record_values::list_contains(
                        e,
                        crate::word_as(list),
                        crate::word_as(local)
                    )
                ))
                .bool()
            });
            if listed {
                set_result(e, result, 1.0);
            }
        }
    }
    if trace_enabled(e) {
        // "IsInList >> %0.2f"
        trace_result(e, 0x0103_5390, result);
    }
    true
}

// Typed from 0059f940
pub fn script_get_is_child_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !reference.is_null()
        && e.vcall(reference.addr(), VSLOT_REF_IS_CHILD, &args![0u32])
            .bool()
    {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "IsChild >> %0.2f"
        trace_result(e, 0x0103_53a4, result);
    }
    true
}

// Typed from 0059f9b0
pub fn script_get_is_used_item_condition_function(
    e: &mut Engine,
    _reference: u32,
    form: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !form.is_null() {
        let mut matched = false;
        if e.vcall(form.addr(), VSLOT_FORM_COMPARES_USED_ITEM, &args![])
            .bool()
            && typed_call!(
                crate::forms::FAMILY,
                0x0060_08f0,
                crate::forms::fields::tes_idle_manager_get_used_item(e)
            ) == form.addr()
        {
            set_result(e, result, 1.0);
            matched = true;
        }
        if !matched
            && u32::from(typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
            )) == FORM_TYPE_FORM_LIST
        {
            let used = typed_call!(
                crate::forms::FAMILY,
                0x0060_08f0,
                crate::forms::fields::tes_idle_manager_get_used_item(e)
            );
            let listed = e.with_stack(4, |e, local| {
                e.mem.set_u32(local.addr(), used);
                let list = engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::scripts::FAMILY,
                    0x0050_0940,
                    crate::scripts::run::plus_18(e, crate::word_as(form))
                ))
                .ptr::<()>();
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005f_65d0,
                    crate::forms::record_values::list_contains(
                        e,
                        crate::word_as(list),
                        crate::word_as(local)
                    )
                ))
                .bool()
            });
            if listed {
                set_result(e, result, 1.0);
            }
        }
    }
    if trace_enabled(e) {
        let name = if form.is_null() {
            UNKNOWN_NAME
        } else {
            e.vcall(form.addr(), VSLOT_FORM_GET_NAME, &args![]).u32()
        };
        // "GetIsUsedItem '%s' >> %0.2f"
        trace_labeled_result(e, 0x0103_53b8, name, result);
    }
    true
}

// Typed from 0059fa90
pub fn script_get_is_used_item_type_condition_function(
    e: &mut Engine,
    _reference: u32,
    form_type: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if form_type != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0060_08f0,
            crate::forms::fields::tes_idle_manager_get_used_item(e)
        ) != 0
    {
        let used = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::forms::FAMILY,
            0x0060_08f0,
            crate::forms::fields::tes_idle_manager_get_used_item(e)
        ))
        .ptr::<()>();
        if u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(used))
        )) == form_type
        {
            set_result(e, result, 1.0);
        }
    }
    if trace_enabled(e) {
        // "GetIsUsedItemType >> %0.2f"
        trace_result(e, 0x0103_53d4, result);
    }
    true
}

// Typed from 0059fb00
pub fn script_get_used_item_level_condition_function(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let level = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::forms::FAMILY,
        0x0060_0910,
        crate::forms::fields::tesidlemanager_read_used_item_level(e)
    ))
    .i32();
    set_result(e, result, level as f64);
    if trace_enabled(e) {
        // "GetIsUsedItemLevel >> %0.2f"
        trace_result(e, 0x0103_53f0, result);
    }
    true
}

// Typed from 0059fb50
pub fn script_get_used_item_activate_condition_function(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if (typed_call!(
        crate::forms::FAMILY,
        0x0060_0930,
        crate::forms::fields::tesidlemanager_read_used_item_activate(e)
    ) != 0)
    {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "GetIsUsedItemActivate >> %0.2f"
        trace_result(e, 0x0103_540c, result);
    }
    true
}

// Typed from 0059fbb0
pub fn script_get_is_ref_condition_function(
    e: &mut Engine,
    reference: Ptr,
    other: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let placed = placed_reference_of(e, other);
    if !reference.is_null() && !placed.is_null() && reference == placed {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "GetIsRef >> %0.2f"
        trace_result(e, 0x0103_542c, result);
    }
    true
}

// Typed from 0059fc50
pub fn script_get_faction_rank_condition_function(
    e: &mut Engine,
    reference: Ptr,
    faction_form: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    let minus_one = e.global::<f64>(DOUBLE_MINUS_ONE);
    set_result(e, result, minus_one);
    let actor = actor_of(e, reference);
    if actor.is_null() {
        return true;
    }
    // The actor's base form is fetched and not used.
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(actor))
    );
    let faction = form_of_type(e, faction_form, FORM_TYPE_FACTION);
    if !faction.is_null() {
        let is_player = actor.addr() == e.global::<u32>(PLAYER);
        let rank = e
            .call(
                ACTOR_GET_FACTION_RANK,
                &args![actor, faction, is_player as u32],
            )
            .i32();
        set_result(e, result, rank as f64);
    }
    if trace_enabled(e) {
        // "GetFactionRank >> %0.2f"
        trace_result(e, 0x0103_5440, result);
    }
    true
}

// Typed from 0059fd30
pub fn script_get_global_value_condition_function(
    e: &mut Engine,
    _reference: u32,
    global_form: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    let minus_one = e.global::<f64>(DOUBLE_MINUS_ONE);
    set_result(e, result, minus_one);
    let global = form_of_type(e, global_form, FORM_TYPE_GLOBAL);
    if !global.is_null() {
        let value = engine_core::typed_call!(crate::multibound::FAMILY, 0x0052_6ac0, crate::multibound::bsmultiboundcapsule::fn_00526ac0(e,crate::word_as(global)); registers global).f64();
        set_result(e, result, value);
    }
    if trace_enabled(e) {
        // "GetGlobalValue >> %0.2f"
        trace_result(e, 0x0103_5458, result);
    }
    true
}

// Typed from 0059fdb0
pub fn script_get_disposition_condition_function(
    e: &mut Engine,
    reference: Ptr,
    target_reference: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    let target = actor_of(e, target_reference);
    if !actor.is_null() && !target.is_null() {
        if actor.addr() == e.global::<u32>(DISPOSITION_CACHE_ACTOR)
            && target.addr() == e.global::<u32>(DISPOSITION_CACHE_TARGET)
        {
            let cached = e.global::<f32>(DISPOSITION_CACHE_RESULT);
            set_result(e, result, cached as f64);
        } else {
            let disposition = e
                .vcall(
                    actor.addr(),
                    VSLOT_ACTOR_DISPOSITION_TOWARD,
                    &args![target, 0u32],
                )
                .i32();
            set_result(e, result, disposition as f64);
            e.set_global::<u32>(DISPOSITION_CACHE_TARGET, target.addr());
            e.set_global::<u32>(DISPOSITION_CACHE_ACTOR, actor.addr());
            let answer = e.mem.f64(result.addr());
            e.set_global::<f32>(DISPOSITION_CACHE_RESULT, to_float(answer));
        }
        if trace_enabled(e) {
            let value = e.mem.f64(result.addr());
            let target_name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(target))
            );
            let actor_name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
            );
            // "%.20s disposition to %.20s is %.1f"
            e.call(
                DEBUG_PRINT,
                &args![0x0103_5470u32, actor_name, target_name, value],
            );
        }
    }
    true
}

// Typed from 0059fee0
pub fn script_get_unconscious_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7bd0,
            crate::cell_refs::methods::extradataobjects_test_reference_kind(
                e,
                crate::word_as(actor)
            )
        ) {
            set_result(e, result, 1.0);
        }
        if trace_enabled(e) {
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
            );
            let format = if e.mem.f64(result.addr()) == 0.0 {
                0x0103_5494u32 // "%s is not unconscious"
            } else {
                0x0103_54ac // "%s is unconscious"
            };
            e.call(DEBUG_PRINT, &args![format, name]);
        }
    }
    true
}

// Typed from 0059ff90
pub fn script_get_restrained_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7bf0,
            crate::cell_refs::methods::extradataobjects_test_reference_kind_2(
                e,
                crate::word_as(actor)
            )
        ) {
            set_result(e, result, 1.0);
        }
        if trace_enabled(e) {
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
            );
            let format = if e.mem.f64(result.addr()) == 0.0 {
                0x0103_54c0u32 // "%s is not restrained"
            } else {
                0x0103_54d8 // "%s is restrained"
            };
            e.call(DEBUG_PRINT, &args![format, name]);
        }
    }
    true
}

// Typed from 005a0040
/// `Script::GetRandomPercentConditionFunction` (Xbox PDB): a random number from 0 up to 100
/// ([`fn_005a00a0`] with 100, unsigned).
pub fn script_get_random_percent_condition_function(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let value = typed_call!(super::FAMILY, 0x005a_00a0, fn_005a00a0(e, 100));
    set_result(e, result, value as f64);
    if trace_enabled(e) {
        // "GetRandomPercent >> %0.2f"
        trace_result(e, 0x0103_54ec, result);
    }
    true
}

// Typed from 005a00a0
pub fn fn_005a00a0(e: &mut Engine, maximum: u32) -> u32 {
    let generator = typed_call!(
        crate::forms::FAMILY,
        0x0047_6c00,
        crate::forms::methods::bgsdestructibleobjectform_initialize_globals(e)
    )
    .addr();
    engine_core::typed_call!(crate::bs_core::FAMILY, 0x00aa_5230, crate::bs_core::bsrandom::bs_random_unsigned_int(e,crate::word_as(generator),crate::word_as(maximum)); registers generator, maximum)
        .u32()
}

// Typed from 005a00c0
/// `Script::GetLevelConditionFunction` (Xbox PDB): the actor's level (a `u16`).
pub fn script_get_level_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let level = typed_call!(
            crate::ai::FAMILY,
            0x0087_f9f0,
            crate::ai::actor_core_values::base_calculated_level(e, crate::word_as(actor))
        ) & 0xffff;
        set_result(e, result, level as f64);
    }
    if trace_enabled(e) {
        // "GetLevel >> %0.2f"
        trace_result(e, 0x0103_5508, result);
    }
    true
}

// Typed from 005a0150
pub fn script_get_armor_rating_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        // The sub-object at +0xa4 has its own vtable pointer.
        let rating = e.vcall(actor.addr() + 0xa4, 0xc, &args![0x12u32]).f64();
        set_result(e, result, rating);
        if trace_enabled(e) {
            // "Armor Rating: %0.2f"
            trace_result(e, 0x0103_551c, result);
        }
    }
    true
}

// Typed from 005a01f0
pub fn script_get_dead_count_condition_function(
    e: &mut Engine,
    _reference: u32,
    form: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !form.is_null() {
        let tes = e.global::<u32>(TES);
        let count = low_i16(u32::from(typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_9000,
            crate::cell_refs::tes_p2::fn_00459000(e, crate::word_as(tes), crate::word_as(form))
        )));
        set_result(e, result, count as f64);
        if trace_enabled(e) {
            // "Dead Count: %0.2f"
            trace_result(e, 0x0103_5530, result);
        }
    }
    true
}

// Typed from 005a0260
pub fn script_get_alert_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let alert = u32::from(typed_call!(
            crate::ai::FAMILY,
            0x008a_5e80,
            crate::ai::actor_alert::get_alert(e, crate::word_as(actor))
        )) & 0xff;
        set_result(e, result, alert as f64);
        if trace_enabled(e) {
            // "GetIsAlerted: %0.2f"
            trace_result(e, 0x0103_5544, result);
        }
    }
    true
}

// Typed from 005a02f0
pub fn script_get_player_controls_disabled_condition_function(
    e: &mut Engine,
    _reference: u32,
    mask: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let player: Ptr = Ptr::new(e.global::<u32>(PLAYER));
    if typed_call!(
        game_update::FAMILY,
        0x005a_03f0,
        game_update::readers::controls_disabled(e, player.addr(), mask)
    ) {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "GetPlayerControlsDisabled: %0.2f"
        trace_result(e, 0x0103_5580, result);
        let mut flags = typed_call!(
            game_update::FAMILY,
            0x005a_03d0,
            game_update::readers::control_flags(e, player.addr())
        ) as i8;
        for index in 0..7u32 {
            let name = e.global::<u32>(CONTROL_NAMES + 4 * index);
            if flags & 1 != 0 {
                // "     %s - Disabled"
                e.call(DEBUG_PRINT, &args![0x0103_556cu32, name]);
            } else {
                // "     %s - Enabled"
                e.call(DEBUG_PRINT, &args![0x0103_5558u32, name]);
            }
            flags >>= 1;
        }
    }
    true
}

// Typed from 005a0410
pub fn script_get_heading_angle_condition_function(
    e: &mut Engine,
    reference: Ptr,
    target: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let mobile = mobile_object_of(e, reference);
    if !mobile.is_null() && !target.is_null() {
        let direction_angle = e.with_stack(12, |e, offset| {
            let own_position = e.vcall(mobile.addr(), VSLOT_GET_POSITION, &args![]).u32();
            let target_position = e.vcall(target.addr(), VSLOT_GET_POSITION, &args![]).u32();
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(target_position),
                    crate::word_as(offset),
                    crate::word_as(own_position)
                )
            );
            to_float(typed_call!(crate::forms::FAMILY, 0x004b_13c0, crate::forms::operations::get_z_angle_from_vector(e, crate::word_as(offset)); registers offset).f64())
        });
        let facing = e
            .vcall(mobile.addr(), VSLOT_MOBILE_Z_ANGLE, &args![0u32])
            .f64();
        let mut angle = (x87_step(direction_angle as f64) - facing).value();
        let minus_pi = e.global::<f64>(DOUBLE_MINUS_PI);
        let pi = e.global::<f64>(DOUBLE_PI);
        let two_pi = e.global::<f64>(DOUBLE_TWO_PI);
        while angle < minus_pi {
            angle += two_pi;
        }
        while pi < angle {
            angle -= two_pi;
        }
        let degrees = e.global::<f64>(DEGREES_PER_RADIAN);
        set_result(e, result, (x87_step(angle) * degrees).value());
    }
    if trace_enabled(e) {
        // "Heading Angle: %0.2f"
        trace_result(e, 0x0103_55a4, result);
    }
    true
}

// Typed from 005a0550
pub fn script_is_weapon_out_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && (typed_call!(
            crate::ai::FAMILY,
            0x008a_16d0,
            crate::ai::actor_p3::actor_is_weapon_drawn(e, crate::word_as(actor))
        ) != 0)
    {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "Is Weapon Out >> %0.2f"
        trace_result(e, 0x0103_55bc, result);
    }
    true
}

// Typed from 005a05e0
pub fn script_is_weapon_in_list_condition_function(
    e: &mut Engine,
    reference: Ptr,
    list_form: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0
        && !list_form.is_null()
    {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
            .into_ret()
            .ptr::<()>();
        let mut weapon = equipped_weapon_of(e, process);
        if weapon.is_null() {
            weapon = Ptr::new(e.global::<u32>(FALLBACK_WEAPON));
        }
        if !weapon.is_null() {
            let listed = e.with_stack(4, |e, local| {
                e.mem.set_u32(local.addr(), weapon.addr());
                let list = engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::scripts::FAMILY,
                    0x0050_0940,
                    crate::scripts::run::plus_18(e, crate::word_as(list_form))
                ))
                .ptr::<()>();
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005f_65d0,
                    crate::forms::record_values::list_contains(
                        e,
                        crate::word_as(list),
                        crate::word_as(local)
                    )
                ))
                .bool()
            });
            if listed {
                set_result(e, result, 1.0);
            }
        }
    }
    if trace_enabled(e) {
        // "IsWeaponInList >> %0.2f"
        trace_result(e, 0x0103_55d4, result);
    }
    true
}

// Typed from 005a0710
pub fn script_is_facing_up_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let key = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
        )
        .addr();
        let suffix = typed_call!(super::FAMILY, 0x005a_07f0, fn_005a07f0(e));
        let mut node = e
            .call(REF_FIND_NODE, &args![actor, key, suffix])
            .ptr::<()>();
        if node.is_null() {
            node = e
                .call(REF_FIND_NODE_BY_NAME, &args![actor, key, SPINE_NODE_NAME])
                .ptr();
        }
        if node.is_null()
            || typed_call!(
                crate::havok::FAMILY,
                0x00c6_b7b0,
                crate::havok::shape_resources::bhk_ni_collision_object_get_face_up(e, node, 0)
            )
        {
            set_result(e, result, 1.0);
        }
    }
    if trace_enabled(e) {
        // "Is Facing Up >> %0.2f"
        trace_result(e, 0x0103_55ec, result);
    }
    true
}

// Typed from 005a07f0
pub fn fn_005a07f0(e: &mut Engine) -> u32 {
    e.global::<u32>(0x011c_61b4)
}

// Typed from 005a0800
pub fn script_is_left_up_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let key = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
        )
        .addr();
        let suffix = typed_call!(super::FAMILY, 0x005a_07f0, fn_005a07f0(e));
        let node = e
            .call(REF_FIND_NODE, &args![actor, key, suffix])
            .ptr::<()>();
        if node.is_null()
            || typed_call!(
                crate::havok::FAMILY,
                0x00c6_b860,
                crate::havok::shape_resources::named_object_scale_positive(e, node, 0)
            )
        {
            set_result(e, result, 1.0);
        }
    }
    if trace_enabled(e) {
        // "Is Left Up >> %0.2f"
        trace_result(e, 0x0103_5614, result);
    }
    true
}

// Typed from 005a08c0
pub fn script_get_knocked_state_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let object = e
            .call(
                RT_DYNAMIC_CAST,
                &args![
                    process,
                    0u32,
                    TYPE_SOURCE_OF_KNOCKED_STATE_CAST,
                    TYPE_TARGET_OF_KNOCKED_STATE_CAST,
                    0u32
                ],
            )
            .ptr::<()>();
        if !object.is_null() {
            let state = e.vcall(object.addr(), VSLOT_KNOCKED_STATE, &args![]).u32();
            match state {
                0 | 5 | 6 => set_result(e, result, 0.0),
                3 | 4 => set_result(e, result, 1.0),
                _ => {}
            }
        }
    }
    if trace_enabled(e) {
        // "Get Knocked State >> %0.2f"
        trace_result(e, 0x0103_5628, result);
    }
    true
}

// Typed from 005a09b0
pub fn script_get_weapon_anim_type_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
            .into_ret()
            .ptr::<()>();
        let weapon = equipped_weapon_of(e, process);
        if weapon.is_null() {
            set_result(e, result, 1.0);
        } else {
            let index = typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_6390,
                crate::cell_refs::methods::modelloader_get_current_weapon(
                    e,
                    crate::word_as(weapon)
                )
            );
            let kind = e
                .mem
                .i32(WEAPON_ANIM_TYPE_TABLE.wrapping_add((index as u32).wrapping_mul(4)));
            set_result(e, result, kind as f64);
        }
    }
    if trace_enabled(e) {
        // "Get Weapon Anim >> %0.2f"
        trace_result(e, 0x0103_5644, result);
    }
    true
}

// Typed from 005a0ab0
pub fn script_is_weapon_skill_type_condition_function(
    e: &mut Engine,
    reference: Ptr,
    skill: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let mut weapon: Ptr = Ptr::NULL;
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
        .into_ret()
        .ptr::<()>();
    if u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
    )) == FORM_TYPE_WEAPON
    {
        weapon = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
            .into_ret()
            .ptr();
    }
    if weapon.is_null() {
        if skill == 0x2d {
            set_result(e, result, 1.0);
        } else {
            return false;
        }
    } else if typed_call!(
        crate::ai::FAMILY,
        0x008d_85e0,
        crate::ai::actor_steps::word_15c(e, crate::word_as(weapon))
    ) == skill
    {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "Is Weapon Skill Type >> %0.2f"
        trace_result(e, 0x0103_5660, result);
    }
    true
}

// Typed from 005a0b60
pub fn script_get_current_ai_package_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0
        && typed_call!(
            crate::ai_queries::FAMILY,
            0x0093_44a0,
            crate::ai_queries::queries::current_package(e, crate::word_as(actor))
        ) != 0
    {
        let package = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai_queries::FAMILY,
            0x0093_44a0,
            crate::ai_queries::queries::current_package(e, crate::word_as(actor))
        ))
        .ptr::<()>();
        let kind = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(package))
        ))
        .u32();
        let value = match kind {
            0 => 0.0,
            1 => 1.0,
            2..=31 if PACKAGE_VALUE_ADDRESS[kind as usize] != 0 => {
                e.global::<f64>(PACKAGE_VALUE_ADDRESS[kind as usize])
            }
            _ => e.global::<f64>(DOUBLE_MINUS_ONE),
        };
        set_result(e, result, value);
    }
    if trace_enabled(e) {
        // "Current Process >> %0.2f"
        trace_result(e, 0x0103_5680, result);
    }
    true
}

// Typed from 005a0e80
pub fn script_is_waiting_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && typed_call!(
            crate::ai::FAMILY,
            0x008a_6210,
            crate::ai::actor_alert::is_waiting(e, crate::word_as(actor))
        )
    {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "Is Waiting >> %0.2f"
        trace_result(e, 0x0103_5720, result);
    }
    true
}

// Typed from 005a0f10
pub fn script_is_idle_playing_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !reference.is_null() {
        let animation = e
            .vcall(reference.addr(), VSLOT_REF_GET_ANIMATION, &args![])
            .ptr::<()>();
        if !animation.is_null()
            && !e
                .call(ANIMATION_SPECIAL_IDLE_DONE_PLAYING, &args![animation])
                .bool()
        {
            set_result(e, result, 1.0);
        }
    }
    if trace_enabled(e) {
        // "Is Idle Playing >> %0.2f"
        trace_result(e, 0x0103_5734, result);
    }
    true
}

// Typed from 005a0f90
/// `Script::GetCrimeConditionFunction` (Xbox PDB): 1.0 when the process lists test answers
/// yes for the actor (the reference) and the placed reference (the form parameter); the third
/// parameter is a crime number, used when it is 0 to 4 and replaced by -1 otherwise.
pub fn script_get_crime_condition_function(
    e: &mut Engine,
    reference: Ptr,
    form: Ptr,
    crime: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let target = placed_reference_of(e, form);
    let actor = actor_of(e, reference);
    if !actor.is_null() && !target.is_null() {
        let crime_number = if (0..5).contains(&(crime as i32)) {
            crime
        } else {
            0xffff_ffff
        };
        if typed_call!(
            crate::ai::FAMILY,
            0x0097_2600,
            crate::ai::process_lists::crime_matches(
                e,
                crate::word_as(PROCESS_LISTS),
                crate::word_as(actor),
                crate::word_as(target),
                crate::word_as(actor),
                crate::word_as(crime_number),
                0u32,
                crate::word_as(0xffff_ffffu32)
            )
        ) {
            set_result(e, result, 1.0);
        }
    }
    if trace_enabled(e) {
        // "GetCrime >> %0.2f"
        trace_result(e, 0x0103_5750, result);
    }
    true
}

// Typed from 005a10b0
pub fn script_is_guard_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !reference.is_null() {
        let npc = npc_base_form_of(e, reference);
        if !npc.is_null()
            && typed_call!(
                crate::ai::FAMILY,
                0x0050_2430,
                crate::ai::actor_step::fire_node(e, crate::word_as(npc))
            ) != 0
        {
            let class = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::ai::FAMILY,
                0x0050_2430,
                crate::ai::actor_step::fire_node(e, crate::word_as(npc))
            ))
            .ptr::<()>();
            if typed_call!(
                crate::forms::FAMILY,
                0x005f_6e60,
                crate::forms::records::tes_class_is_guard(e, crate::word_as(class))
            ) {
                set_result(e, result, 1.0);
            }
        }
    }
    if trace_enabled(e) {
        // "Is Guard >> %0.2f"
        trace_result(e, 0x0103_5764, result);
    }
    true
}

// Typed from 005a1150
pub fn script_is_talking_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if actor.is_null() {
        let mobile = e
            .call(REF_GET_MOBILE_OBJECT_EXTRA, &args![reference])
            .ptr::<()>();
        if !mobile.is_null()
            && (typed_call!(
                crate::ai::FAMILY,
                0x0092_f160,
                crate::ai::mobile_object::is_talking(e, crate::word_as(mobile))
            ) != 0)
        {
            set_result(e, result, 1.0);
        }
    } else if typed_call!(
        crate::ai::FAMILY,
        0x008a_67f0,
        crate::ai::actor_packages::is_talking(e, crate::word_as(actor))
    ) {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "Talking >> %0.2f"
        trace_result(e, 0x0103_5778, result);
    }
    true
}

// Typed from 005a1210
pub fn fn_005a1210(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0
        && typed_call!(
            crate::ai_queries::FAMILY,
            0x0093_44a0,
            crate::ai_queries::queries::current_package(e, crate::word_as(actor))
        ) != 0
    {
        let package = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai_queries::FAMILY,
            0x0093_44a0,
            crate::ai_queries::queries::current_package(e, crate::word_as(actor))
        ))
        .ptr::<()>();
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
            .into_ret()
            .ptr::<()>();
        let group = typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(package))
        );
        let index = e
            .vcall(process.addr(), VSLOT_PROCESS_PROCEDURE_INDEX, &args![])
            .u32();
        let table = e
            .mem
            .u32(PROCEDURE_TABLES.wrapping_add(group.wrapping_mul(4)));
        let mut procedure = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
        if engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(package))
        ))
        .u32()
            == PACKAGE_TYPE_COMBAT
            && typed_call!(
                crate::ai::FAMILY,
                0x0098_1990,
                crate::ai::methods::combat_controller_is_fleeing(e, crate::word_as(package))
            )
        {
            procedure = PROCEDURE_FLEEING;
        }
        match procedure {
            0 => set_result(e, result, 0.0),
            2 => set_result(e, result, 1.0),
            PROCEDURE_SPECIAL => {
                let object = e
                    .vcall(process.addr(), VSLOT_PROCESS_PROCEDURE_OBJECT, &args![])
                    .ptr::<()>();
                let start = e.global::<f64>(PROCEDURE_SPECIAL_DEFAULT);
                set_result(e, result, start);
                if !object.is_null() {
                    let kind = e.mem.u32(object.addr() + 4);
                    if kind == 3 {
                        let value =
                            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, object));
                        let slot = value.wrapping_add(1);
                        if slot < 7 {
                            let entry =
                                e.global::<f32>(PROCEDURE_SPECIAL_TABLE_BY_VALUE + slot * 4);
                            set_result(e, result, entry as f64);
                        }
                    } else if (kind as i32) >= 0 && kind < 4 {
                        let entry = e.global::<f32>(PROCEDURE_SPECIAL_TABLE_BY_TYPE + kind * 4);
                        set_result(e, result, entry as f64);
                    }
                }
            }
            1..=0x36 if PROCEDURE_VALUE_ADDRESS[procedure as usize] != 0 => {
                let value = e.global::<f64>(PROCEDURE_VALUE_ADDRESS[procedure as usize]);
                set_result(e, result, value);
            }
            _ => {
                let value = e.global::<f64>(DOUBLE_MINUS_ONE);
                set_result(e, result, value);
            }
        }
    }
    if trace_enabled(e) {
        // "Procedure >> %0.2f"
        trace_result(e, 0x0103_578c, result);
    }
    true
}

// Typed from 005a1770
pub fn fn_005a1770(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let start = e.global::<f64>(DOUBLE_MINUS_ONE);
    set_result(e, result, start);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let package = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai_queries::FAMILY,
            0x0093_44a0,
            crate::ai_queries::queries::current_package(e, crate::word_as(actor))
        ))
        .ptr::<()>();
        if !package.is_null() {
            let kind = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            ))
            .u32();
            if kind == PACKAGE_TYPE_WITH_PROCESS_OBJECT {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
                    .into_ret()
                    .ptr::<()>();
                if !process.is_null() {
                    let object = e
                        .vcall(process.addr(), VSLOT_PROCESS_PROCEDURE_OBJECT, &args![])
                        .ptr::<()>();
                    if !object.is_null() {
                        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, object))
                            .into_ret()
                            .i32();
                        set_result(e, result, id as f64);
                    }
                }
            } else if kind == PACKAGE_TYPE_WITH_NUMBER {
                let number = engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::forms::FAMILY,
                    0x004f_d3c0,
                    crate::forms::fields::read_u32_at_84(e, crate::word_as(package))
                ))
                .i32();
                set_result(e, result, number as f64);
            }
        }
    }
    if trace_enabled(e) {
        // "Procedure >> %0.2f"
        trace_result(e, 0x0103_578c, result);
    }
    true
}

// Typed from 005a1880
pub fn script_get_wind_speed_condition_function(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let tes = e.global::<u32>(TES);
    if tes == 0 || typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, tes)) == 0 {
        return false;
    }
    let sky = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, tes))
        .into_ret()
        .ptr::<()>();
    let speed = f64::from(typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_36e0,
        crate::cell_refs::tes::fn_004536e0(e, crate::word_as(sky))
    ));
    set_result(e, result, speed);
    if trace_enabled(e) {
        // "GetWindSpeed >> %0.2f"
        trace_result(e, 0x0103_5848, result);
    }
    true
}

// Typed from 005a1900
pub fn script_is_trespassing_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && e.vcall(actor.addr(), VSLOT_ACTOR_IS_TRESPASSING, &args![])
            .bool()
    {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "Is Trespassing Value %0.2f"
        trace_result(e, 0x0103_5860, result);
    }
    true
}

// Typed from 005a19a0
/// `Script::IsInMyOwnedCellConditionFunction` (Xbox PDB): 1.0 when the actor's parent cell is
/// owned by the actor (the cell ownership test).
pub fn script_is_in_my_owned_cell_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        ) != 0
    {
        let cell = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        ))
        .ptr::<()>();
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6ca0,
            crate::cell_refs::components::tesobjectcell_test_actor_base_get_faction_rank(
                e,
                crate::word_as(cell),
                crate::word_as(actor)
            )
        ) {
            set_result(e, result, 1.0);
        }
    }
    if trace_enabled(e) {
        // "Is in owned cell value %0.2f"
        trace_result(e, 0x0103_587c, result);
    }
    true
}

// Typed from 005a1a40
pub fn script_is_continuing_package_pc_near_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let near = e
            .call(ACTOR_IS_CONTINUING_PACKAGE_FOR_PC, &args![actor])
            .u8();
        set_result(e, result, near as f64);
    }
    if trace_enabled(e) {
        // "is continuing package near PC value %0.2f"
        trace_result(e, 0x0103_589c, result);
    }
    true
}

// Typed from 005a1ad0
/// `Script::CanHaveFlamesConditionFunction` (Xbox PDB): looks up the extra data of the reference's
/// node by the flames name, converts it and asks the model loader test; 1.0 or 0.0 when the node
/// has the extra data.
pub fn script_can_have_flames_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !reference.is_null() {
        let name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_8a80,
            crate::cell_refs::fields::modelloader_read_addon_node_name(e)
        );
        let node = e
            .vcall(reference.addr(), VSLOT_REF_GET_NODE, &args![])
            .ptr::<()>();
        let extra = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::scene::FAMILY,
            0x00a5_bdd0,
            crate::scene::extra::get_extra_data(e, crate::word_as(node), crate::word_as(name))
        ))
        .ptr::<()>();
        if !extra.is_null() {
            let converted = e
                .call(EXTRA_DATA_CAST, &args![FLAMES_EXTRA_DATA_TYPE, extra])
                .ptr::<()>();
            let can = typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_8a40,
                crate::cell_refs::operations::modelloader_test_argument(
                    e,
                    crate::word_as(converted)
                )
            );
            set_result(e, result, if can { 1.0 } else { 0.0 });
        }
    }
    if trace_enabled(e) {
        // "CanHaveFlames >> %0.2f"
        trace_result(e, 0x0103_58c8, result);
    }
    true
}

// Typed from 005a1b80
pub fn script_has_flames_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !reference.is_null()
        && e.vcall(reference.addr(), VSLOT_REF_GET_NODE, &args![])
            .u32()
            != 0
    {
        let node = e
            .vcall(reference.addr(), VSLOT_REF_GET_NODE, &args![])
            .ptr::<()>();
        if !node.is_null() {
            let argument = e
                .vcall(node.addr(), VSLOT_NODE_FLAMES_ARGUMENT, &args![])
                .u32();
            let has = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_8400,
                crate::cell_refs::scene_effects::tes_object_refr_has_addon_nodes(
                    e,
                    crate::word_as(argument)
                )
            ))
            .bool();
            set_result(e, result, if has { 1.0 } else { 0.0 });
        }
    }
    if trace_enabled(e) {
        // "HasFlames >> %0.2f"
        trace_result(e, 0x0103_58e0, result);
    }
    true
}

// Typed from 005a1c30
pub fn script_get_open_state_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !reference.is_null() {
        let state = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_b250,
            crate::forms::file_records::bgs_open_close_form_get_open_state(
                e,
                crate::word_as(reference)
            )
        ) as i32;
        set_result(e, result, state as f64);
    }
    if trace_enabled(e) {
        // "GetOpenState >> %0.2f"
        trace_result(e, 0x0103_58f4, result);
    }
    true
}

// Typed from 005a1c90
pub fn script_get_is_current_package_condition_function(
    e: &mut Engine,
    reference: Ptr,
    package: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    let wanted = form_of_type(e, package, FORM_TYPE_PACKAGE);
    if !actor.is_null() && !wanted.is_null() {
        let mut current = e
            .call(ACTOR_GET_PACKAGE_SET_AS_CURRENT, &args![actor])
            .ptr::<()>();
        if !current.is_null()
            && typed_call!(
                crate::forms::FAMILY,
                0x0067_4d40,
                crate::forms::package::is_created(e, crate::word_as(current))
            )
        {
            let list = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(actor)
                )
            ))
            .ptr::<()>();
            if typed_call!(
                crate::extra_data::FAMILY,
                0x0041_cb10,
                crate::extra_data::packages::package(e, crate::word_as(list))
            ) != 0
            {
                let list = engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(actor)
                    )
                ))
                .ptr::<()>();
                current = engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_cb10,
                    crate::extra_data::packages::package(e, crate::word_as(list))
                ))
                .ptr::<()>();
            }
        }
        if current == wanted {
            set_result(e, result, 1.0);
        }
    }
    if trace_enabled(e) {
        // "GetIsCurrentPackage >> %0.2f"
        trace_result(e, 0x0103_590c, result);
    }
    true
}

// Typed from 005a1d80
pub fn script_get_day_of_week_condition_function(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let day = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::dispatch::FAMILY,
        0x0086_7ef0,
        crate::dispatch::misc_018::fn_00867ef0(e, crate::word_as(CALENDAR))
    ))
    .i32();
    set_result(e, result, day as f64);
    if trace_enabled(e) {
        // "GetDayOfWeek >> %0.2f"
        trace_result(e, 0x0103_592c, result);
    }
    true
}

// Typed from 005a1de0
pub fn script_is_pc_sleeping_condition_function(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let player: Ptr = Ptr::new(e.global::<u32>(PLAYER));
    let sleeping = typed_call!(
        game_update::FAMILY,
        0x005a_1e50,
        game_update::readers::byte_658(e, player.addr())
    ) != 0;
    set_result(e, result, if sleeping { 1.0 } else { 0.0 });
    if trace_enabled(e) {
        // "IsPlayerSleeping >> %0.2f"
        trace_result(e, 0x0103_5944, result);
    }
    true
}

// Typed from 005a1e70
/// `Script::IsPCAMurdererConditionFunction` (Xbox PDB): 1.0 when the player's murderer test
/// says yes.
pub fn script_is_pca_murderer_condition_function(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let player = e.global::<u32>(PLAYER);
    let murderer = typed_call!(
        crate::ai::FAMILY,
        0x0095_3f60,
        crate::ai::fields::playercharacter_read_u8_at_6d8(e, crate::word_as(player))
    );
    set_result(e, result, if murderer { 1.0 } else { 0.0 });
    if trace_enabled(e) {
        // "IsPlayerAMurderer >> %0.2f"
        trace_result(e, 0x0103_5960, result);
    }
    true
}

// Typed from 005a1ee0
pub fn script_get_detection_level_condition_function(
    e: &mut Engine,
    reference: Ptr,
    target: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !reference.is_null() {
        set_result(e, result, 0.0);
        let actor = actor_of(e, reference);
        if !actor.is_null() && !target.is_null() {
            let level = e
                .call(ACTOR_GET_DETECTION_LEVEL, &args![actor, target])
                .i32();
            set_result(e, result, level as f64);
            if trace_enabled(e) {
                let value = e.mem.f64(result.addr());
                let target_name = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_d520,
                    crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(target))
                );
                let actor_name = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_d520,
                    crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
                );
                // "%s detects %s at level %.02f"
                e.call(
                    DEBUG_PRINT,
                    &args![0x0103_597cu32, actor_name, target_name, value],
                );
            }
        }
    }
    true
}

// Typed from 005a1fa0
pub fn script_is_swimming_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && typed_call!(
            dispatch::FAMILY,
            0x005a_2030,
            dispatch::refs::byte_14d(e, actor)
        ) != 0
    {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "Is Swimming >> %0.2f"
        trace_result(e, 0x0103_599c, result);
    }
    true
}

// Typed from 005a2050
pub fn script_get_amount_stolen_sold_condition_function(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let player = Ptr::new(e.global::<u32>(PLAYER));
    let amount = typed_call!(super::FAMILY, 0x005a_20b0, fn_005a20b0(e, player)) as i32;
    set_result(e, result, amount as f64);
    if trace_enabled(e) {
        // "Amount stolen the player sold >> %0.2f"
        trace_result(e, 0x0103_59b4, result);
    }
    true
}

// Typed from 005a20b0
/// The `int` at `+0x6dc` of the player (`this`), which `GetAmountStolenSold` reads.
pub fn fn_005a20b0(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x6dc)
}

// Typed from 005a20d0
pub fn script_get_pc_expelled_condition_function(
    e: &mut Engine,
    _reference: u32,
    faction: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !faction.is_null()
        && typed_call!(
            crate::forms::FAMILY,
            0x0047_d720,
            crate::forms::actor_base_data::faction_flag_8(e, crate::word_as(faction))
        )
    {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        if e.mem.f64(result.addr()) == 0.0 {
            // "PC is not expelled."
            e.call(DEBUG_PRINT, &args![0x0103_59dcu32]);
        } else {
            // "PC is expelled."
            e.call(DEBUG_PRINT, &args![0x0103_59f0u32]);
        }
    }
    true
}

// Typed from 005a2150
pub fn script_get_pc_faction_murder_condition_function(
    e: &mut Engine,
    _reference: u32,
    faction: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !faction.is_null() && typed_call!(super::FAMILY, 0x005a_21d0, fn_005a21d0(e, faction)) {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        if e.mem.f64(result.addr()) == 0.0 {
            // "PC did not Murder a faction member."
            e.call(DEBUG_PRINT, &args![0x0103_5a00u32]);
        } else {
            // "PC murdered a faction member."
            e.call(DEBUG_PRINT, &args![0x0103_5a24u32]);
        }
    }
    true
}

// Typed from 005a21d0
/// True when bit `0x40` of the faction's flags (`this + 0x34`) is set.
pub fn fn_005a21d0(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr() + 0x34) & 0x40 != 0
}

// Typed from 005a21f0
pub fn script_get_player_enemyof_faction_condition_function(
    e: &mut Engine,
    _reference: u32,
    faction: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !faction.is_null() && typed_call!(super::FAMILY, 0x005a_2270, fn_005a2270(e, faction)) {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        if e.mem.f64(result.addr()) == 0.0 {
            // "PC is not an enemy of this faction."
            e.call(DEBUG_PRINT, &args![0x0103_5a44u32]);
        } else {
            // "PC Is an Enemy of the faction."
            e.call(DEBUG_PRINT, &args![0x0103_5a68u32]);
        }
    }
    true
}

// Typed from 005a2270
/// True when bit `0x10` of the faction's flags (`this + 0x34`) is set.
pub fn fn_005a2270(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr() + 0x34) & 0x10 != 0
}

// Typed from 005a2290
pub fn script_get_pc_faction_attack_condition_function(
    e: &mut Engine,
    _reference: u32,
    faction: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !faction.is_null() && typed_call!(super::FAMILY, 0x005a_2310, fn_005a2310(e, faction)) {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        if e.mem.f64(result.addr()) == 0.0 {
            // "PC did not attack a faction member."
            e.call(DEBUG_PRINT, &args![0x0103_5a88u32]);
        } else {
            // "PC attacked a faction member."
            e.call(DEBUG_PRINT, &args![0x0103_5aacu32]);
        }
    }
    true
}

// Typed from 005a2310
/// True when bit `0x20` of the faction's flags (`this + 0x34`) is set.
pub fn fn_005a2310(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr() + 0x34) & 0x20 != 0
}

// Typed from 005a2330
pub fn script_get_destroyed_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !reference.is_null()
        && typed_call!(
            crate::forms::FAMILY,
            0x0047_7ba0,
            crate::forms::fields::test_bit_23_at_8(e, crate::word_as(reference))
        )
    {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "GetDestroyed >> %.0f"
        trace_result(e, 0x0103_5acc, result);
    }
    true
}

// Typed from 005a2390
pub fn script_has_magic_effect_condition_function(
    e: &mut Engine,
    reference: Ptr,
    effect: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() && !effect.is_null() {
        let magic_target = e
            .vcall(actor.addr(), VSLOT_ACTOR_GET_MAGIC_TARGET, &args![])
            .ptr::<()>();
        if typed_call!(
            crate::magic::FAMILY,
            0x0082_2d80,
            crate::magic::magic_target::has_setting(
                e,
                crate::word_as(magic_target),
                crate::word_as(effect)
            )
        ) {
            set_result(e, result, 1.0);
        }
    }
    if trace_enabled(e) {
        // "Has Magic Effect >> %0.2f"
        trace_result(e, 0x0103_5ae4, result);
    }
    true
}

// Typed from 005a2440
pub fn script_is_spell_target_condition_function(
    e: &mut Engine,
    reference: Ptr,
    spell: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() && !spell.is_null() {
        let magic_target = e
            .vcall(actor.addr(), VSLOT_ACTOR_GET_MAGIC_TARGET, &args![])
            .ptr::<()>();
        if typed_call!(
            crate::magic::FAMILY,
            0x0082_2b90,
            crate::magic::magic_target::is_spell_target(
                e,
                crate::word_as(magic_target),
                crate::word_as(spell),
                true
            )
        ) {
            set_result(e, result, 1.0);
        }
    }
    if trace_enabled(e) {
        // "Is Spell Target >> %0.2f"
        trace_result(e, 0x0103_5b00, result);
    }
    true
}

// Typed from 005a24f0
pub fn script_get_spell_usage_number_condition_function(
    e: &mut Engine,
    reference: Ptr,
    effect: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() && !effect.is_null() {
        let magnitude = e
            .call(
                MAGIC_TARGET_GET_USAGE_MONITOR_MAGNITUDE,
                &args![actor.addr() + ACTOR_MAGIC_TARGET_OFFSET, effect],
            )
            .f64();
        set_result(e, result, magnitude);
    }
    if trace_enabled(e) {
        // "GetSpellUsageNum >> %0.2f"
        trace_result(e, 0x0103_5b1c, result);
    }
    true
}

// Typed from 005a2590
pub fn script_get_vats_mode_condition_function(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let mode = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS))
        .into_ret()
        .i32();
    set_result(e, result, mode as f64);
    if trace_enabled(e) {
        // "VATS Mode >> %0.2f"
        trace_result(e, 0x0103_5b38, result);
    }
    true
}

// Typed from 005a25f0
pub fn script_get_vats_target_height_condition_function(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS)) == VATS_MODE_TARGETING {
        let action = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai::FAMILY,
            0x009c_71c0,
            crate::ai::components::vats_get_current_action(e, crate::word_as(VATS))
        ))
        .ptr::<()>();
        if !action.is_null() {
            let action_type = e.mem.u32(action.addr());
            if typed_call!(
                crate::forms::FAMILY,
                0x0066_dde0,
                crate::forms::actionpoints::action_points_is_attack_action(
                    e,
                    crate::word_as(action_type)
                )
            ) {
                let target = Ptr::<()>::new(e.mem.u32(action.addr() + 0xc));
                let body_part = e.mem.u32(action.addr() + 0x10);
                if !target.is_null() {
                    let node = e
                        .vcall(target.addr(), VSLOT_REF_GET_NODE, &args![])
                        .ptr::<()>();
                    e.with_stack(12, |e, vector| {
                        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vector));
                    });
                    let mut target_z = None;
                    if body_part != 0xffff_ffff
                        && e.vcall(target.addr(), VSLOT_IS_ACTOR, &args![]).bool()
                    {
                        let base = engine_core::abi::RetVal::into_ret(typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_81e0,
                            crate::extra_data::access::save_form(e, crate::word_as(target))
                        ))
                        .ptr::<()>();
                        let body_part_data = e
                            .vcall(base.addr(), VSLOT_BASE_FORM_BODY_PART_DATA, &args![])
                            .ptr::<()>();
                        if !body_part_data.is_null() {
                            let part = e
                                .call(
                                    BODY_PART_DATA_GET_BODY_PART,
                                    &args![body_part_data, body_part],
                                )
                                .ptr::<()>();
                            if !part.is_null() {
                                let name = typed_call!(
                                    crate::dispatch::FAMILY,
                                    0x0043_b230,
                                    crate::dispatch::scene::first_controller(
                                        e,
                                        crate::word_as(part)
                                    )
                                )
                                .addr();
                                let target_node = e
                                    .vcall(target.addr(), VSLOT_REF_GET_NODE, &args![])
                                    .ptr::<()>();
                                let part_node = e
                                    .call(NODE_FIND_BY_NAME, &args![target_node, name])
                                    .ptr::<()>();
                                if !part_node.is_null() {
                                    let position = e
                                        .call(NODE_GET_WORLD_POSITION, &args![part_node])
                                        .ptr::<()>();
                                    target_z = Some(e.mem.f32(position.addr() + 8));
                                }
                            }
                        }
                    }
                    let target_z = match target_z {
                        Some(z) => z,
                        None if !node.is_null() => {
                            let bound =
                                typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node))
                                    .into_ret()
                                    .ptr::<()>();
                            let center =
                                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound))
                                    .into_ret()
                                    .ptr::<()>();
                            e.mem.f32(center.addr() + 8)
                        }
                        None => {
                            let position = e
                                .vcall(target.addr(), VSLOT_GET_POSITION, &args![])
                                .ptr::<()>();
                            e.mem.f32(position.addr() + 8)
                        }
                    };
                    let player = e.global::<u32>(PLAYER);
                    let player_position = e.vcall(player, VSLOT_GET_POSITION, &args![]).ptr::<()>();
                    let player_z = e.mem.f32(player_position.addr() + 8);
                    set_result(
                        e,
                        result,
                        (x87_step(target_z as f64) - player_z as f64).value(),
                    );
                }
            }
        }
    }
    if trace_enabled(e) {
        // "VATS Target Height >> %0.2f"
        trace_result(e, 0x0103_5b4c, result);
    }
    true
}

// Typed from 005a27e0
pub fn fn_005a27e0(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    if reference.is_null() {
        return false;
    }
    set_result(e, result, 0.0);
    if typed_call!(
        crate::game_update::FAMILY,
        0x0057_2d30,
        crate::game_update::script_blocks::has_action(e, crate::word_as(reference), 8u32)
    ) {
        set_result(e, result, 1.0);
    }
    true
}

// Typed from 005a2810
pub fn script_get_sandman_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let player = e.global::<u32>(PLAYER);
    if reference.addr() == player {
        let sandman = e.vcall(player, VSLOT_PLAYER_SANDMAN, &args![]).u8();
        set_result(e, result, sandman as f64);
    }
    if trace_enabled(e) {
        // "Player is in Sandman action >> %0.2f"
        trace_result(e, 0x0103_5b68, result);
    }
    true
}

// Typed from 005a2890
pub fn script_get_cannibal_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let player = e.global::<u32>(PLAYER);
    if reference.addr() == player {
        let cannibal = e.vcall(player, VSLOT_PLAYER_CANNIBAL, &args![]).u8();
        set_result(e, result, cannibal as f64);
    }
    if trace_enabled(e) {
        // "Player is in Cannibal action >> %0.2f"
        trace_result(e, 0x0103_5b90, result);
    }
    true
}

// Typed from 005a2910
pub fn script_is_in_crit_stage_condition_function(
    e: &mut Engine,
    reference: Ptr,
    stage: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if e.vcall(reference.addr(), VSLOT_IS_ACTOR, &args![]).bool()
        && typed_call!(
            crate::ai::FAMILY,
            0x005a_29b0,
            crate::ai::fields::middle_high_process_get_last_idle_played(
                e,
                crate::word_as(reference)
            )
        )
        .addr()
            == stage
    {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        let verdict: u32 = if e.mem.f64(result.addr()) == 1.0 {
            // "IS"
            0x0103_5bd8
        } else {
            // "IS NOT"
            0x0103_5bd0
        };
        let name = e
            .mem
            .u32(CRIT_STAGE_NAMES.wrapping_add(stage.wrapping_mul(4)));
        // "Actor %s in stage %s."
        e.call(DEBUG_PRINT, &args![0x0103_5bb8u32, verdict, name]);
    }
    true
}

// Typed from 005a29d0
/// `Script::HasBeenEatenConditionFunction` (Xbox PDB): 1.0 when the actor test says the actor
/// has been eaten. The reference is not checked for null (the virtual `IsActor` is called on it
/// directly).
pub fn script_has_been_eaten_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if e.vcall(reference.addr(), VSLOT_IS_ACTOR, &args![]).bool()
        && (typed_call!(
            crate::dispatch::FAMILY,
            0x008a_8170,
            crate::dispatch::methods::query_extra_list(e, crate::word_as(reference))
        ) != 0)
    {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "Actor has been eaten >> %0.2f"
        trace_result(e, 0x0103_5bdc, result);
    }
    true
}
