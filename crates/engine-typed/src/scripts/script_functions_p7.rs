use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// ---- The eight words of a script command body ----------------------------

/// The eight stack words of a script command body (`cdecl`, in the order the
/// caller pushes them: the first is the one at `[ebp+8]`). Field names follow
/// how the bodies use them: `this_obj` is the reference the command runs on,
/// `script_obj` the running script (its name is printed by `005b4be0`) and
/// `result` the `double` a function-style command writes its value to;
/// `param_info`, `script_data`, `containing_obj`, `event_list` and
/// `opcode_offset` are only passed on to `Script::ParseParameters` (and
/// `containing_obj` is a second reference in `005b53d0` and `005b5860`).
#[derive(Clone, Copy, Debug)]
pub struct ScriptArgs {
    /// `[ebp+0x08]`.
    pub param_info: u32,
    /// `[ebp+0x0c]`.
    pub script_data: u32,
    /// `[ebp+0x10]`.
    pub this_obj: Ptr,
    /// `[ebp+0x14]`.
    pub containing_obj: Ptr,
    /// `[ebp+0x18]`.
    pub script_obj: Ptr,
    /// `[ebp+0x1c]`.
    pub event_list: u32,
    /// `[ebp+0x20]`.
    pub result: Ptr,
    /// `[ebp+0x24]`.
    pub opcode_offset: u32,
}

// ---- Callees outside the unit (by exe address) -----------------------------

/// `Script::ParseParameters` (Xbox PDB), `cdecl`, varargs.
pub(crate) const PARSE_PARAMETERS: u32 = 0x005a_ccb0;
/// RTTI type descriptor of `TESObjectREFR` (`.?AVTESObjectREFR@@`).
pub(crate) const RTTI_TES_OBJECT_REFR: u32 = 0x0118_41cc;
/// RTTI type descriptor of `Actor` (`.?AVActor@@`).
pub(crate) const RTTI_ACTOR: u32 = 0x0118_46d4;

/// Form type byte (`this + 4`, `movzx`).
pub(crate) const FORM_TYPE: u32 = 0x0040_1170;
/// `ExtraDataList::GetContainerChanges` (Xbox PDB).
pub(crate) const GET_CONTAINER_CHANGES: u32 = 0x0041_8520;

pub(crate) fn form_type(e: &mut Engine, form: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )
    .into_ret()
    .u32()
}
/// `Interface::GetPipboy` (Xbox PDB), `cdecl`, no arguments.
pub(crate) const INTERFACE_GET_PIPBOY: u32 = 0x0070_5990;
/// `__RTDynamicCast` (`object, 0, source type, target type, 0`).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `Script::PutNumericIDInDouble` (Xbox PDB), `cdecl` (`address of the id,
/// double* result`).
const PUT_NUMERIC_ID_IN_DOUBLE: u32 = 0x005a_cc70;
/// `this + 0x44`: the extra data list of a reference (`thiscall`).
const EXTRA_DATA_LIST: u32 = 0x005d_43c0;
/// `Interface::CloseConsole` (Xbox PDB).
const CLOSE_CONSOLE: u32 = 0x0070_3da0;

// ---- Globals and constants ---------------------------------------------------

/// The `PlayerCharacter` singleton pointer.
const PLAYER: u32 = 0x011d_ea3c;
/// The process lists singleton (the `this` of [`PROCESS_LISTS_VISIT`]).
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// Pointer to the object whose list [`LIST_FIRST_NODE`] walks.
const LIST_OWNER: u32 = 0x011c_3f2c;

/// Virtual slot `0x100` of a reference: a test returning `AL`.
const REFERENCE_TEST_SLOT: u32 = 0x100;
/// `Interface::QueueMenuCreate` (Xbox PDB), `cdecl` (`menu, reference, 0, 0,
/// flag, 0`).
const QUEUE_MENU_CREATE: u32 = 0x0070_9470;
/// `TutorialMenu::Create` (Xbox PDB), `cdecl` (`value, 0`).
const TUTORIAL_MENU_CREATE: u32 = 0x007e_8890;
/// `cdecl`, no arguments: always 1 (`tesscriptfunctions.cpp`).
const ALWAYS_TRUE: u32 = 0x005d_4a40;

/// Operator `new` (`size`).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `Character::Character` (Xbox PDB), `thiscall` on the new block.
const CHARACTER_CONSTRUCT: u32 = 0x008d_1d30;
/// `Creature::Creature` (Xbox PDB), `thiscall` on the new block.
const CREATURE_CONSTRUCT: u32 = 0x008d_43a0;
/// `TESObjectREFR::SetEncounterZone` (Xbox PDB), `thiscall` (`zone`).
const REFERENCE_SET_ENCOUNTER_ZONE: u32 = 0x0056_7dd0;
/// `thiscall` on an extra data list (`count`): sets the count extra
/// (type `0x1e`), `extradatalist.cpp`.
const EXTRA_LIST_SET_COUNT: u32 = 0x0042_1540;
/// `thiscall` on a reference: `*(this + 0x40)`, its parent cell (the same
/// body as [`PLAYER_GET_PARENT_CELL`]).
const REFERENCE_PARENT_CELL: u32 = 0x008d_6f30;
/// `TESObjectREFR::SetObjectReference` (Xbox PDB), `thiscall` (`base form`).
const REFERENCE_SET_OBJECT_REFERENCE: u32 = 0x0057_5690;
/// `thiscall` on `form + 0x30` (`tesactorbasedata.cpp`): a test returning
/// `AL`.
const ACTOR_BASE_DATA_TEST: u32 = 0x0047_cdb0;
/// `thiscall` on `form + 0x30` (`reference`), `tesactorbasedata.cpp`.
const ACTOR_BASE_DATA_APPLY: u32 = 0x0047_ce10;
/// `thiscall` on a cell: bit 0 of the byte at `this + 0x24`.
const CELL_FLAG_BIT_0: u32 = 0x0042_5fd0;
/// `TESObjectREFR::GetWorldSpace` (Xbox PDB), `thiscall`.
const REFERENCE_GET_WORLD_SPACE: u32 = 0x0057_5d70;
/// `thiscall` on a reference: `this + 0x24`, the address of a field
/// (`extradataobjects.cpp`).
const REFERENCE_FIELD_24_ADDRESS: u32 = 0x0043_0830;
/// `thiscall` on the data handler at [`LIST_OWNER`] (`tesdatahandler.cpp`):
/// eight words (`word, word, word, cell, world space, new reference, 0, 0`).
const DATA_HANDLER_FN_004698A0: u32 = 0x0046_98a0;
/// `thiscall` (`flag`) on the new reference, `tesdatahandler.cpp`.
const DATA_HANDLER_FN_0046A010: u32 = 0x0046_a010;

/// `thiscall` on the object at [`GAME_MODE_OBJECT`] (`modelloader.cpp`): its
/// `this + 4` address.
const FN_0043D4D0: u32 = 0x0043_d4d0;
/// The object [`FN_0043D4D0`] is called on.
const GAME_MODE_OBJECT: u32 = 0x011c_3ea4;
/// The task queue interface getter (loads global `011df1a8`); no argument.
const TASK_QUEUE_INTERFACE: u32 = 0x0045_37b0;
/// `cdecl` (`queue, message, three words`), `fallout/misc`: sends a message
/// to the task queue.
const TASK_QUEUE_SEND: u32 = 0x0087_a8b0;
/// The message `005d9b20` sends instead of running `005d9bc0` directly.
const TASK_MESSAGE_11DF: u32 = 0x11df;

/// `Actor::AttackAlarm` (Xbox PDB), `thiscall` (`player, 0, 1`).
const ACTOR_ATTACK_ALARM: u32 = 0x008c_0460;
/// `thiscall` on the process lists (`fallout/ai/processlists.cpp`): the
/// actor reference for an id (`id, flag, 1`).
const PROCESS_LISTS_FIND: u32 = 0x0097_0b30;
/// `ProcessLists::GetActorRefInHigh` (Xbox PDB), `thiscall` (`reference,
/// 0`).
const PROCESS_LISTS_GET_ACTOR_REF_IN_HIGH: u32 = 0x0097_0a20;
/// `TESObjectREFR::GetOwner` (Xbox PDB), `thiscall`.
const REFERENCE_GET_OWNER: u32 = 0x0056_7790;
/// Virtual slot `0x21c` of a reference: a test returning `AL`.
const REFERENCE_SLOT_21C: u32 = 0x21c;
/// Virtual slot `0x33c` of the process, 13 words (`MiddleHighProcess::
/// EnterCombat` at this offset in the Xbox PDB).
const PROCESS_SLOT_33C: u32 = 0x33c;

/// Virtual slot `0xf8` of a form (`IsActorBase` in the Xbox PDB).
const FORM_IS_ACTOR_BASE_SLOT: u32 = 0xf8;
/// Virtual slot `0x48` of a form (`AddChange` in the Xbox PDB): a flag word.
const FORM_SLOT_48: u32 = 0x48;
/// Virtual slot `0x1f4` of a reference: returns a word.
const REFERENCE_SLOT_1F4: u32 = 0x1f4;
/// Virtual slot `0x228` of a new actor (`cell`).
const ACTOR_SLOT_228: u32 = 0x228;
/// `Character::Reset3D` (Xbox PDB), `thiscall`.
const CHARACTER_RESET_3D: u32 = 0x008d_3fa0;
/// The `double` 100.0 `005d9bc0` divides the percentage by.
const HUNDRED: u32 = 0x0101_7a40;

// ---- Callees, slots and globals of the commands from 005da690 -----------------

/// Virtual slot `0x218` of a reference: a test returning `AL` (the commands
/// `005da690` and `005da810` need it true on both references).
const REFERENCE_TEST_SLOT_218: u32 = 0x218;
/// Virtual slot `0x3c8` of a reference (`item, float, 1`): lowers the health
/// of an equipped item by the float.
const REFERENCE_LOWER_ITEM_HEALTH_SLOT: u32 = 0x3c8;
/// Virtual slot `0x148` of a process: the item change (equipped weapon) the
/// health commands work on, or 0.
const PROCESS_EQUIPPED_ITEM_SLOT: u32 = 0x148;
/// Virtual slot `0xfc` of a process (`reference, x, y, z`).
const PROCESS_SLOT_FC: u32 = 0xfc;

/// `thiscall` on the base form of an actor, two words (`node, reference or
/// 0`), `tesnpc.cpp`: selects the list node `node` of the list at
/// `base + 0x10c`.
const NPC_SELECT_LIST_NODE: u32 = 0x0060_b240;
/// `BSFaceGenManager::ClearBodyTexturesFromPalette` (Xbox PDB), `cdecl`
/// (`base form`).
const CLEAR_BODY_TEXTURES_FROM_PALETTE: u32 = 0x0065_70e0;

/// `ItemChange::GetItemHealth` (Xbox PDB), `thiscall` on an item change
/// (`flag`): the health in `ST0`.
const ITEM_GET_ITEM_HEALTH: u32 = 0x004b_cdb0;
/// `ItemChange::SetItemHealth` (Xbox PDB), `thiscall` on an item change
/// (`health float, container changes, extra data list, 1`).
const ITEM_SET_ITEM_HEALTH: u32 = 0x004b_d030;
/// `ItemChange::HasModEffectActive_ov2` (Xbox PDB), `thiscall` (`effect`),
/// `AL`.
const ITEM_HAS_MOD_EFFECT_ACTIVE: u32 = 0x004b_da70;
/// `TESObjectWEAP::GetFormHealth` (Xbox PDB), `thiscall` on the form
/// (`has mod effect`): its maximum health.
const WEAPON_GET_FORM_HEALTH: u32 = 0x004b_cf00;
/// `TESHealthForm::GetFormHealth` (Xbox PDB), `cdecl` (`form`): its maximum
/// health.
const HEALTH_FORM_GET_FORM_HEALTH: u32 = 0x0048_73d0;
/// `cdecl` (`a, b`, floats): `b` when `b <= a` (or unordered), else `a`.
const FLOAT_MIN: u32 = 0x0040_ebd0;

/// `TES::GetWorldSpace` (Xbox PDB), `thiscall` on the `TES` singleton.
const TES_GET_WORLD_SPACE: u32 = 0x004f_d3e0;
/// `TESWorldSpace::GetTerrainManager` (Xbox PDB), `thiscall`.
const WORLD_SPACE_GET_TERRAIN_MANAGER: u32 = 0x0058_6170;
/// `thiscall` on the terrain manager (`distant terrain system`).
const TERRAIN_MANAGER_FN_006FD060: u32 = 0x006f_d060;
/// The `TES` singleton pointer.
const TES_SINGLETON: u32 = 0x011d_ea10;

/// `Actor::FadeSkins` (Xbox PDB), `thiscall` on an actor (`node, float`).
const ACTOR_FADE_SKINS: u32 = 0x008b_d630;
/// `thiscall` on an actor (`modelloader.cpp`): the node `005db290` hands to
/// [`ACTOR_FADE_SKINS`].
const ACTOR_FN_0043FCD0: u32 = 0x0043_fcd0;
/// `thiscall` on the object at `actor + 0xac` (`bhkragdollcontroller.obj`;
/// three flags).
const RAGDOLL_FN_00C79D60: u32 = 0x00c7_9d60;
/// The float `005db290` passes to [`ACTOR_FADE_SKINS`] when any flag is set
/// (0.5 in the exe).
const FADE_SKINS_STRENGTH: u32 = 0x0101_6248;

// ---- Small helpers -------------------------------------------------------------

/// `Script::ParseParameters` with the given output addresses after the seven
/// fixed words: its `AL`.
fn parse(e: &mut Engine, a: ScriptArgs, outs: &[u32]) -> bool {
    let mut words = args![
        a.param_info,
        a.script_data,
        a.opcode_offset,
        a.this_obj,
        a.containing_obj,
        a.script_obj,
        a.event_list
    ];
    words.extend_from_slice(outs);
    e.call(PARSE_PARAMETERS, &words).bool()
}

/// [`parse`] with `N` word-sized locals (the stack slots the game passes by
/// address) initialised to `init`. `None` when the parameters do not parse,
/// otherwise the values left in the locals.
fn parse_params<const N: usize>(e: &mut Engine, a: ScriptArgs, init: [u32; N]) -> Option<[u32; N]> {
    let block = e.mem.alloc(4 * N as u32);
    let mut outs = [0u32; N];
    for (i, value) in init.iter().enumerate() {
        outs[i] = block + 4 * i as u32;
        e.mem.set_u32(outs[i], *value);
    }
    let ok = parse(e, a, &outs);
    let mut values = init;
    for (i, value) in values.iter_mut().enumerate() {
        *value = e.mem.u32(outs[i]);
    }
    e.mem.free(block);
    ok.then_some(values)
}

/// The player singleton (`[0x011dea3c]`).
fn player(e: &mut Engine) -> u32 {
    e.global::<u32>(PLAYER)
}

/// [`parse_params`] for a command that ignores the parse result: the values
/// left in the locals, whether or not the parameters parsed.
fn parse_values<const N: usize>(e: &mut Engine, a: ScriptArgs, init: [u32; N]) -> [u32; N] {
    let block = e.mem.alloc(4 * N as u32);
    let mut outs = [0u32; N];
    for (i, value) in init.iter().enumerate() {
        outs[i] = block + 4 * i as u32;
        e.mem.set_u32(outs[i], *value);
    }
    parse(e, a, &outs);
    let mut values = init;
    for (i, value) in values.iter_mut().enumerate() {
        *value = e.mem.u32(outs[i]);
    }
    e.mem.free(block);
    values
}

// Typed from 005d9810
/// A function command that makes a new actor from an actor base form
/// (parameters: base form, count default 4, encounter zone). The result
/// double starts at 0.0. With a base form that passes the virtual test `0xf8`
/// and a `thisObj`, a form of type `0x2a` is built as a `Character`
/// (`0x1c8` bytes) and one of type `0x2b` as a `Creature` (`0x1c0` bytes);
/// any other type makes nothing. The new reference gets the encounter zone
/// (when given), the count in its extra data list, the flags `0x40000000`
/// (virtual slot `0x48`), the parent cell of `thisObj` (slot `0x228`) and the
/// base form (`SetObjectReference`); the actor base data of `form + 0x30` is
/// applied when its test holds. It is then placed through the data handler
/// (`004698a0`) using `thisObj`'s parent cell (dropped when bit 0 of its flag
/// byte is clear), world space and virtual slot `0x1f4`, and its numeric form
/// id goes to the result double. Returns the parse result. The
/// exception-unwinding frame is not translated.
pub fn fn_005d9810(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    let Some([form, count, zone]) = parse_params(e, a, [0, 4, 0]) else {
        return false;
    };
    if form == 0 || !e.vcall(form, FORM_IS_ACTOR_BASE_SLOT, &args![]).bool() || a.this_obj.is_null()
    {
        return true;
    }
    let this_obj = a.this_obj.addr();
    let form_type = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )
    .into_ret()
    .u32();
    let (size, construct) = match form_type {
        0x2a => (0x1c8u32, CHARACTER_CONSTRUCT),
        0x2b => (0x1c0u32, CREATURE_CONSTRUCT),
        _ => return true,
    };
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .into_ret()
    .u32();
    let made = if block == 0 {
        0
    } else {
        e.call(construct, &args![block]).u32()
    };
    if made == 0 {
        return true;
    }
    if zone != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7dd0,
            crate::cell_refs::refr_ownership::set_encounter_zone(
                e,
                crate::word_as(made),
                crate::word_as(zone)
            )
        );
    }
    let list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(made))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_1540,
        crate::extra_data::followers::set_lev_crea_modifier(
            e,
            crate::word_as(list),
            crate::word_as(count)
        )
    );
    e.vcall(made, FORM_SLOT_48, &args![0x4000_0000u32]);
    let parent_cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this_obj))
    )
    .into_ret()
    .u32();
    e.vcall(made, ACTOR_SLOT_228, &args![parent_cell]);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5690,
        crate::cell_refs::operations::tes_object_refr_set_object_reference(
            e,
            crate::word_as(made),
            crate::word_as(form)
        )
    );
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_cdb0,
        crate::forms::actor_base_data::has_actor_template_again(e, crate::word_as(form + 0x30))
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::forms::FAMILY,
            0x0047_ce10,
            crate::forms::actor_base_data::apply_template(
                e,
                crate::word_as(form + 0x30),
                crate::word_as(made)
            )
        );
    }
    let mut cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this_obj))
    )
    .into_ret()
    .u32();
    if cell != 0
        && !typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
        )
        .into_ret()
        .bool()
    {
        cell = 0;
    }
    let world_space = typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(this_obj)
        )
    )
    .into_ret()
    .u32();
    let field = typed_call!(
        crate::extra_data::FAMILY,
        0x0043_0830,
        crate::extra_data::objects::angles_of(e, crate::word_as(this_obj))
    )
    .into_ret()
    .u32();
    let word = e.vcall(this_obj, REFERENCE_SLOT_1F4, &args![]).u32();
    let saved = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, made));
    let data_handler = e.global::<u32>(LIST_OWNER);
    typed_call!(
        crate::forms::FAMILY,
        0x0046_98a0,
        crate::forms::plugin_loading::place_reference_in_world(
            e,
            crate::word_as(data_handler),
            crate::word_as(saved),
            crate::word_as(word),
            crate::word_as(field),
            crate::word_as(cell),
            crate::word_as(world_space),
            crate::word_as(made),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0046_a010,
        crate::forms::methods::tesdatahandler_clear_offset(
            e,
            crate::word_as(made),
            crate::word_as(0u32)
        )
    );
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, made));
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), id);
        typed_call!(
            crate::scripts::FAMILY,
            0x005a_cc70,
            crate::scripts::tesscript::script_put_numeric_id_in_double(
                e,
                crate::word_as(cell),
                crate::word_as(a.result)
            )
        );
    });
    true
}

// Typed from 005d9b20
/// Parses two integers. When the signed word that `0043d4d0` returns the
/// address of for the object at `011c3ea4` is above 1, sends the task queue
/// the message `0x11df` with `thisObj` and the two integers; otherwise runs
/// [`fn_005d9bc0`] with them directly. Returns the parse result.
pub fn fn_005d9b20(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([first, second]) = parse_params(e, a, [0, 0]) else {
        return false;
    };
    let mode = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(GAME_MODE_OBJECT))
    )
    .into_ret()
    .u32();
    if (e.mem.u32(mode) as i32) > 1 {
        let queue = typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        )
        .into_ret()
        .u32();
        e.call(
            TASK_QUEUE_SEND,
            &args![queue, TASK_MESSAGE_11DF, a.this_obj, first, second],
        );
    } else {
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_9bc0,
            crate::scripts::quest_commands::blend_face(
                e,
                crate::word_as(a.this_obj),
                crate::word_as(first),
                crate::word_as(second)
            )
        );
    }
    true
}

/// The tail the alarm paths of `005da2a0` share: `Actor::AttackAlarm` on
/// `alarmed`, then the 13-word virtual call (slot `0x33c`) of the process of
/// `process_owner` with `target` and the player.
fn raise_alarm(e: &mut Engine, alarmed: u32, process_owner: u32, target: u32) {
    let player = player(e);
    typed_call!(
        crate::ai::FAMILY,
        0x008c_0460,
        crate::ai::actor_p7::attack_alarm(
            e,
            crate::word_as(alarmed),
            crate::word_as(player),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
    let process = typed_call!(
        leaf::FAMILY,
        0x008d_8520,
        leaf::word_at_68(e, process_owner)
    );
    e.vcall(
        process,
        PROCESS_SLOT_33C,
        &args![target, player, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
    );
}

// Typed from 005da2a0
/// A command run on an actor (`thisObj`, virtual test `0x100`; the parse
/// result is ignored): parses an actor and an id. Without either, `thisObj`
/// raises the alarm against the player. Otherwise an actor that is not the
/// player and has a process raises it; failing that, the id is looked up in
/// the process lists: a found reference that fails the virtual test `0x21c`
/// raises it, one that passes it hands it to the owner's actor (found by the
/// owner's form type 8 through the id lookup, else `GetActorRefInHigh`).
/// Always succeeds.
pub fn fn_005da2a0(e: &mut Engine, a: ScriptArgs) -> bool {
    let [target, id] = parse_values(e, a, [0, 0]);
    let this_obj = a.this_obj.addr();
    if !e.vcall(this_obj, REFERENCE_TEST_SLOT, &args![]).bool() {
        return true;
    }
    let player = player(e);
    if target == 0 && id == 0 {
        raise_alarm(e, this_obj, this_obj, this_obj);
        return true;
    }
    if target != 0
        && target != player
        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target)) != 0
    {
        raise_alarm(e, target, target, target);
        return true;
    }
    if id != 0 {
        let found = typed_call!(
            crate::ai::FAMILY,
            0x0097_0b30,
            crate::ai::process_lists::pick_actor_in_faction(
                e,
                crate::word_as(PROCESS_LISTS),
                crate::word_as(id),
                crate::word_as(1u32),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u32();
        if found != 0 {
            if !e.vcall(found, REFERENCE_SLOT_21C, &args![]).bool() {
                raise_alarm(e, found, found, found);
            } else if typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_7790,
                crate::cell_refs::refr_ownership::owner(e, crate::word_as(found))
            )
            .into_ret()
            .u32()
                != 0
            {
                let owner = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7790,
                    crate::cell_refs::refr_ownership::owner(e, crate::word_as(found))
                )
                .into_ret()
                .u32();
                let owner_actor = if typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_1170,
                    crate::dispatch::form_words::byte_at_4(e, crate::word_as(owner))
                )
                .into_ret()
                .u32()
                    == 8
                {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0097_0b30,
                        crate::ai::process_lists::pick_actor_in_faction(
                            e,
                            crate::word_as(PROCESS_LISTS),
                            crate::word_as(owner),
                            crate::word_as(0u32),
                            crate::word_as(1u32)
                        )
                    )
                    .into_ret()
                    .u32()
                } else {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0097_0a20,
                        crate::ai::process_lists::get_actor_ref_in_high(
                            e,
                            crate::word_as(PROCESS_LISTS),
                            crate::word_as(owner),
                            crate::word_as(0u32)
                        )
                    )
                    .into_ret()
                    .u32()
                };
                if owner_actor != 0 {
                    raise_alarm(e, owner_actor, found, found);
                }
            }
        }
    }
    true
}

// Typed from 005da540
/// Closes the console (`Interface::CloseConsole`) and queues the creation of
/// menu 9 for the player: `QueueMenuCreate(9, player, 0, 0, 1, 0)`. Always
/// succeeds; none of the eight words is read.
pub fn fn_005da540(e: &mut Engine, _unused_args: ScriptArgs) -> bool {
    e.call(CLOSE_CONSOLE, &args![]);
    let player = player(e);
    e.call(
        QUEUE_MENU_CREATE,
        &args![9u32, player, 0u32, 0u32, 1u32, 0u32],
    );
    true
}

// Typed from 005da630
/// `Script::ShowTutorialMenu` (Xbox PDB): when `005d4a40` holds (it always
/// returns 1), parses an integer (the parse result is ignored; the local
/// keeps 0 when it fails) and creates the tutorial menu for it
/// (`TutorialMenu::Create(value, 0)`). Always succeeds.
pub fn script_show_tutorial_menu(e: &mut Engine, a: ScriptArgs) -> bool {
    if typed_call!(
        crate::scripts::FAMILY,
        0x005d_4a40,
        crate::scripts::commands::fn_005d4a40(e)
    )
    .into_ret()
    .bool()
    {
        let [value] = parse_values(e, a, [0]);
        typed_call!(
            crate::interface::FAMILY,
            0x007e_8890,
            crate::interface::tutorialmenu::tutorial_menu_create(
                e,
                crate::word_as(value),
                crate::word_as(0u32)
            )
        );
    }
    true
}

// Typed from 005da690
/// Parses a signed integer (default 0) and moves a selection along the chain
/// of an actor's base form. With a non-zero count and a `thisObj` whose
/// virtual test `0x218` holds, the chain starts at the node `00726070` gives
/// for `base + 0x10c` (`base` being the word `007af430` gives for `thisObj`):
/// a negative count follows [`fn_005da7d0`] links (adding one per step), a
/// positive count follows [`fn_005da7f0`] links (subtracting one per step),
/// and a missing link ends the walk. When the walk ended elsewhere than the
/// start, `0060b240(base; node, thisObj or 0)` selects that node (the
/// reference is passed only if the virtual test `0x100` holds) and
/// `Character::Reset3D(thisObj)` runs. Succeeds once the parameters parse.
pub fn fn_005da690(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([count]) = parse_params(e, a, [0]) else {
        return false;
    };
    let mut remaining = count as i32;
    let this_obj = a.this_obj.addr();
    if remaining != 0
        && this_obj != 0
        && e.vcall(this_obj, REFERENCE_TEST_SLOT_218, &args![]).bool()
    {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this_obj));
        let start = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, base + 0x10c));
        let mut node = start;
        while remaining != 0 {
            if remaining < 0 {
                let link = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_a7d0,
                    crate::scripts::fields::tesscriptfunctions_read_u32_at_508(
                        e,
                        crate::word_as(Ptr::<()>::new(node))
                    )
                )
                .into_ret()
                .u32();
                if link == 0 {
                    remaining = 0;
                } else {
                    node = link;
                    remaining += 1;
                }
            } else {
                let link = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_a7f0,
                    crate::scripts::fields::tesscriptfunctions_read_u32_at_504(
                        e,
                        crate::word_as(Ptr::<()>::new(node))
                    )
                )
                .into_ret()
                .u32();
                if link == 0 {
                    remaining = 0;
                } else {
                    node = link;
                    remaining -= 1;
                }
            }
        }
        if node != start {
            let reference = if e.vcall(this_obj, REFERENCE_TEST_SLOT, &args![]).bool() {
                this_obj
            } else {
                0
            };
            typed_call!(
                crate::forms::FAMILY,
                0x0060_b240,
                crate::forms::entry_conditions::tes_race_form_update_set_word_at_4(
                    e,
                    crate::word_as(base),
                    crate::word_as(node),
                    crate::word_as(reference)
                )
            );
            typed_call!(
                crate::ai::FAMILY,
                0x008d_3fa0,
                crate::ai::character::reset_3d(e, crate::word_as(this_obj))
            );
        }
    }
    true
}

// Typed from 005da810
/// Parses a reference (default 0) and copies its selection position onto
/// `thisObj`'s. Both references need a non-zero value and a true virtual
/// test `0x218` (tested in that order), and the chain starts of their base
/// forms (`00726070(base + 0x10c)`) must differ. Then the number of links
/// `thisObj`'s start has through [`fn_005da7d0`] is counted, the source's
/// start is walked to the end of the same links and back by that many
/// [`fn_005da7f0`] links (fewer if the chain ends), the face-gen body
/// textures of `thisObj`'s base are cleared
/// (`BSFaceGenManager::ClearBodyTexturesFromPalette`), the node reached is
/// selected for `thisObj`'s base (`0060b240(base; node, 0)`) and
/// `Character::Reset3D(thisObj)` runs. Succeeds once the parameters parse.
pub fn fn_005da810(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([source]) = parse_params(e, a, [0]) else {
        return false;
    };
    let this_obj = a.this_obj.addr();
    if source != 0
        && e.vcall(source, REFERENCE_TEST_SLOT_218, &args![]).bool()
        && this_obj != 0
        && e.vcall(this_obj, REFERENCE_TEST_SLOT_218, &args![]).bool()
    {
        let target_base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this_obj));
        let source_base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, source));
        let target_start = typed_call!(
            leaf::FAMILY,
            0x0072_6070,
            leaf::word_at_4(e, target_base + 0x10c)
        );
        let source_start = typed_call!(
            leaf::FAMILY,
            0x0072_6070,
            leaf::word_at_4(e, source_base + 0x10c)
        );
        if source_start != target_start {
            let mut steps = 0u32;
            let mut target_node = target_start;
            loop {
                let link = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_a7d0,
                    crate::scripts::fields::tesscriptfunctions_read_u32_at_508(
                        e,
                        crate::word_as(Ptr::<()>::new(target_node))
                    )
                )
                .into_ret()
                .u32();
                if link == 0 {
                    break;
                }
                target_node = link;
                steps += 1;
            }
            let mut source_node = source_start;
            loop {
                let link = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_a7d0,
                    crate::scripts::fields::tesscriptfunctions_read_u32_at_508(
                        e,
                        crate::word_as(Ptr::<()>::new(source_node))
                    )
                )
                .into_ret()
                .u32();
                if link == 0 {
                    break;
                }
                source_node = link;
            }
            loop {
                let link = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_a7f0,
                    crate::scripts::fields::tesscriptfunctions_read_u32_at_504(
                        e,
                        crate::word_as(Ptr::<()>::new(source_node))
                    )
                )
                .into_ret()
                .u32();
                if link == 0 || steps == 0 {
                    break;
                }
                source_node = link;
                steps -= 1;
            }
            typed_call!(
                crate::facegen::FAMILY,
                0x0065_70e0,
                crate::facegen::model_files::clear_body_textures(e, crate::word_as(target_base))
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0060_b240,
                crate::forms::entry_conditions::tes_race_form_update_set_word_at_4(
                    e,
                    crate::word_as(target_base),
                    crate::word_as(source_node),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                crate::ai::FAMILY,
                0x008d_3fa0,
                crate::ai::character::reset_3d(e, crate::word_as(this_obj))
            );
        }
    }
    true
}

// Typed from 005dab90
/// Parses a reference and an integer (both default 0). With a reference,
/// [`fn_005dac10`] sets or clears its bit 0 of the byte at `+0x1e`
/// (`integer == 0` sets it) and its virtual slot `0x48` is called with 2.
/// Succeeds once the parameters parse.
pub fn fn_005dab90(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([reference, flag]) = parse_params(e, a, [0, 0]) else {
        return false;
    };
    if reference != 0 {
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_ac10,
            crate::scripts::methods::tesscriptfunctions_set_offset_6(
                e,
                crate::word_as(Ptr::<()>::new(reference)),
                crate::word_as((flag == 0) as u8)
            )
        );
        e.vcall(reference, FORM_SLOT_48, &args![2u32]);
    }
    true
}

// Typed from 005dac80
/// Without a `thisObj` it succeeds at once, without parsing. Otherwise it
/// parses a reference, an integer (both default 0) and an integer (default
/// 3). When the reference passes the virtual test `0x100` and has a process
/// (`GetSavedAcquireObject`), `thisObj`'s virtual slot `0x1f4` is called with
/// `(second integer, third integer, thisObj)`; it returns a pointer to three
/// words, which the process's virtual slot `0xfc` receives after the
/// reference: `(reference, word 0, word 1, word 2)`. Succeeds once the
/// parameters parse.
pub fn fn_005dac80(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return true;
    }
    let Some([reference, first, second]) = parse_params(e, a, [0, 0, 3]) else {
        return false;
    };
    if reference != 0
        && e.vcall(reference, REFERENCE_TEST_SLOT, &args![]).bool()
        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, reference)) != 0
    {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, reference));
        let point = e
            .vcall(a.this_obj.addr(), REFERENCE_SLOT_1F4, &args![])
            .u32();
        let words = [e.mem.u32(point), e.mem.u32(point + 4), e.mem.u32(point + 8)];
        e.vcall(
            process,
            PROCESS_SLOT_FC,
            // 005dad1d: the three words pushed before slot 0x1f4 (no stack words)
            // are the last three of slot 0xfc (RET 0x1c).
            &args![reference, words[0], words[1], words[2], first, second, a.this_obj],
        );
    }
    true
}

// Typed from 005dad70
/// Sets the byte at `player + 0xdf2` to 1 ([`fn_005dadd0`]), then, when the
/// `TES` singleton has a world space with a terrain manager, calls
/// `006fd060` on the terrain manager. Always succeeds; none of the eight
/// words is read.
pub fn fn_005dad70(e: &mut Engine, _unused_args: ScriptArgs) -> bool {
    let player = player(e);
    typed_call!(
        crate::scripts::FAMILY,
        0x005d_add0,
        crate::scripts::fields::tesscriptfunctions_write_u8_at_df2(
            e,
            crate::word_as(Ptr::<()>::new(player)),
            crate::word_as(1u8)
        )
    );
    let tes = e.global::<u32>(TES_SINGLETON);
    if typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(tes))
    )
    .into_ret()
    .u32()
        != 0
    {
        let world = typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(tes))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::game_update::FAMILY,
            0x0058_6170,
            crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world))
        )
        .into_ret()
        .u32()
            != 0
        {
            let world = typed_call!(
                crate::multibound::FAMILY,
                0x004f_d3e0,
                crate::multibound::getters::world_space(e, crate::word_as(tes))
            )
            .into_ret()
            .u32();
            let terrain = typed_call!(
                crate::game_update::FAMILY,
                0x0058_6170,
                crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_d060,
                crate::distant_terrain::runs::visit_root_payloads(e, crate::word_as(terrain))
            );
        }
    }
    true
}

/// The item change (the equipped weapon) of `thisObj` that the two health
/// commands work on: `thisObj` must exist and pass the virtual test `0x100`,
/// have a process (`GetSavedAcquireObject`, asked twice) whose virtual slot
/// `0x148` returns a non-zero item change.
fn equipped_item(e: &mut Engine, this_obj: u32) -> Option<u32> {
    if this_obj == 0
        || !e.vcall(this_obj, REFERENCE_TEST_SLOT, &args![]).bool()
        || typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this_obj)) == 0
    {
        return None;
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this_obj));
    let item = e.vcall(process, PROCESS_EQUIPPED_ITEM_SLOT, &args![]).u32();
    (item != 0).then_some(item)
}

/// Brings the health of `item` to `target`. Compared with its current
/// health (`GetItemHealth(0)`): a difference that is not positive is taken
/// off through `thisObj`'s virtual slot `0x3c8` (`item, -difference, 1`).
/// A positive one raises the health with `SetItemHealth(item, health,
/// container changes of thisObj's extra data list, first extra data list of
/// the item, 1)`, where `health` is `target`, or the smaller of `target` and
/// `ceiling` (`0040ebd0`, which gives its second argument when that is not
/// greater than the first).
fn change_item_health(e: &mut Engine, this_obj: u32, item: u32, target: f32, ceiling: Option<f32>) {
    let current = typed_call!(
        crate::forms::FAMILY,
        0x004b_cdb0,
        crate::forms::component_queries::item_change_get_item_health(
            e,
            crate::word_as(item),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .f32();
    let difference = (target as f64 - current as f64) as f32;
    if difference > 0.0 {
        let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
        let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let first_extra_list = e.mem.u32(data);
        let extra_list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(this_obj)
            )
        )
        .into_ret()
        .u32();
        let changes = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8520,
            crate::extra_data::access::container_changes(e, crate::word_as(extra_list))
        )
        .into_ret()
        .u32();
        let health = match ceiling {
            Some(ceiling) => typed_call!(
                crate::draw_f::FAMILY,
                0x0040_ebd0,
                crate::draw_f::helpers::float_min(
                    e,
                    crate::word_as(target),
                    crate::word_as(ceiling)
                )
            )
            .into_ret()
            .f32(),
            None => target,
        };
        typed_call!(
            crate::forms::FAMILY,
            0x004b_d030,
            crate::forms::inventory_stacks::item_change_set_item_health(
                e,
                crate::word_as(item),
                crate::word_as(health),
                crate::word_as(changes),
                crate::word_as(first_extra_list),
                crate::word_as(1u32)
            )
        );
    } else {
        e.vcall(
            this_obj,
            REFERENCE_LOWER_ITEM_HEALTH_SLOT,
            &args![item, -difference, 1u32],
        );
    }
}

// Typed from 005dae10
/// Parses a float (default 1.0), a percentage. For the equipped item
/// ([`equipped_item`]) the target health is the item form's maximum health
/// (`TESObjectWEAP::GetFormHealth(form; has mod effect 10)`) times the
/// percentage divided by 100; [`change_item_health`] brings the item to it,
/// a raise being limited to the maximum minus 1. Succeeds once the
/// parameters parse.
pub fn fn_005dae10(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([percent]) = parse_params(e, a, [1.0f32.to_bits()]) else {
        return false;
    };
    let this_obj = a.this_obj.addr();
    if let Some(item) = equipped_item(e, this_obj) {
        let hundred = e.global::<f64>(HUNDRED);
        let fraction = (f32::from_bits(percent) as f64 / hundred) as f32;
        let mod_active = e.call(ITEM_HAS_MOD_EFFECT_ACTIVE, &args![item, 10u32]).u8();
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
        let maximum = typed_call!(
            crate::forms::FAMILY,
            0x004b_cf00,
            crate::forms::inventory_updates::tes_object_weap_get_form_health(
                e,
                crate::word_as(form),
                crate::word_as(mod_active as u32)
            )
        )
        .into_ret()
        .i32() as f32;
        let target = (maximum as f64 * fraction as f64) as f32;
        let ceiling = (maximum as f64 - 1.0) as f32;
        change_item_health(e, this_obj, item, target, Some(ceiling));
    }
    true
}

// Typed from 005daf90
/// Parses a float (default 1.0), a percentage change. For the equipped item
/// ([`equipped_item`]) the new fraction is (`GetItemHealth(1)` + percentage)
/// / 100, at least 0; the target health is the maximum health of the item's
/// form (`TESHealthForm::GetFormHealth`, unsigned) times the fraction, and
/// [`change_item_health`] brings the item to it (no limit on a raise).
/// Succeeds once the parameters parse.
pub fn fn_005daf90(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([percent]) = parse_params(e, a, [1.0f32.to_bits()]) else {
        return false;
    };
    let this_obj = a.this_obj.addr();
    if let Some(item) = equipped_item(e, this_obj) {
        let current = typed_call!(
            crate::forms::FAMILY,
            0x004b_cdb0,
            crate::forms::component_queries::item_change_get_item_health(
                e,
                crate::word_as(item),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .f32();
        let total = (current as f64 + f32::from_bits(percent) as f64) as f32;
        let hundred = e.global::<f64>(HUNDRED);
        let mut fraction = (total as f64 / hundred) as f32;
        if fraction < 0.0 {
            fraction = 0.0;
        }
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
        let maximum = typed_call!(
            crate::forms::FAMILY,
            0x0048_73d0,
            crate::forms::methods::tes_health_form_get_form_health(e, crate::word_as(form))
        )
        .into_ret()
        .u32() as f32;
        let target = (maximum as f64 * fraction as f64) as f32;
        change_item_health(e, this_obj, item, target, None);
    }
    true
}

// Typed from 005db270
/// Clears the word at `011dcfa8` ([`fn_005db280`]) and succeeds; none of
/// the eight words is read.
pub fn fn_005db270(e: &mut Engine, _unused_args: ScriptArgs) -> bool {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_b280,
        crate::scripts::fields::tesscriptfunctions_write_word_at_11dcfa8_2(e)
    );
    true
}

// Typed from 005db290
/// `Script::DrawSkeleton` (Xbox PDB): parses three integers (default 0). A
/// `thisObj` that casts to an actor (`TESObjectREFR` to `Actor`) with a
/// non-zero word at `+0xac` has its skins faded
/// (`Actor::FadeSkins(node from 0043fcd0, strength)`, strength 0.5 (the float
/// at `01016248`) when any integer is non-zero, else 1.0), then
/// `00c79d60(word at +0xac; first != 0, second != 0, third != 0)` is called.
/// Succeeds once the parameters parse.
pub fn script_draw_skeleton(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([first, second, third]) = parse_params(e, a, [0, 0, 0]) else {
        return false;
    };
    if !a.this_obj.is_null() {
        let actor = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(a.this_obj),
                crate::word_as(0u32),
                crate::word_as(RTTI_TES_OBJECT_REFR),
                crate::word_as(RTTI_ACTOR),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        let flags = [first != 0, second != 0, third != 0];
        if actor != 0 && e.mem.u32(actor + 0xac) != 0 {
            let node = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_fcd0,
                crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
            )
            .addr();
            let strength = if flags.iter().any(|flag| *flag) {
                e.global::<f32>(FADE_SKINS_STRENGTH)
            } else {
                1.0f32
            };
            typed_call!(
                crate::ai::FAMILY,
                0x008b_d630,
                crate::ai::actor_p6b::fade_skins(
                    e,
                    crate::word_as(actor),
                    crate::word_as(node),
                    crate::word_as(strength)
                )
            );
            let ragdoll = e.mem.u32(actor + 0xac);
            typed_call!(
                crate::havok::FAMILY,
                0x00c7_9d60,
                crate::havok::ragdoll_motion::notify_flags(
                    e,
                    crate::word_as(ragdoll),
                    crate::word_as(flags[0] as u32),
                    crate::word_as(flags[1] as u32),
                    crate::word_as(flags[2] as u32)
                )
            );
        }
    }
    true
}

// Typed from 005db490
/// When the Pipboy exists (`Interface::GetPipboy`), sets its byte at
/// `+0x16c` to 1 ([`fn_005db4c0`]). Always succeeds; none of the eight
/// words is read.
pub fn fn_005db490(e: &mut Engine, _unused_args: ScriptArgs) -> bool {
    let pipboy = e.call(INTERFACE_GET_PIPBOY, &args![]).u32();
    if pipboy != 0 {
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_b4c0,
            crate::scripts::fields::tesscriptfunctions_write_u8_at_16c(
                e,
                crate::word_as(Ptr::<()>::new(pipboy)),
                crate::word_as(1u8)
            )
        );
    }
    true
}

// Typed from 005db6c0
/// Stores 1 in the byte at `011f5af1` ([`fn_005db6e0`]), closes the console
/// (`Interface::CloseConsole`) and succeeds; none of the eight words is
/// read.
pub fn fn_005db6c0(e: &mut Engine, _unused_args: ScriptArgs) -> bool {
    typed_call!(
        crate::scripts::FAMILY,
        0x005d_b6e0,
        crate::scripts::fields::tesscriptfunctions_write_byte_at_11f5af1(e, crate::word_as(1u8))
    );
    e.call(CLOSE_CONSOLE, &args![]);
    true
}

impl Arg for ScriptArgs {
    const WORDS: usize = 8;
    fn take(words: &[u32], i: &mut usize) -> Self {
        ScriptArgs {
            param_info: u32::take(words, i),
            script_data: u32::take(words, i),
            this_obj: Ptr::take(words, i),
            containing_obj: Ptr::take(words, i),
            script_obj: Ptr::take(words, i),
            event_list: u32::take(words, i),
            result: Ptr::take(words, i),
            opcode_offset: u32::take(words, i),
        }
    }
    fn put(self, out: &mut Vec<u32>) {
        self.param_info.put(out);
        self.script_data.put(out);
        self.this_obj.put(out);
        self.containing_obj.put(out);
        self.script_obj.put(out);
        self.event_list.put(out);
        self.result.put(out);
        self.opcode_offset.put(out);
    }
}

impl ScriptArgs {
    /// `Script::ParseParameters` (`005accb0`) with the given output addresses
    /// after the seven fixed words: its `AL`.
    pub(crate) fn parse(self, e: &mut Engine, outs: &[u32]) -> bool {
        let mut words = args![
            self.param_info,
            self.script_data,
            self.opcode_offset,
            self.this_obj,
            self.containing_obj,
            self.script_obj,
            self.event_list
        ];
        words.extend_from_slice(outs);
        e.call(PARSE_PARAMETERS, &words).bool()
    }

    /// [`ScriptArgs::parse`] with `N` word-sized locals (the stack slots the
    /// game passes by address) initialised to `init`. `None` when the
    /// parameters do not parse, otherwise the values left in the locals.
    pub(crate) fn parse_into<const N: usize>(
        self,
        e: &mut Engine,
        init: [u32; N],
    ) -> Option<[u32; N]> {
        let block = e.mem.alloc(4 * N as u32);
        let mut outs = [0u32; N];
        for (i, value) in init.iter().enumerate() {
            outs[i] = block + 4 * i as u32;
            e.mem.set_u32(outs[i], *value);
        }
        let ok = self.parse(e, &outs);
        let mut values = init;
        for (i, value) in values.iter_mut().enumerate() {
            *value = e.mem.u32(outs[i]);
        }
        e.mem.free(block);
        ok.then_some(values)
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005d_9810, fn_005d9810(ScriptArgs) -> bool),
        entry!(0x005d_9b20, fn_005d9b20(ScriptArgs) -> bool),
        entry!(0x005d_a2a0, fn_005da2a0(ScriptArgs) -> bool),
        entry!(0x005d_a540, fn_005da540(ScriptArgs) -> bool),
        entry!(0x005d_a630, script_show_tutorial_menu(ScriptArgs) -> bool),
        entry!(0x005d_a690, fn_005da690(ScriptArgs) -> bool),
        entry!(0x005d_a810, fn_005da810(ScriptArgs) -> bool),
        entry!(0x005d_ab90, fn_005dab90(ScriptArgs) -> bool),
        entry!(0x005d_ac80, fn_005dac80(ScriptArgs) -> bool),
        entry!(0x005d_ad70, fn_005dad70(ScriptArgs) -> bool),
        entry!(0x005d_ae10, fn_005dae10(ScriptArgs) -> bool),
        entry!(0x005d_af90, fn_005daf90(ScriptArgs) -> bool),
        entry!(0x005d_b270, fn_005db270(ScriptArgs) -> bool),
        entry!(0x005d_b290, script_draw_skeleton(ScriptArgs) -> bool),
        entry!(0x005d_b490, fn_005db490(ScriptArgs) -> bool),
        entry!(0x005d_b6c0, fn_005db6c0(ScriptArgs) -> bool),
    ]
}
