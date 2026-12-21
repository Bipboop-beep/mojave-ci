use engine_core::prelude::*;
use engine_core::x87::x87_step;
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

/// Form type byte (`this + 4`, `movzx`).
pub(crate) const FORM_TYPE: u32 = 0x0040_1170;

// ---- Globals ---------------------------------------------------------------

/// The `PlayerCharacter` singleton pointer.
pub(crate) const PLAYER: u32 = 0x011d_ea3c;

pub(crate) fn form_type(e: &mut Engine, form: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )
    .into_ret()
    .u32()
}

pub(crate) fn player(e: &Engine) -> u32 {
    e.global::<u32>(PLAYER)
}
/// The console print: format address first, then the arguments (`cdecl`);
/// a `double` argument takes two words.
const CONSOLE_PRINT: u32 = 0x0070_3c00;
/// `__RTDynamicCast` (`object, 0, source type, target type, 0`).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// RTTI type descriptor of `TESObjectREFR` (`.?AVTESObjectREFR@@`).
const RTTI_TES_OBJECT_REFR: u32 = 0x0118_41cc;
/// RTTI type descriptor of `Actor` (`.?AVActor@@`).
const RTTI_ACTOR: u32 = 0x0118_46d4;
/// `_ftol2_sse`: the `double` in `ST0` (a leading `f64` argument) truncated
/// into `EAX`.
const FTOL: u32 = 0x00ec_62c0;
/// `sscanf` (`text, format, ...`).
const SSCANF: u32 = 0x00ec_a4a6;
/// `strlen` through the game's wrapper (`text`).
const STRLEN: u32 = 0x0044_a670;
/// `strcpy_s(destination, size, source)`.
const STRING_COPY: u32 = 0x0040_6d30;
/// `BSstristr(haystack, needle)` (Xbox PDB): case-insensitive search,
/// non-zero when found.
const STRISTR: u32 = 0x004b_75a0;
/// `MemoryManager` deallocation, `cdecl(block)`.
const MEMORY_FREE: u32 = 0x0040_1030;
/// `MemoryManager` allocation, `cdecl(size) -> block`.
const MEMORY_ALLOC: u32 = 0x0040_1000;
/// `BSStringT` constructor (an 8-byte object).
const BS_STRING_CONSTRUCT: u32 = 0x0040_37b0;
/// `BSStringT` destructor.
const BS_STRING_DESTRUCT: u32 = 0x0040_37d0;
/// `BSStringT` format (`string, format, ...`).
const BS_STRING_FORMAT: u32 = 0x0040_6f60;
/// Constructor of the 12-byte object the speak-sound call fills in (it
/// stores `-1`, `0`, `0`).
const SPEAK_RESULT_CONSTRUCT: u32 = 0x0041_a250;
/// Its (empty) destructor.
const SPEAK_RESULT_DESTRUCT: u32 = 0x0048_3710;
/// `MobileObject::GetCurrentProcessType` (Xbox PDB), `thiscall` on the
/// actor.
const CURRENT_PROCESS_TYPE: u32 = 0x0093_1850;
/// `thiscall` on a setting object: the address of its value (`this + 4`, or
/// a static zero for a null `this`).
const SETTING_VALUE_ADDRESS: u32 = 0x0043_d4d0;
/// `ActorValue::GetActorValueScriptName` (Xbox PDB), `cdecl(actor value)`.
const ACTOR_VALUE_SCRIPT_NAME: u32 = 0x0066_eac0;
/// `cdecl(actor value, mask)`: whether the actor value's table entry has a
/// flag of `mask` set (`table[value]->flags & mask`).
const ACTOR_VALUE_HAS_FLAG: u32 = 0x0040_6d70;
/// `cdecl(owner, actor value, float*)` (`fallout shared/actorvalue.cpp`):
/// the derived value; `AL` says whether there is one.
const ACTOR_VALUE_DERIVED: u32 = 0x0066_ed60;
/// `thiscall` on a reference: its name (`fallout shared/tesobjectrefr.cpp`).
const OBJECT_NAME: u32 = 0x0055_d520;
/// `thiscall` on an actor: the object whose `+0x100` part is the actor's
/// base-value `ActorValueOwner` (`extradatalist.cpp`).
const REFERENCE_BASE_OWNER: u32 = 0x0041_81e0;
/// `thiscall` on an actor: whether its values are auto-calculated
/// (`fallout/ai/actor.cpp`).
const ACTOR_IS_AUTO_CALCULATED: u32 = 0x0087_f4e0;

// Navigation mesh drawing.
/// Getter of the `NavMeshRender` singleton (loads global `011d6e2c`).
const NAV_MESH_RENDER: u32 = 0x0055_2ba0;
/// `thiscall` on the render object: byte at `+0x210`, "drawing".
const NAV_MESH_RENDER_IS_DRAWING: u32 = 0x0055_2bb0;
/// `NavMeshRender::SetDraw` (Xbox PDB), `thiscall(bool)`.
const NAV_MESH_RENDER_SET_DRAW: u32 = 0x006a_36e0;
/// `NavMeshRender::SetTransparentOverLayMode` (Xbox PDB), `thiscall(bool)`.
const NAV_MESH_RENDER_SET_TRANSPARENT: u32 = 0x006a_5ee0;
/// `NavMeshRender::AddDrawOnlyNavMeshes` (Xbox PDB), `thiscall(cell, 0)`.
const NAV_MESH_RENDER_ADD_CELL: u32 = 0x006a_37a0;
/// `TES::GetCurrentCell` (Xbox PDB), `thiscall` on the `TES` singleton.
const GET_CURRENT_CELL: u32 = 0x0045_7070;
/// `thiscall` on a cell: whether it is an interior (bit 0 of `+0x24`).
const CELL_IS_INTERIOR: u32 = 0x0042_5fd0;
/// `TESObjectCELL::GetDataX` (Xbox PDB).
const CELL_GET_DATA_X: u32 = 0x0054_4c30;
/// `TESObjectCELL::GetDataY` (Xbox PDB).
const CELL_GET_DATA_Y: u32 = 0x0054_4c60;
/// `TESObjectCELL::GetWorldSpace` (Xbox PDB), no argument.
const CELL_GET_WORLD_SPACE: u32 = 0x0054_ddd0;
/// `TESWorldSpace::GetCellFromCellCoord` (Xbox PDB), `thiscall(x, y)`.
const WORLD_SPACE_GET_CELL: u32 = 0x0058_75a0;
/// `TESWorldSpace::LoadCell` (Xbox PDB), `thiscall(x, y)`.
const WORLD_SPACE_LOAD_CELL: u32 = 0x0058_5b30;
/// `TESDataHandler::NewCell` (Xbox PDB), `thiscall(0, x, y, world space)`.
const DATA_HANDLER_NEW_CELL: u32 = 0x0046_1330;
/// `TES::GetWorldSpace` (Xbox PDB), `thiscall` on the `TES` singleton.
const TES_GET_WORLD_SPACE: u32 = 0x004f_d3e0;
/// `this + 0x10` of the data handler: the world space list.
const DATA_HANDLER_WORLD_SPACES: u32 = 0x0046_0140;
/// `ExteriorCellLoader::CancelAllCellLoads` (Xbox PDB), `thiscall`.
const CANCEL_ALL_CELL_LOADS: u32 = 0x0052_8540;
/// `Interface::CloseConsole` (Xbox PDB), `cdecl`.
const CLOSE_CONSOLE: u32 = 0x0070_3da0;
/// `PlayerCharacter::CenterOnCell` (Xbox PDB), `thiscall(cell name, cell)`.
const CENTER_ON_CELL: u32 = 0x0093_db60;
/// `DebugText::Instance` (Xbox PDB), `cdecl(1)`.
const DEBUG_TEXT_INSTANCE: u32 = 0x00a0_d9e0;
/// `DebugText::Print` (Xbox PDB), `thiscall(text, x, y, 2, -1, float, 0, 0)`.
const DEBUG_TEXT_PRINT: u32 = 0x00a0_f8b0;
/// `cdecl(reference)`: the console's "picked reference" update.
const PICK_REFERENCE: u32 = 0x0070_31e0;

// Forms and the navigation mesh obstacle manager.
/// `TESForm::GetFile` (Xbox PDB), `thiscall(index)`.
const FORM_GET_FILE: u32 = 0x0048_4e60;
/// `TESForm::AddCompileIndex` (Xbox PDB), `cdecl(form id*, file)`.
const ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
/// The obstacle manager (`006c0720`, no word: plain RET, no stack read).
const OBSTACLE_ENTRY: u32 = 0x006c_0720;
/// `thiscall` on the manager, RET 4: the form id (`navmeshobstaclemanager.cpp`).
const OBSTACLE_ENTRY_ACTION_A: u32 = 0x006c_1150;
/// `thiscall` on the manager, RET 4: the form id (`navmeshobstaclemanager.cpp`).
const OBSTACLE_ENTRY_ACTION_B: u32 = 0x006c_1130;
/// `Script::IsLimbGoneConditionFunction` (Xbox PDB).
const IS_LIMB_GONE_CONDITION: u32 = 0x005a_3db0;

// Collections and settings (help command).
/// `thiscall` on a name collection: the number of names.
const COLLECTION_COUNT: u32 = 0x0099_38b0;
/// Constructor of a name collection (0x10 bytes, `thiscall(0, 1)`).
const COLLECTION_CONSTRUCT: u32 = 0x004d_9100;
/// Its destructor.
const COLLECTION_DESTRUCT: u32 = 0x004d_9190;
/// Getter of the game setting collection; takes no argument.
const GAME_SETTINGS: u32 = 0x0040_4a70;
/// Getter of the INI setting collection (loads global `011f96a0`); takes no
/// argument.
const INI_SETTINGS: u32 = 0x0044_f560;

// Actors.
/// `Actor::RestoreActorValue` (Xbox PDB), `thiscall(actor value, amount)`.
const ACTOR_RESTORE_ACTOR_VALUE: u32 = 0x0088_b740;
/// `cdecl(float)` -> float in `ST0`: the magnitude used by the damage and
/// restore commands (`fallout shared/magic/effectsetting.cpp`).
const ABSOLUTE_VALUE: u32 = 0x0040_8840;
/// `cdecl`: whether kills are queued (`fallout/ai`), result in `AL`.
const KILLS_ARE_QUEUED: u32 = 0x008c_7aa0;
/// `thiscall` on the actor: its level (`u16` result).
const ACTOR_LEVEL: u32 = 0x0087_f9f0;
/// `ExperiencePoints::GetExperiencePoints` (Xbox PDB), `cdecl(flag, level)`.
const GET_EXPERIENCE_POINTS: u32 = 0x0067_05b0;
/// `cdecl(float, value)` -> float in `ST0` (`gameplayformulas.cpp`).
const GAMEPLAY_FORMULA: u32 = 0x0064_8c80;
/// `cdecl(float)` -> float in `ST0`: rounds the experience.
const ROUND_EXPERIENCE: u32 = 0x0040_6ce0;
/// `thiscall` on the actor (`xgamesetting.cpp`): the life state.
const ACTOR_LIFE_STATE: u32 = 0x004f_8960;
/// `Actor::SetLifeState` (Xbox PDB), `thiscall(0)`.
const ACTOR_SET_LIFE_STATE: u32 = 0x008a_1800;
/// `Actor::Kill` (Xbox PDB), `thiscall(killer, float)`.
const ACTOR_KILL: u32 = 0x0089_d900;
/// `Actor::ScriptDismember` (Xbox PDB), `thiscall(detail, part, killer)`.
const ACTOR_SCRIPT_DISMEMBER: u32 = 0x008b_51b0;
/// Getter of the task queue interface (loads global `011df1a8`); takes no
/// argument.
const TASK_QUEUE_INTERFACE: u32 = 0x0045_37b0;
/// `TaskQueueInterface::QueueActorKill` (Xbox PDB), `thiscall(actor, float*,
/// dismember data)`.
const QUEUE_ACTOR_KILL: u32 = 0x0087_aff0;
/// `thiscall(index)` on the process lists' array: the actor at the index.
const PROCESS_LISTS_ACTOR: u32 = 0x0096_8670;
/// `this + 4` of the process lists singleton (the engine map calls it
/// `BaseProcess::GetActorPackageThatIsRunning`).
const PROCESS_LISTS_ARRAY: u32 = 0x0071_7e50;
/// `TESObjectREFR::GetDismembered` (`thiscall(limb)`).
const REFERENCE_IS_LIMB_DISMEMBERED: u32 = 0x0057_3090;
/// Pointer to the data handler singleton.
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// Pointer to the `TES` singleton.
const TES_SINGLETON: u32 = 0x011d_ea10;
/// Pointer to the exterior cell loader (non-null while one exists).
const EXTERIOR_CELL_LOADER: u32 = 0x011c_9618;
/// The process lists singleton.
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// The setting object whose value is the number of grids to load.
const GRIDS_TO_LOAD_SETTING: u32 = 0x011c_63cc;
/// The setting object `PickRefByID` reads for its line index.
const PICK_REF_LINE_SETTING: u32 = 0x011f_33c8;
/// The setting object [`fn_005be870`] reads.
const SETTING_011D0844: u32 = 0x011d_0844;
/// Bytes and dword of the navigation mesh display modes.
const NAV_MESH_TOGGLE_5: u32 = 0x011d_6e28;
const NAV_MESH_TOGGLE_6: u32 = 0x011d_6e29;
const NAV_MESH_MODE: u32 = 0x011d_6e24;
const NAV_MESH_ENABLED: u32 = 0x011d_6ec4;
/// Table of console commands: [`HELP_COMMAND_COUNT`] entries of
/// [`HELP_ENTRY_SIZE`] bytes (name at +0, short name at +4, help at +0xc).
const COMMAND_TABLE: u32 = 0x0118_e8e0;
/// Table of script functions (same entry layout).
const FUNCTION_TABLE: u32 = 0x0119_0910;
const HELP_COMMAND_COUNT: u32 = 0xcd;
const HELP_FUNCTION_COUNT: u32 = 0x280;
const HELP_ENTRY_SIZE: u32 = 0x28;
/// Byte at `+0x268` of the TLS block: commands echo to the console when set.
const TLS_ECHO: u32 = 0x268;

/// Size of the text parameters `ParseParameters` writes.
const TEXT_PARAMETER_SIZE: u32 = 0x204;
/// `"%s"`
const FORMAT_STRING: u32 = 0x0101_9f08;
/// `""`
const TEXT_EMPTY: u32 = 0x0101_1584;
/// `"The NPC will speak the sound now."`
const MSG_NPC_SPEAKS: u32 = 0x0103_a0c8;
/// `"----INI SETTINGS--------------------"`
const HEADER_INI_SETTINGS: u32 = 0x0103_a0ec;
/// `"----GAME SETTINGS--------------------"`
const HEADER_GAME_SETTINGS: u32 = 0x0103_a114;
/// `"----SCRIPT FUNCTIONS--------------------"`
const HEADER_SCRIPT_FUNCTIONS: u32 = 0x0103_a13c;
/// `"----CONSOLE COMMANDS--------------------"`
const HEADER_CONSOLE_COMMANDS: u32 = 0x0103_a18c;
/// `"%s (%s)"`
const FORMAT_NAME_SHORT: u32 = 0x0103_a168;
/// `"%s -> %s"`
const FORMAT_NAME_HELP: u32 = 0x0103_a170;
/// `"%s (%s) -> %s"`
const FORMAT_NAME_SHORT_HELP: u32 = 0x0103_a17c;
/// `"%x"`
const FORMAT_HEX: u32 = 0x0103_a1b8;
/// `"\"%s\" (%08x)"`
const FORMAT_PICKED_REFERENCE: u32 = 0x0103_a1c8;
/// `"...Level-up Value: %.2f"`
const MSG_LEVEL_UP_VALUE: u32 = 0x0103_a1d4;
/// `"...Modifiers: Temp: %.2f Perm: %.2f Damage: %.2f"`
const MSG_MODIFIERS: u32 = 0x0103_a1ec;
/// `"......SetAV override: %.2f"`
const MSG_SET_AV_OVERRIDE: u32 = 0x0103_a220;
/// `"......Derived Value: %.2f %s"`
const MSG_DERIVED_VALUE: u32 = 0x0103_a23c;
/// `"(Ignored)"`
const TEXT_IGNORED: u32 = 0x0103_a25c;
/// `"......Reference Base Value: %.2f %s"`
const MSG_REFERENCE_BASE_VALUE: u32 = 0x0103_a268;
/// `"(creature)"`
const TEXT_CREATURE: u32 = 0x0103_a28c;
/// `"(auto-calculated)"`
const TEXT_AUTO_CALCULATED: u32 = 0x0103_a298;
/// `"...Base Value components:"`
const MSG_BASE_VALUE_COMPONENTS: u32 = 0x0103_a2ac;
/// `"...Current Value: %.2f Computed Base: %.2f "`
const MSG_CURRENT_VALUE: u32 = 0x0103_a2c8;
/// `"GetActorValueInfo: %s on %s"`
const MSG_ACTOR_VALUE_INFO: u32 = 0x0103_a2f4;
/// `"Actor Value '%s' cannot be modified in scripts or the console."`
const MSG_CANNOT_MODIFY: u32 = 0x0103_a310;
/// `-1.0f`
const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
/// `640.0f`: the column of the picked reference's debug text.
const PICK_REF_COLUMN: u32 = 0x0103_a1c4;
/// `3.0` (`double`) added to the line's value before it is truncated.
const PICK_REF_ROUNDING: u32 = 0x0102_1928;

// ---- Small helpers -------------------------------------------------------------

/// `Script::ParseParameters` (`005accb0`) with the given output addresses
/// after the seven fixed words: its `AL`.
fn parse(e: &mut Engine, a: ScriptArgs, outs: &[u32]) -> bool {
    let mut words = args![
        a.param_info,
        a.script_data,
        a.opcode_offset,
        a.this_obj,
        a.containing_obj,
        a.script_obj,
        a.event_list
    ]
    .to_vec();
    words.extend_from_slice(outs);
    e.call(PARSE_PARAMETERS, &words).bool()
}

/// [`parse`] with `N` word-sized locals (the stack slots the game passes by
/// address) initialised to `init`. `None` when the parameters do not parse,
/// otherwise the values left in the locals.
fn parse_into<const N: usize>(e: &mut Engine, a: ScriptArgs, init: [u32; N]) -> Option<[u32; N]> {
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

/// Whether the commands echo to the console (byte `+0x268` of the TLS block).
fn echo_enabled(e: &mut Engine) -> bool {
    let tls = e.tls();
    e.mem.u8(tls + TLS_ECHO) != 0
}

fn console_print(e: &mut Engine, words: &[u32]) {
    e.call(CONSOLE_PRINT, words);
}

/// `__RTDynamicCast` of a reference to `Actor`: the actor or 0.
fn cast_to_actor(e: &mut Engine, object: Ptr) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            crate::word_as(0u32),
            crate::word_as(RTTI_TES_OBJECT_REFR),
            crate::word_as(RTTI_ACTOR),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32()
}

/// Whether the actor value has the flag `mask` (`00406d70`).
fn actor_value_has_flag(e: &mut Engine, actor_value: u32, mask: u32) -> bool {
    typed_call!(
        crate::magic::FAMILY,
        0x0040_6d70,
        crate::magic::effect_item_list::value_has_flag(
            e,
            crate::word_as(actor_value),
            crate::word_as(mask)
        )
    )
    .into_ret()
    .bool()
}

/// The message of the commands that refuse to change a protected actor
/// value (only when commands echo).
fn print_cannot_modify(e: &mut Engine, actor_value: u32) {
    if echo_enabled(e) {
        let name = typed_call!(
            crate::forms::FAMILY,
            0x0066_eac0,
            crate::forms::actorvalue::actor_value_get_actor_value_script_name(
                e,
                crate::word_as(actor_value)
            )
        )
        .into_ret()
        .u32();
        console_print(e, &args![MSG_CANNOT_MODIFY, name]);
    }
}

/// The value of a setting object: the word `00 43d4d0(setting)` points to.
fn setting_value(e: &mut Engine, setting: u32) -> i32 {
    let address = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.i32(address)
}

/// The `NavMeshRender` singleton.
fn nav_mesh_render(e: &mut Engine) -> u32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_2ba0,
        crate::cell_refs::fields::tesobjectcell_read_render_singleton(e)
    )
    .into_ret()
    .u32()
}

fn nav_mesh_set_draw(e: &mut Engine, draw: bool) {
    let render = nav_mesh_render(e);
    typed_call!(
        crate::pathing::FAMILY,
        0x006a_36e0,
        crate::pathing::navmeshrender::set_draw(e, crate::word_as(render), crate::word_as(draw))
    );
}

fn nav_mesh_set_transparent(e: &mut Engine, transparent: bool) {
    let render = nav_mesh_render(e);
    typed_call!(
        crate::pathing::FAMILY,
        0x006a_5ee0,
        crate::pathing::navmeshrender::set_transparent_overlay(
            e,
            crate::word_as(render),
            crate::word_as(transparent)
        )
    );
}

fn nav_mesh_add_cell(e: &mut Engine, cell: u32) {
    let render = nav_mesh_render(e);
    typed_call!(
        crate::pathing::FAMILY,
        0x006a_37a0,
        crate::pathing::navmeshrender::add_draw_only_nav_meshes(
            e,
            crate::word_as(render),
            crate::word_as(cell),
            crate::word_as(0u32)
        )
    );
}

// Typed from 005bc5f0
// ---- SpeakSound --------------------------------------------------------------------

/// `Script::SpeakSoundFunction` (Xbox PDB): parses a sound name (up to 512
/// characters), a number (0 to 7, default 0) and a volume (0 to 100, default
/// 50), and makes the actor the command runs on say the sound: through the
/// actor's virtual slot `0x284` with the name formatted into a `BSStringT`,
/// then the actor's process gets slot `0x310(1)` and slot `0x318(duration)`.
/// Only an actor with a saved acquire object in a process of type 0 takes
/// part; otherwise the command returns false. The 512-byte copy of the name
/// the game makes with `strcpy_s` is unused afterwards but kept, and the
/// check of the always non-null pointer to the name is left out.
pub fn script_speak_sound_function(e: &mut Engine, a: ScriptArgs) -> bool {
    // One block for the game's stack locals: the 12-byte result object, the
    // 8-byte string, the two numbers, the name buffer and its copy.
    let block = e.mem.alloc(0x440);
    let result_object = block;
    let string = block + 0x10;
    let numbers = block + 0x18;
    let name = block + 0x20;
    let name_copy = block + 0x228;
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(result_object))
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(string))
    );
    let ok = speak_sound_body(e, a, string, result_object, numbers, name, name_copy);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(string))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(result_object))
    );
    e.mem.free(block);
    ok
}

fn speak_sound_body(
    e: &mut Engine,
    a: ScriptArgs,
    string: u32,
    result_object: u32,
    numbers: u32,
    name: u32,
    name_copy: u32,
) -> bool {
    e.mem.set_u32(numbers, 0);
    e.mem.set_u32(numbers + 4, 0x32);
    if !parse(e, a, &[name, numbers, numbers + 4]) {
        return false;
    }
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(name_copy),
            crate::word_as(0x200u32),
            crate::word_as(name)
        )
    );
    if a.this_obj.is_null() {
        return false;
    }
    let actor = cast_to_actor(e, a.this_obj);
    if actor == 0 {
        return false;
    }
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) == 0 {
        return false;
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x0093_1850,
        crate::ai::mobile_object::current_process_type(e, crate::word_as(actor))
    )
    .into_ret()
    .u32()
        != 0
    {
        return false;
    }
    let mut variation = e.mem.i32(numbers);
    if !(0..8).contains(&variation) {
        variation = 0;
    }
    let volume = e.mem.i32(numbers + 4).clamp(0, 100);
    e.call(BS_STRING_FORMAT, &args![string, FORMAT_STRING, name]);
    let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string));
    let duration = e
        .vcall(
            actor,
            0x284,
            &args![
                text,
                result_object,
                variation,
                volume,
                0u32,
                0u32,
                0u32,
                0u32,
                0u32,
                0u32,
                0u32,
                1u32,
                1u32
            ],
        )
        .f32();
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.vcall(process, 0x310, &args![1u32]);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.vcall(process, 0x318, &args![duration]);
    if echo_enabled(e) {
        console_print(e, &args![MSG_NPC_SPEAKS]);
    }
    true
}

// ---- Help ------------------------------------------------------------------------------

/// One entry of the help lists: prints it when the filter is empty or occurs
/// (case-insensitive) in the help, name or short name.
fn print_help_entry(e: &mut Engine, entry: u32, filter: u32) {
    let name = e.mem.u32(entry);
    let short_name = e.mem.u32(entry + 4);
    let help = e.mem.u32(entry + 0xc);
    if e.mem.u8(filter) != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x004b_75a0,
            crate::forms::component_queries::bs_stristr(
                e,
                crate::word_as(help),
                crate::word_as(filter)
            )
        )
        .into_ret()
        .u32()
            == 0
        && typed_call!(
            crate::forms::FAMILY,
            0x004b_75a0,
            crate::forms::component_queries::bs_stristr(
                e,
                crate::word_as(name),
                crate::word_as(filter)
            )
        )
        .into_ret()
        .u32()
            == 0
        && typed_call!(
            crate::forms::FAMILY,
            0x004b_75a0,
            crate::forms::component_queries::bs_stristr(
                e,
                crate::word_as(short_name),
                crate::word_as(filter)
            )
        )
        .into_ret()
        .u32()
            == 0
    {
        return;
    }
    let has_help = help != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(help))
        )
        .into_ret()
        .u32()
            != 0;
    if has_help {
        if short_name != 0
            && typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(short_name))
            )
            .into_ret()
            .u32()
                != 0
        {
            console_print(e, &args![FORMAT_NAME_SHORT_HELP, name, short_name, help]);
        } else {
            console_print(e, &args![FORMAT_NAME_HELP, name, help]);
        }
    } else if short_name != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(short_name))
        )
        .into_ret()
        .u32()
            != 0
    {
        console_print(e, &args![FORMAT_NAME_SHORT, name, short_name]);
    } else {
        console_print(e, &args![FORMAT_STRING, name]);
    }
}

/// Prints the names in the collection `list` (except the first) that contain
/// the filter, releasing each name after it is looked at.
fn print_matching_setting_names(e: &mut Engine, list: u32, filter: u32) {
    let mut index = 0u32;
    while index
        < typed_call!(
            crate::dispatch::FAMILY,
            0x0099_38b0,
            crate::dispatch::scene::esize(e, crate::word_as(list))
        )
        .into_ret()
        .u32()
    {
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, list, index)
        );
        let name = e.mem.u32(slot);
        if name != 0 {
            if index != 0
                && typed_call!(
                    crate::forms::FAMILY,
                    0x004b_75a0,
                    crate::forms::component_queries::bs_stristr(
                        e,
                        crate::word_as(name),
                        crate::word_as(filter)
                    )
                )
                .into_ret()
                .u32()
                    != 0
            {
                console_print(e, &args![FORMAT_STRING, name]);
            }
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(name))
            );
        }
        index += 1;
    }
}

// Typed from 005bc950
/// `Script::HelpFunction` (Xbox PDB): lists the console commands and the
/// script functions whose help, name or short name contains the optional
/// filter argument (everything without one); with a filter it also lists
/// the matching game settings and INI settings (the names the two settings
/// collections hand out, released one by one). The parse result is not
/// looked at.
pub fn script_help_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let block = e.mem.alloc(TEXT_PARAMETER_SIZE + 4 + 0x20);
    let filter = block;
    e.mem.set_u8(filter, 0);
    // The second parameter is a word the command never reads back.
    parse(e, a, &[filter, block + TEXT_PARAMETER_SIZE]);
    console_print(e, &args![HEADER_CONSOLE_COMMANDS]);
    for index in 0..HELP_COMMAND_COUNT {
        print_help_entry(e, COMMAND_TABLE + index * HELP_ENTRY_SIZE, filter);
    }
    console_print(e, &args![HEADER_SCRIPT_FUNCTIONS]);
    // 005bcbc2: a built-in script extender lists the script functions itself (xNVSE's
    // `PatchHelpCommand`, which jumps past the loop to 005bcdb6).
    if e.site(0x005b_cbc2, &[filter]).is_none() {
        for index in 0..HELP_FUNCTION_COUNT {
            print_help_entry(e, FUNCTION_TABLE + index * HELP_ENTRY_SIZE, filter);
        }
    }
    if e.mem.u8(filter) != 0 {
        console_print(e, &args![HEADER_GAME_SETTINGS]);
        let game_names = block + TEXT_PARAMETER_SIZE + 4;
        typed_call!(
            crate::forms::FAMILY,
            0x004d_9100,
            crate::forms::operations::construct_4(
                e,
                crate::word_as(game_names),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
        let game_settings = typed_call!(
            crate::magic::FAMILY,
            0x0040_4a70,
            crate::magic::methods::effectitem_read_global(e)
        )
        .addr();
        e.vcall(game_settings, 0xc, &args![game_names]);
        print_matching_setting_names(e, game_names, filter);
        console_print(e, &args![HEADER_INI_SETTINGS]);
        let ini_names = game_names + 0x10;
        typed_call!(
            crate::forms::FAMILY,
            0x004d_9100,
            crate::forms::operations::construct_4(
                e,
                crate::word_as(ini_names),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
        let ini_settings = typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_f560,
            crate::cell_refs::operations::modelloader_read_global_5(e)
        )
        .addr();
        e.vcall(ini_settings, 0xc, &args![ini_names]);
        print_matching_setting_names(e, ini_names, filter);
        typed_call!(
            crate::dispatch::FAMILY,
            0x004d_9190,
            crate::dispatch::forward::forward_3(e, crate::word_as(ini_names))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x004d_9190,
            crate::dispatch::forward::forward_3(e, crate::word_as(game_names))
        );
    }
    e.mem.free(block);
    true
}

// Typed from 005bcfe0
// ---- Navigation mesh ------------------------------------------------------------------

/// `Script::ToggleNavMeshFunction` (Xbox PDB): sets the navigation mesh
/// display mode from an optional argument (default 4, anything above 6 is
/// 4): 4 toggles drawing, 5 and 6 flip the two option bytes (5 turns
/// drawing off when it is on and selects the remembered mode, otherwise mode
/// 0; 6 turns it off and selects mode 3), 0 turns the display off, 2 selects
/// the transparent overlay and 1/3 the opaque one. When drawing was off and
/// the mode is not 0, the meshes of the current cell (interior) or of the
/// grid around it (exterior, `uGridsToLoad` cells wide) are added before
/// drawing is switched on.
pub fn script_toggle_nav_mesh_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([mut mode]) = parse_into(e, a, [4]) else {
        return false;
    };
    if mode > 6 {
        mode = 4;
    }
    let render = nav_mesh_render(e);
    let mut drawing = typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_2bb0,
        crate::cell_refs::fields::tesobjectcell_read_u8_at_210(e, crate::word_as(render))
    )
    .into_ret()
    .u8();
    if mode == 4 {
        mode = (drawing == 0) as u32;
    }
    if mode == 5 {
        let flag = e.global::<u8>(NAV_MESH_TOGGLE_5);
        e.set_global(NAV_MESH_TOGGLE_5, (flag == 0) as u8);
        if drawing != 0 {
            mode = e.global::<u32>(NAV_MESH_MODE);
            nav_mesh_set_draw(e, false);
            drawing = 0;
        } else {
            mode = 0;
        }
    }
    if mode == 6 {
        let flag = e.global::<u8>(NAV_MESH_TOGGLE_6);
        e.set_global(NAV_MESH_TOGGLE_6, (flag == 0) as u8);
        if drawing != 0 {
            nav_mesh_set_draw(e, false);
            drawing = 0;
        }
        mode = 3;
    }
    if mode == 0 {
        e.set_global(NAV_MESH_ENABLED, 0u8);
        nav_mesh_set_draw(e, false);
        return true;
    }
    e.set_global(NAV_MESH_ENABLED, 1u8);
    if mode == 2 {
        nav_mesh_set_transparent(e, true);
    } else if mode == 1 || mode == 3 {
        nav_mesh_set_transparent(e, false);
    }
    e.set_global(NAV_MESH_MODE, mode);
    if drawing == 0 {
        let tes = e.global::<u32>(TES_SINGLETON);
        let cell = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7070,
            crate::cell_refs::tes::tes_get_current_cell(e, crate::word_as(tes))
        )
        .into_ret()
        .u32();
        if cell != 0 {
            if typed_call!(
                crate::game_update::FAMILY,
                0x0042_5fd0,
                crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
            )
            .into_ret()
            .bool()
            {
                nav_mesh_add_cell(e, cell);
            } else {
                let half = (setting_value(e, GRIDS_TO_LOAD_SETTING) - 1) / 2;
                let mut x = typed_call!(
                    crate::game_update::FAMILY,
                    0x0054_4c30,
                    crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
                )
                .into_ret()
                .i32()
                    - half;
                while x
                    <= typed_call!(
                        crate::game_update::FAMILY,
                        0x0054_4c30,
                        crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
                    )
                    .into_ret()
                    .i32()
                        + half
                {
                    let mut y = typed_call!(
                        crate::game_update::FAMILY,
                        0x0054_4c60,
                        crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
                    )
                    .into_ret()
                    .i32()
                        - half;
                    while y
                        <= typed_call!(
                            crate::game_update::FAMILY,
                            0x0054_4c60,
                            crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
                        )
                        .into_ret()
                        .i32()
                            + half
                    {
                        let world_space = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0054_ddd0,
                            crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
                        )
                        .into_ret()
                        .u32();
                        let neighbour = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0058_75a0,
                            crate::cell_refs::world_terrain::get_cell_from_cell_coord(
                                e,
                                crate::word_as(world_space),
                                crate::word_as(x),
                                crate::word_as(y)
                            )
                        )
                        .addr();
                        nav_mesh_add_cell(e, neighbour);
                        y += 1;
                    }
                    x += 1;
                }
            }
        }
        nav_mesh_set_draw(e, true);
    }
    true
}

/// Parses a hexadecimal form id (text of up to 512 characters, read with
/// `sscanf("%x")`) and, when the script object has a file, converts it to
/// the id in that file's numbering (`TESForm::AddCompileIndex`). `None`
/// when the parameter does not parse, `Some(0)` when the text is not a
/// non-zero number.
fn parse_form_id(e: &mut Engine, a: ScriptArgs) -> Option<u32> {
    let text = e.mem.alloc(TEXT_PARAMETER_SIZE);
    let form_id = e.mem.alloc(4);
    let mut result = None;
    if parse(e, a, &[text]) {
        e.mem.set_u32(form_id, 0);
        e.call(SSCANF, &args![text, FORMAT_HEX, form_id]);
        if e.mem.u32(form_id) != 0
            && !a.script_obj.is_null()
            && typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(
                    e,
                    crate::word_as(a.script_obj),
                    crate::word_as(0xffff_ffffu32)
                )
            )
            .into_ret()
            .u32()
                != 0
        {
            let file = typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(
                    e,
                    crate::word_as(a.script_obj),
                    crate::word_as(0xffff_ffffu32)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(
                    e,
                    crate::word_as(form_id),
                    crate::word_as(file)
                )
            );
        }
        result = Some(e.mem.u32(form_id));
    }
    e.mem.free(form_id);
    e.mem.free(text);
    result
}

// Typed from 005bd240
/// A navigation mesh command: parses a hexadecimal form id (made relative to
/// the script's file when it has one) and, when it is not zero, looks up the
/// obstacle manager's entry for it (`006c0720`) and calls `006c1150` on it.
pub fn fn_005bd240(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some(form_id) = parse_form_id(e, a) else {
        return false;
    };
    if form_id != 0 {
        // 005bd2dd: `006c0720` takes no word (plain RET, no stack read); the pushed id is
        // the word of `006c1150` (RET 4).
        let entry = typed_call!(
            crate::pathing::FAMILY,
            0x006c_0720,
            crate::pathing::obstacle_manager::instance(e)
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x006c_1150,
            crate::pathing::obstacle_manager::queue_navmesh_disable(
                e,
                crate::word_as(entry),
                crate::word_as(form_id)
            )
        );
    }
    true
}

// Typed from 005bd300
/// The sibling of [`fn_005bd240`] that calls `006c1130` instead of
/// `006c1150`.
pub fn fn_005bd300(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some(form_id) = parse_form_id(e, a) else {
        return false;
    };
    if form_id != 0 {
        // As above: the id is the word of `006c1130` (RET 4).
        let entry = typed_call!(
            crate::pathing::FAMILY,
            0x006c_0720,
            crate::pathing::obstacle_manager::instance(e)
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x006c_1130,
            crate::pathing::obstacle_manager::queue_navmesh_enable(
                e,
                crate::word_as(entry),
                crate::word_as(form_id)
            )
        );
    }
    true
}

// Typed from 005bd410
// ---- PickRefByID --------------------------------------------------------------------------

/// `Script::PickRefByIDFunction` (Xbox PDB): parses a reference; when its
/// form type is `0x3a` to `0x40` or `0x69` it prints `"<name>" (<form id>)`
/// as debug text at the row given by the debug line array
/// ([`fn_005bd5b0`], [`fn_005bd5c0`], [`fn_005bd580`]) and hands the
/// reference to `007031e0`.
pub fn script_pick_ref_by_id_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([reference]) = parse_into(e, a, [0]) else {
        return false;
    };
    if reference == 0 {
        return true;
    }
    let form_type = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(reference))
    )
    .into_ret()
    .i32();
    if form_type < 0x3a || (form_type > 0x40 && form_type != 0x69) {
        return true;
    }
    let string = e.mem.alloc(8);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(string))
    );
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
    let name = typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(reference))
    )
    .into_ret()
    .u32();
    e.call(
        BS_STRING_FORMAT,
        &args![string, FORMAT_PICKED_REFERENCE, name, form_id],
    );
    let line = setting_value(e, PICK_REF_LINE_SETTING) - 1;
    let lines = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_d5b0,
        crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)
    );
    let entry = typed_call!(
        crate::scripts::FAMILY,
        0x005b_d5c0,
        crate::scripts::components::tesscriptfunctions_get_stride(
            e,
            crate::word_as(lines),
            crate::word_as(line as u32)
        )
    )
    .into_ret()
    .u32();
    let position = typed_call!(
        crate::scripts::FAMILY,
        0x005b_d580,
        crate::scripts::methods::tesscriptfunctions_get_offset(
            e,
            crate::word_as(Ptr::<()>::new(entry))
        )
    )
    .into_ret()
    .f32();
    let rounding: f64 = e.global(PICK_REF_ROUNDING);
    let truncated = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, position as f64 + rounding)
    )
    .into_ret()
    .i32();
    let row = (truncated - 5) as f32;
    let column: f32 = e.global(PICK_REF_COLUMN);
    let colour: f32 = e.global(FLOAT_MINUS_ONE);
    let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string));
    let debug_text = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_d9e0,
        crate::dispatch::debug_text::instance(e, crate::word_as(1u32))
    )
    .addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_f8b0,
        crate::dispatch::debug_queue::print(
            e,
            crate::word_as(debug_text),
            crate::word_as(text),
            crate::word_as(column),
            crate::word_as(row),
            crate::word_as(2u32),
            crate::word_as(0xffff_ffffu32),
            crate::word_as(colour),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    e.call(PICK_REFERENCE, &args![reference]);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(string))
    );
    e.mem.free(string);
    true
}

// Typed from 005bd5e0
// ---- CenterOn ---------------------------------------------------------------------------------

/// `Script::CenterOnCellFunction` (Xbox PDB): parses a cell name (up to 512
/// characters), closes the console and has the player centre on the cell.
pub fn script_center_on_cell_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let name = e.mem.alloc(TEXT_PARAMETER_SIZE);
    let ok = parse(e, a, &[name]);
    if ok {
        e.call(CLOSE_CONSOLE, &args![]);
        let player = e.global::<u32>(PLAYER);
        let cell = 0;
        typed_call!(
            crate::ai::FAMILY,
            0x0093_db60,
            crate::ai::player_character::player_character_center_on_cell(
                e,
                crate::word_as(player),
                crate::word_as(name),
                crate::word_as(cell)
            )
        );
    }
    e.mem.free(name);
    ok
}

/// The tail the two exterior commands share: loads (or creates) the cell at
/// `(x, y)` of `world_space` and has the player centre on it, then marks the
/// player (byte `+0x206`).
fn center_on_exterior_cell(e: &mut Engine, world_space: u32, x: u32, y: u32) {
    let loader = e.global::<u32>(EXTERIOR_CELL_LOADER);
    if loader != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_8540,
            crate::cell_refs::operations::exterior_cell_loader_cancel_all_cell_loads(
                e,
                crate::word_as(loader)
            )
        );
    }
    let mut cell = typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_75a0,
        crate::cell_refs::world_terrain::get_cell_from_cell_coord(
            e,
            crate::word_as(world_space),
            crate::word_as(x),
            crate::word_as(y)
        )
    )
    .addr();
    if cell == 0 {
        cell = typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_5b30,
            crate::cell_refs::reference_queries::tes_world_space_load_cell(
                e,
                crate::word_as(world_space),
                crate::word_as(x),
                crate::word_as(y)
            )
        )
        .addr();
    }
    if cell == 0 {
        let data_handler = e.global::<u32>(DATA_HANDLER);
        cell = typed_call!(
            crate::forms::FAMILY,
            0x0046_1330,
            crate::forms::record_streams::tes_data_handler_new_cell(
                e,
                crate::word_as(data_handler),
                crate::word_as(0u32),
                crate::word_as(x),
                crate::word_as(y),
                crate::word_as(world_space)
            )
        )
        .addr();
    }
    if cell != 0 {
        e.call(CLOSE_CONSOLE, &args![]);
        let player = e.global::<u32>(PLAYER);
        typed_call!(
            crate::ai::FAMILY,
            0x0093_db60,
            crate::ai::player_character::player_character_center_on_cell(
                e,
                crate::word_as(player),
                crate::word_as(0u32),
                crate::word_as(cell)
            )
        );
    }
    let player = e.global::<u32>(PLAYER);
    e.mem.set_u8(player + 0x206, 1);
}

// Typed from 005bd660
/// `Script::CenterOnExteriorFunction` (Xbox PDB): parses the cell
/// coordinates `x`, `y`, takes the current world space (or the first one of
/// the data handler when there is none; false when there is no world space
/// at all) and centres the player on that cell.
pub fn script_center_on_exterior_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([x, y]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    let tes = e.global::<u32>(TES_SINGLETON);
    let mut world_space = typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(tes))
    )
    .into_ret()
    .u32();
    if world_space == 0 {
        let data_handler = e.global::<u32>(DATA_HANDLER);
        let list = typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(data_handler))
        )
        .addr();
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        world_space = e.mem.u32(item);
    }
    if world_space == 0 {
        return false;
    }
    center_on_exterior_cell(e, world_space, x, y);
    true
}

// Typed from 005bd780
/// `Script::CenterOnWorldFunction` (Xbox PDB): parses a world space and the
/// cell coordinates `x`, `y` and centres the player on that cell; false
/// when the world space is null.
pub fn script_center_on_world_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([world_space, x, y]) = parse_into(e, a, [0, 0, 0]) else {
        return false;
    };
    if world_space == 0 {
        return false;
    }
    center_on_exterior_cell(e, world_space, x, y);
    true
}

// Typed from 005be760
/// `Script::IsLimbGoneFunction` (Xbox PDB): parses a limb (default 0) and an
/// optional last limb (default -1000). Without a last limb above 0 it
/// returns `Script::IsLimbGoneConditionFunction(thisObj, limb, 0, result)`.
/// Otherwise, for an actor (virtual slot `0x100`), it checks the limbs from
/// `limb` to the last one and writes 1.0 to the result at the first one that
/// is dismembered.
pub fn script_is_limb_gone_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([limb, last_limb]) = parse_into(e, a, [0, -1000i32 as u32]) else {
        return false;
    };
    let last_limb = last_limb as i32;
    if last_limb <= 0 {
        return typed_call!(
            crate::scripts::FAMILY,
            0x005a_3db0,
            crate::scripts::conditions_p2::script_is_limb_gone_condition_function(
                e,
                crate::word_as(a.this_obj),
                crate::word_as(limb),
                crate::word_as(0u32),
                crate::word_as(a.result)
            )
        )
        .into_ret()
        .bool();
    }
    if !a.this_obj.is_null() && e.vcall(a.this_obj.addr(), 0x100, &args![]).bool() {
        let mut index = limb as i32;
        while index <= last_limb {
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_3090,
                crate::cell_refs::components::tes_object_refr_get_dismembered(
                    e,
                    crate::word_as(a.this_obj),
                    crate::word_as(index)
                )
            )
            .into_ret()
            .bool()
            {
                e.mem.set_f64(a.result.addr(), 1.0);
                return true;
            }
            index += 1;
        }
    }
    true
}

// Typed from 005bd960
// ---- GetActorValueInfo -----------------------------------------------------------------------------

/// `Script::GetActorValueInfoFunction` (Xbox PDB): parses an actor value and,
/// when commands echo and the command runs on an actor (virtual slot
/// `0x100`) with an actor value below `0x4d`, prints how its value is made
/// up: current and computed base value, reference base value (marked
/// auto-calculated or creature), the derived value, a SetAV override, the
/// modifiers and, for the player, the level-up value. True whenever the
/// parameters parse.
pub fn script_get_actor_value_info_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([actor_value]) = parse_into(e, a, [0]) else {
        return false;
    };
    if !echo_enabled(e)
        || a.this_obj.is_null()
        || !e.vcall(a.this_obj.addr(), 0x100, &args![]).bool()
        || !(0..0x4d).contains(&(actor_value as i32))
    {
        return true;
    }
    let object = a.this_obj.addr();
    // The `ActorValueOwner` part of the actor is at +0xa4.
    let owner = object + 0xa4;
    let computed_base = e.vcall(owner, 0x4, &args![actor_value]).f32();
    let name = typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(object))
    )
    .into_ret()
    .u32();
    let script_name = typed_call!(
        crate::forms::FAMILY,
        0x0066_eac0,
        crate::forms::actorvalue::actor_value_get_actor_value_script_name(
            e,
            crate::word_as(actor_value)
        )
    )
    .into_ret()
    .u32();
    console_print(e, &args![MSG_ACTOR_VALUE_INFO, script_name, name]);
    let current = e.vcall(owner, 0xc, &args![actor_value]).f64();
    console_print(e, &args![MSG_CURRENT_VALUE, current, computed_base as f64]);
    let base_owner = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(object))
    )
    .into_ret()
    .u32()
        + 0x100;
    let reference_base = e.vcall(base_owner, 0xc, &args![actor_value]).f32();
    // A float and a byte the callees fill in.
    let cells = e.mem.alloc(8);
    let derived_cell = cells;
    let override_cell = cells + 4;
    e.mem.set_f32(derived_cell, 0.0);
    e.mem.set_u8(override_cell, 0);
    // `this_obj` is not null here, so the owner address is never replaced by 0.
    let has_derived = typed_call!(
        crate::forms::FAMILY,
        0x0066_ed60,
        crate::forms::actorvalue::fn_0066ed60(
            e,
            crate::word_as(owner),
            crate::word_as(actor_value),
            crate::word_as(derived_cell)
        )
    )
    .into_ret()
    .bool();
    let override_value = e
        .vcall(object, 0x48c, &args![actor_value, override_cell])
        .f32();
    console_print(e, &args![MSG_BASE_VALUE_COMPONENTS]);
    let tag = if typed_call!(
        crate::ai::FAMILY,
        0x0087_f4e0,
        crate::ai::actor_core_values::base_slot_144(e, crate::word_as(object))
    )
    .into_ret()
    .bool()
    {
        TEXT_AUTO_CALCULATED
    } else if e.vcall(object, 0x21c, &args![]).bool() {
        TEXT_CREATURE
    } else {
        TEXT_EMPTY
    };
    console_print(
        e,
        &args![MSG_REFERENCE_BASE_VALUE, reference_base as f64, tag],
    );
    if has_derived {
        let is_player = e.vcall(object, 0x360, &args![]).bool();
        let mut ignored = !is_player
            && !typed_call!(
                crate::ai::FAMILY,
                0x0087_f4e0,
                crate::ai::actor_core_values::base_slot_144(e, crate::word_as(object))
            )
            .into_ret()
            .bool()
            && actor_value_has_flag(e, actor_value, 0x80);
        if !ignored {
            ignored = e.vcall(object, 0x21c, &args![]).bool();
        }
        let tag = if ignored { TEXT_IGNORED } else { TEXT_EMPTY };
        let derived = e.mem.f32(derived_cell);
        console_print(e, &args![MSG_DERIVED_VALUE, derived as f64, tag]);
    }
    if e.mem.u8(override_cell) != 0 {
        console_print(e, &args![MSG_SET_AV_OVERRIDE, override_value as f64]);
    }
    let damage = e.vcall(owner, 0x14, &args![actor_value]).f64();
    let permanent = e.vcall(owner, 0x18, &args![actor_value]).f64();
    let temporary = e.vcall(owner, 0x10, &args![actor_value]).f64();
    console_print(e, &args![MSG_MODIFIERS, temporary, permanent, damage]);
    if e.vcall(object, 0x360, &args![]).bool() {
        let player = e.global::<u32>(PLAYER);
        let level_up = e.vcall(player + 0xa4, 0x20, &args![actor_value]).f64();
        console_print(e, &args![MSG_LEVEL_UP_VALUE, level_up]);
    }
    e.mem.free(cells);
    true
}

// Typed from 005bdcd0
// ---- Actor value commands --------------------------------------------------------------------------

/// An actor value command: parses an actor value and a number; for an actor
/// the pair is passed to the actor's virtual slot `0x398(actor value,
/// number)` unless the actor value is protected (flag `0x4000`), in which
/// case the "cannot be modified" message is printed (when commands echo).
pub fn fn_005bdcd0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([actor_value, number]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    let actor = cast_to_actor(e, a.this_obj);
    if actor != 0 {
        if !actor_value_has_flag(e, actor_value, 0x4000) {
            e.vcall(actor, 0x398, &args![actor_value, number]);
        } else {
            print_cannot_modify(e, actor_value);
        }
    }
    true
}

// Typed from 005bde40
/// The sibling of [`fn_005bdcd0`] that calls the actor's virtual slot
/// `0x3a8(actor value, number, 0)`.
pub fn fn_005bde40(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([actor_value, number]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    let actor = cast_to_actor(e, a.this_obj);
    if actor != 0 {
        if !actor_value_has_flag(e, actor_value, 0x4000) {
            e.vcall(actor, 0x3a8, &args![actor_value, number, 0u32]);
        } else {
            print_cannot_modify(e, actor_value);
        }
    }
    true
}

// Typed from 005bdf20
/// An actor value command that lowers a value: parses an actor value and an
/// amount (float); for an actor and an actor value that is not protected
/// (flag `0x4000`) it calls the actor's virtual slot `0x3ac(actor value,
/// change, 0)`, where the change is the amount negated for actor values
/// with flag `0x200` and `-|amount|` (`00408840`) otherwise. Actor value
/// `0x10` on an actor that answers true to slot `0x1a0(0)` goes to slot
/// `0x4b8(0, -amount)` instead.
pub fn fn_005bdf20(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([actor_value, amount]) = parse_into(e, a, [0, 0.0f32.to_bits()]) else {
        return false;
    };
    let amount = f32::from_bits(amount);
    let actor = cast_to_actor(e, a.this_obj);
    if actor != 0 {
        if actor_value_has_flag(e, actor_value, 0x4000) {
            print_cannot_modify(e, actor_value);
        } else if actor_value == 0x10 && e.vcall(actor, 0x1a0, &args![0u32]).bool() {
            e.vcall(actor, 0x4b8, &args![0u32, -amount]);
        } else {
            let mut change = amount;
            if !actor_value_has_flag(e, actor_value, 0x200) {
                change = (-typed_call!(
                    crate::pathing::FAMILY,
                    0x0040_8840,
                    crate::pathing::point::abs(e, crate::word_as(amount))
                )
                .into_ret()
                .f64()) as f32;
            }
            e.vcall(actor, 0x3ac, &args![actor_value, change, 0u32]);
        }
    }
    true
}

// Typed from 005be080
/// `Script::RestoreActorValueFunction` (Xbox PDB): parses an actor value and
/// an amount (float); for an actor and an actor value that is not protected
/// it calls `Actor::RestoreActorValue(actor value, change)` where the change
/// is the amount negated for actor values with flag `0x200` and `|amount|`
/// (`00408840`) otherwise.
pub fn script_restore_actor_value_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([actor_value, amount]) = parse_into(e, a, [0, 0.0f32.to_bits()]) else {
        return false;
    };
    let amount = f32::from_bits(amount);
    let actor = cast_to_actor(e, a.this_obj);
    if actor != 0 {
        if actor_value_has_flag(e, actor_value, 0x4000) {
            print_cannot_modify(e, actor_value);
        } else {
            let change = if actor_value_has_flag(e, actor_value, 0x200) {
                -amount
            } else {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0040_8840,
                    crate::pathing::point::abs(e, crate::word_as(amount))
                )
                .into_ret()
                .f64() as f32
            };
            typed_call!(
                crate::ai::FAMILY,
                0x0088_b740,
                crate::ai::actor_p2_sight::restore_actor_value(
                    e,
                    crate::word_as(actor),
                    crate::word_as(actor_value),
                    crate::word_as(change)
                )
            );
        }
    }
    true
}

// Typed from 005be190
/// An actor value command that sets a value: parses an actor value and an
/// integer; for an actor and an actor value that is not protected it calls
/// the actor's virtual slot `0x3a4(actor value, number - current value, 0)`
/// where the current value comes from the `ActorValueOwner` part (+0xa4)
/// slot `0xc`.
pub fn fn_005be190(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([actor_value, number]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    let actor = cast_to_actor(e, a.this_obj);
    if actor != 0 {
        if actor_value_has_flag(e, actor_value, 0x4000) {
            print_cannot_modify(e, actor_value);
        } else {
            let wanted = number as i32 as f64;
            let current = e.vcall(actor + 0xa4, 0xc, &args![actor_value]).f64();
            let change = (wanted - current) as f32;
            e.vcall(actor, 0x3a4, &args![actor_value, change, 0u32]);
        }
    }
    true
}

// Typed from 005be2a0
// ---- Kill ----------------------------------------------------------------------------------------------

/// The kill command: parses the killer (a reference) and two numbers `part`
/// and `detail` (both default -1; the result of the parse is not looked at).
/// For an actor that is not already dead (slot `0x10` of its `+0x94`
/// part):
/// - `part` is dropped when the actor is the player and virtual slot
///   `0x1a0(0)` says so;
/// - when the player is the killer the experience for the actor is given to
///   the player (from the actor's level, creature flag and the player's
///   `+0x7b8` value, rounded, through the player's slot `0x488`);
/// - a life state of 6 is reset to 0;
/// - without a task queue (`008c7aa0` false) the actor is killed directly
///   (`Actor::Kill`) and dismembered when `part` is set; with one, the kill
///   and the dismember data are queued (`TaskQueueInterface::QueueActorKill`)
///   and the killer is stored in the actor (`+0xc0`).
pub fn fn_005be2a0(e: &mut Engine, a: ScriptArgs) -> bool {
    let locals = e.mem.alloc(12);
    e.mem.set_u32(locals, 0);
    e.mem.set_i32(locals + 4, -1);
    e.mem.set_i32(locals + 8, -1);
    parse(e, a, &[locals, locals + 4, locals + 8]);
    let killer = e.mem.u32(locals);
    let mut part = e.mem.i32(locals + 4);
    let detail = e.mem.i32(locals + 8);
    e.mem.free(locals);
    let actor = cast_to_actor(e, a.this_obj);
    if actor == 0 || e.vcall(actor + 0x94, 0x10, &args![]).bool() {
        return true;
    }
    if actor == e.global::<u32>(PLAYER) && e.vcall(actor, 0x1a0, &args![0u32]).bool() {
        part = -1;
    }
    let queued = typed_call!(
        crate::ai::FAMILY,
        0x008c_7aa0,
        crate::ai::actor_update::thread_is_special(e)
    )
    .into_ret()
    .u8();
    if killer == e.global::<u32>(PLAYER) {
        let level = typed_call!(
            crate::ai::FAMILY,
            0x0087_f9f0,
            crate::ai::actor_core_values::base_calculated_level(e, crate::word_as(actor))
        )
        .into_ret()
        .u16() as u32;
        let creature = e.vcall(actor, 0x21c, &args![]).bool();
        let points = e
            .call(GET_EXPERIENCE_POINTS, &args![!creature, level])
            .i32();
        let player = e.global::<u32>(PLAYER);
        let formula_input = typed_call!(
            crate::scripts::FAMILY,
            0x005b_e4d0,
            crate::scripts::fields::tesscriptfunctions_read_u32_at_7b8(
                e,
                crate::word_as(Ptr::<()>::new(player))
            )
        )
        .into_ret()
        .u32();
        let scaled = typed_call!(
            crate::forms::FAMILY,
            0x0064_8c80,
            crate::forms::entry_conditions::gameplayformulas_query_argument_2(
                e,
                crate::word_as(points as f32),
                crate::word_as(formula_input)
            )
        )
        .into_ret()
        .f32();
        let rounded = typed_call!(
            crate::crt::FAMILY,
            0x0040_6ce0,
            crate::crt::game_wrappers::floor_float(e, crate::word_as(scaled))
        )
        .into_ret()
        .f64();
        let experience = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, rounded)
        )
        .into_ret()
        .u32();
        let player = e.global::<u32>(PLAYER);
        e.vcall(player, 0x488, &args![experience]);
    }
    if typed_call!(
        crate::dispatch::FAMILY,
        0x004f_8960,
        crate::dispatch::refs::word_108(e, crate::word_as(actor))
    )
    .into_ret()
    .u32()
        == 6
    {
        typed_call!(
            crate::ai::FAMILY,
            0x008a_1800,
            crate::ai::actor_p3::actor_set_life_state(
                e,
                crate::word_as(actor),
                crate::word_as(0u32)
            )
        );
    }
    if queued == 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0089_d900,
            crate::ai::actor_p3::actor_kill(
                e,
                crate::word_as(actor),
                crate::word_as(killer),
                crate::word_as(0.0f32)
            )
        );
        if part != -1 {
            typed_call!(
                crate::ai::FAMILY,
                0x008b_51b0,
                crate::ai::actor_dismember::script_dismember(
                    e,
                    crate::word_as(actor),
                    crate::word_as(detail),
                    crate::word_as(part),
                    crate::word_as(killer)
                )
            );
        }
    } else {
        let mut dismember = 0u32;
        if part != -1 {
            dismember = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(0xcu32))
            )
            .into_ret()
            .u32();
            e.mem.set_i32(dismember + 4, detail);
            e.mem.set_i32(dismember, part);
            e.mem.set_u32(dismember + 8, killer);
        }
        let damage = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(4u32))
        )
        .into_ret()
        .u32();
        e.mem.set_f32(damage, 0.0);
        e.mem.set_u32(actor + 0xc0, killer);
        let queue = typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::task_queue::FAMILY,
            0x0087_aff0,
            crate::task_queue::interface::task_queue_interface_queue_actor_kill(
                e,
                crate::word_as(queue),
                crate::word_as(actor),
                crate::word_as(damage),
                crate::word_as(dismember)
            )
        );
    }
    true
}

// Typed from 005be4f0
/// Parses a killer reference and kills every actor in the process lists'
/// array (`Actor::Kill(killer, 0.0)` for each entry that answers true to
/// virtual slot `0x100`). The count is read again before every entry.
pub fn fn_005be4f0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([killer]) = parse_into(e, a, [0]) else {
        return false;
    };
    let mut index = 0u32;
    loop {
        let array = typed_call!(
            crate::ai::FAMILY,
            0x0071_7e50,
            crate::ai::baseprocess::fn_00717e50(e, crate::word_as(PROCESS_LISTS))
        )
        .into_ret()
        .u32();
        if index
            >= typed_call!(
                crate::process::FAMILY,
                0x005b_e5c0,
                crate::process::array::level_tail(e, crate::word_as(array), crate::word_as(0))
            )
            .into_ret()
            .u32()
        {
            break;
        }
        let array = typed_call!(
            crate::ai::FAMILY,
            0x0071_7e50,
            crate::ai::baseprocess::fn_00717e50(e, crate::word_as(PROCESS_LISTS))
        )
        .into_ret()
        .u32();
        let actor = typed_call!(
            crate::dispatch::FAMILY,
            0x0096_8670,
            crate::dispatch::refs::array_item(e, crate::word_as(array), crate::word_as(index))
        )
        .into_ret()
        .u32();
        if actor != 0 && e.vcall(actor, 0x100, &args![]).bool() {
            typed_call!(
                crate::ai::FAMILY,
                0x0089_d900,
                crate::ai::actor_p3::actor_kill(
                    e,
                    crate::word_as(actor),
                    crate::word_as(killer),
                    crate::word_as(0.0f32)
                )
            );
        }
        index += 1;
    }
    true
}

// Typed from 005be870
/// For an actor (virtual slot `0x100`): reads its value from slot
/// `0x344(player, 0)` and, when it is below the setting `011d0844`, calls
/// slot `0x460(player, setting - value)` (the difference as a float).
pub fn fn_005be870(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() || !e.vcall(a.this_obj.addr(), 0x100, &args![]).bool() {
        return true;
    }
    let object = a.this_obj.addr();
    let player = e.global::<u32>(PLAYER);
    let value = e.vcall(object, 0x344, &args![player, 0u32]).i32();
    if value < setting_value(e, SETTING_011D0844) {
        let limit = setting_value(e, SETTING_011D0844);
        let player = e.global::<u32>(PLAYER);
        e.vcall(object, 0x460, &args![player, (limit - value) as f32]);
    }
    true
}

// ==== Second batch: `005be900` up to `005c0bf0` ===================================
//
// Constants first (callees outside this part by exe address, globals,
// strings), then the helpers, then the bodies in address order.

// ---- Settings (game settings and INI settings) -------------------------------
/// `thiscall(name)` on the game setting collection ([`GAME_SETTINGS`]): the
/// setting of that name, or 0.
const GAME_SETTING_FIND: u32 = 0x004f_8a30;
/// `thiscall(name)` on an INI setting collection (`fallout shared/
/// tesscriptfunctions.cpp`): the setting of that name, or 0.
const INI_SETTING_FIND: u32 = 0x005e_02b0;
/// Getter of the second INI setting collection (loads global `011f35a0`);
/// takes no argument.
const INI_SETTINGS_FALLBACK: u32 = 0x004d_e490;
/// `thiscall` on a setting: its type code, derived from the first letter of
/// its name (`00c33090`). The commands handle 3, 5 and 6 (and 0 for INI
/// settings).
const SETTING_TYPE: u32 = 0x004f_8940;
/// `thiscall` on a setting: the address of its float value (`this + 4`, or
/// a static zero for a null `this`).
const SETTING_FLOAT_ADDRESS: u32 = 0x0040_3e20;
/// `thiscall` on a setting: the address of its byte value (`this + 4`, or a
/// static zero for a null `this`).
const SETTING_BOOL_ADDRESS: u32 = 0x0040_8d60;
/// `thiscall` on a setting: its string value, `*(this + 4)` (0 for a null
/// `this`).
const SETTING_STRING_VALUE: u32 = 0x0040_3df0;
/// `thiscall(int)` on a setting: sets its integer value.
const SETTING_SET_INT: u32 = 0x0045_ce80;
/// `thiscall(float)` on a setting: sets its float value.
const SETTING_SET_FLOAT: u32 = 0x004e_d780;
/// `thiscall(text)` on a setting: sets its string value.
const SETTING_SET_STRING: u32 = 0x005e_0190;
/// CRT `atol(text)`.
const ATOL: u32 = 0x00ec_a6d3;
/// CRT `atof(text)`: the value in `ST0`.
const ATOF: u32 = 0x00ec_a573;
/// `"GameSetting %s >> NOT FOUND"`
const MSG_GAME_NOT_FOUND: u32 = 0x0103_a350;
/// `"GameSetting %s >> UNKNOWN TYPE"`
const MSG_GAME_UNKNOWN: u32 = 0x0103_a36c;
/// `"GameSetting %s >> '%s'"`
const MSG_GAME_STRING: u32 = 0x0103_a38c;
/// `"GameSetting %s >> %.2f"`
const MSG_GAME_FLOAT: u32 = 0x0103_a3a4;
/// `"GameSetting %s >> %i"`
const MSG_GAME_INT: u32 = 0x0103_a3bc;
/// `"INISetting %s >> NOT FOUND"`
const MSG_INI_NOT_FOUND: u32 = 0x0103_a3d4;
/// `"INISetting %s >> UNKNOWN TYPE"`
const MSG_INI_UNKNOWN: u32 = 0x0103_a3f0;
/// `"INISetting %s >> '%s'"`
const MSG_INI_STRING: u32 = 0x0103_a410;
/// `"INISetting %s >> %.2f"`
const MSG_INI_FLOAT: u32 = 0x0103_a428;
/// `"INISetting %s >> %i"`
const MSG_INI_INT: u32 = 0x0103_a440;

// ---- Render options command and its helpers ----------------------------------
/// `_strnicmp(first, second, count)` (`cdecl`): 0 when equal.
const STRING_COMPARE_N_NO_CASE: u32 = 0x00ec_7ec0;
/// `cdecl() -> u32`: the render flags word `011f91d8`.
const RENDER_FLAGS_GET: u32 = 0x004b_c3e0;
/// `cdecl(flags)`: stores the render flags word `011f91d8`.
const RENDER_FLAGS_SET: u32 = 0x004b_c3d0;
/// `cdecl(selector) -> int` (`fallout shared/renderer.cpp`): the word
/// `011f91bc` for a non-zero selector, `011f91c0` for 0.
const RENDER_SETTING: u32 = 0x004d_c060;
/// `cdecl(index)` (`BSShader/bsshadermanager.cpp`): selects the shader table
/// entries of that index.
const SHADER_SET_MODE: u32 = 0x00b4_f450;
/// `cdecl()` (`BSShader/bsshadermanager.cpp`): runs a virtual call (slot
/// `0x120`) on each shader of the table at `011f9548`.
const SHADER_REFRESH: u32 = 0x00b5_57d0;
/// `cdecl(a, b)`: the smaller of two signed numbers.
const MIN_I32: u32 = 0x004a_8f20;
/// `cdecl(a, b)`: the larger of two signed numbers.
const MAX_I32: u32 = 0x0064_7b70;
/// `thiscall`, no argument (`fallout shared`, 4812 bytes), called on the
/// word at `+8` of the `TES` singleton by the `psh` option.
const PSH_ENABLE: u32 = 0x004b_af10;
/// `cdecl(value)` (`fallout shared/tes.cpp`): calls `0066b0d0` on the object
/// `011f95e8` with the value.
const PSH_DISABLE: u32 = 0x0045_1570;
/// `cdecl(index) -> list`: the pointer stored at `011f91c8 + index * 4`
/// (`fallout shared/tes.cpp`).
const SHADOW_LIST_GET: u32 = 0x0045_0b80;
/// `thiscall` on that list (`BSShader/shadowscenenode.cpp`): its first
/// usable node, or 0.
const SHADOW_LIST_FIRST: u32 = 0x00b5_afc0;
/// `thiscall` on that list: the next usable node, or 0.
const SHADOW_LIST_NEXT: u32 = 0x00b5_b010;
/// `thiscall` on a node: its byte at `+0x124` (the field `005bf800` sets;
/// the engine map names the body `MiddleHighProcess::IsCurrentWeaponGrenade`).
const NODE_FLAG: u32 = 0x008d_8220;
/// The word the `sh` option sets (a number from 0 to 3).
const GLOBAL_011F91B0: u32 = 0x011f_91b0;
/// The byte the `sc` option toggles.
const GLOBAL_011F9441: u32 = 0x011f_9441;
/// The byte the `opt` option toggles.
const GLOBAL_011AD80D: u32 = 0x011a_d80d;
/// The word the `t<number>` option sets.
const GLOBAL_011AD828: u32 = 0x011a_d828;
/// Option names `_strnicmp` compares with: `"tex"`, `"degrade"`, `"sh"`,
/// `"sc"`, `"psh"`, `"dsh"`, `"opt"`, `"alpha"`.
const OPTION_TEX: u32 = 0x0103_a478;
const OPTION_DEGRADE: u32 = 0x0103_a470;
const OPTION_SH: u32 = 0x0103_a46c;
const OPTION_SC: u32 = 0x0103_a468;
const OPTION_PSH: u32 = 0x0103_a464;
const OPTION_DSH: u32 = 0x0103_a460;
const OPTION_OPT: u32 = 0x0103_a45c;
const OPTION_ALPHA: u32 = 0x0103_a454;

// ---- Camera, tree and decal commands --------------------------------------------
/// `cdecl()`: the word stored at `011deb7c` (an object holding the camera).
const CAMERA_HOLDER: u32 = 0x0045_c670;
/// `thiscall`: the word at `this + 0xac` (the camera of the holder; the
/// engine map names the body `BSFaceGenNiNode::GetAnimationData`).
const WORD_AT_0XAC: u32 = 0x0066_29f0;
/// `thiscall`: the word at `this + 0xc` (`fallout shared/modelloader.cpp`).
const WORD_AT_0XC: u32 = 0x0043_b230;
/// `thiscall`: `this + 0xdc`, the camera's view frustum (7 words).
const CAMERA_FRUSTUM: u32 = 0x0045_bbe0;
/// `thiscall(float)`: stores the float at `this + 0xfc` (the camera's
/// far-to-near ratio).
const CAMERA_SET_RATIO: u32 = 0x0050_7700;
/// `NiCamera::SetViewFrustum` (Xbox PDB), `thiscall(frustum)`.
const CAMERA_SET_VIEW_FRUSTUM: u32 = 0x00a6_faf0;
/// `thiscall` (`fallout shared/modelloader.cpp`): the word at `this + 0xbc`.
const WORD_AT_0XBC: u32 = 0x0043_fad0;
/// `thiscall`: `this + 0x8c`, the camera's position (3 floats).
const CAMERA_POSITION: u32 = 0x0045_bb80;
/// `thiscall(out)`: writes the camera's direction (3 floats) into `out` and
/// returns `out`.
const CAMERA_DIRECTION: u32 = 0x0045_bba0;
/// `thiscall(out)` on a vector: writes the negated vector into `out` and
/// returns it.
const VECTOR_NEGATE: u32 = 0x004a_0bd0;
/// `thiscall` (`fallout shared/bgsdecalmanager.cpp`) on the 0x74-byte request
/// `005bfe90` fills in: its constructor.
const DECAL_REQUEST_CONSTRUCT: u32 = 0x004a_37b0;
/// `thiscall(request, mode, flag)` (`004a3fe0`) on the world object.
const DECAL_REQUEST_SUBMIT: u32 = 0x004a_3fe0;
/// `cdecl() -> float` in `ST0`.
const DECAL_FLOAT: u32 = 0x004a_4240;
/// `thiscall` -> float in `ST0`: the smaller bound of a range.
const RANGE_LOW: u32 = 0x004a_40a0;
/// `thiscall` -> float in `ST0`: the larger bound of a range.
const RANGE_HIGH: u32 = 0x004a_40c0;
/// `RandomFloat` (Xbox PDB), `cdecl(low, high)` -> float in `ST0`.
const RANDOM_FLOAT: u32 = 0x0047_6b70;
/// `cdecl(float)` -> float in `ST0`: wraps `00406ce0` ([`ROUND_EXPERIENCE`]).
const ROUND_FLOAT: u32 = 0x0040_6cc0;
/// `Actor::GetCurrentWeapon` (Xbox PDB), `thiscall`.
const ACTOR_GET_CURRENT_WEAPON: u32 = 0x008a_1710;
/// `thiscall` on an actor (`fallout/ai/actor.cpp`): asks the word at `+0x68`
/// (slot `0x6ec`), 0 without one.
const ACTOR_FN_008BA410: u32 = 0x008b_a410;
/// `thiscall` on an actor: its `+0x30` part's owner (`extradatalist.cpp`).
const ACTOR_OWNER_PART: u32 = 0x0041_81e0;
/// `MiddleHighProcess::GetFaceSkinnedNode` (Xbox PDB), `thiscall`: the word
/// at `this + 0x24c`.
const WEAPON_NODE: u32 = 0x008d_8ac0;
/// `thiscall(index)` (`fallout shared/bgsimpactdataset.cpp`).
const NODE_LOOKUP_BY_SLOT: u32 = 0x0058_e9d0;
/// `thiscall(0)` on a weapon (`00522ba0`).
const WEAPON_LOOKUP: u32 = 0x0052_2ba0;
/// `thiscall(index)` (`fallout shared/bgsexplosion.cpp`).
const EXPLOSION_LOOKUP: u32 = 0x004f_b7a0;
/// `LowProcess::GetSecondGenericLocation` (Xbox PDB), `thiscall`.
const SECOND_GENERIC_LOCATION: u32 = 0x0067_33e0;
/// `thiscall` on a reference: the word at `this + 0x40`.
const WORD_AT_0X40: u32 = 0x008d_6f30;
/// `ActorMover::GetPreferredMoveMode` (Xbox PDB), `thiscall` on the `TES`
/// singleton: the word at `this + 0x34`.
const WORD_AT_0X34: u32 = 0x005f_36f0;
/// The setting objects `005bfaf0` reads the defaults of its three numbers
/// from.
const SETTING_011DB200: u32 = 0x011d_b200;
const SETTING_011DB238: u32 = 0x011d_b238;
const SETTING_011DB25C: u32 = 0x011d_b25c;
/// `fallout/interface/interface.cpp`: the object `00460fb0` finds for the
/// interface manager, or 0 without one; takes no argument. `005bfaf0`
/// stores its three numbers into it.
const INTERFACE_OBJECT: u32 = 0x0070_5950;
/// `thiscall(float)` on that object (`fallout shared/bgsdecalnode.cpp`).
const INTERFACE_OBJECT_FN_004EE4B0: u32 = 0x004e_e4b0;
/// `Interface::PrintLine` (Xbox PDB), `cdecl(BSStringT by value)`: the
/// 8-byte string is two stack words and the function destroys it.
const PRINT_LINE: u32 = 0x0070_3c80;
/// `BSStringT` copy constructor (`thiscall(source)`, `004047f0`).
const BS_STRING_COPY: u32 = 0x0040_47f0;
/// `"Old values:   [ Local Trees: %f | LOD Trees: %f ]"`
const MSG_OLD_VALUES: u32 = 0x0103_a4bc;
/// `"New values:   [ Local Trees: %f | LOD Trees: %f ]"`
const MSG_NEW_VALUES: u32 = 0x0103_a488;
/// The tree mipmap bias: the local trees' value.
const TREE_MIPMAP_LOCAL: u32 = 0x011f_9484;
/// The tree mipmap bias: the LOD trees' value.
const TREE_MIPMAP_LOD: u32 = 0x011f_9480;
/// `float` `163840.0`: the far distance limit of `005bf9e0`.
const FLOAT_FAR_LIMIT: u32 = 0x0103_17c4;
/// `double` `163840.0`.
const DOUBLE_FAR_LIMIT: u32 = 0x0103_a480;
/// `double` `0.0`.
const DOUBLE_ZERO: u32 = 0x0101_2060;
/// `float` `4.0`: the upper bound of the random number `005bfe90` rounds.
const FLOAT_ROUND_RANGE: u32 = 0x0101_e570;
/// `float` `1000.0`.
const FLOAT_DECAL_1000: u32 = 0x0101_3974;
/// `float` `90.0`.
const FLOAT_DECAL_90: u32 = 0x0102_49d8;

// ---- Files, positions and angles ----------------------------------------------------
/// `TESDataHandler::GetListFile` (Xbox PDB), `thiscall(name)`.
const DATA_HANDLER_GET_LIST_FILE: u32 = 0x0046_2f40;
/// `thiscall(byte)` on the data handler (`fallout shared/tes.cpp`): stores
/// the byte at `this + 0x61d`.
const DATA_HANDLER_SET_BYTE: u32 = 0x0045_0b40;
/// `TESFile::CloseTES` (Xbox PDB), `thiscall`.
const FILE_CLOSE: u32 = 0x0047_1130;
/// `"ERR: No Filename."`
const MSG_NO_FILENAME: u32 = 0x0103_a4f0;
/// `"ERR: Could not find file '%s'."`
const MSG_FILE_NOT_FOUND: u32 = 0x0103_a504;
/// `"Closed file '%s'."`
const MSG_FILE_CLOSED: u32 = 0x0103_a524;
/// `"SCRIPTS: Script '%s' (%08X) is attempting to move reference '%s' (%08X),
/// but it cannot be moved"`
const MSG_SCRIPT_MOVE_LOG: u32 = 0x0103_a538;
/// `"%s cannot be moved."`
const MSG_CANNOT_BE_MOVED: u32 = 0x0103_a598;
/// The logging function of the scripts (`005b5e40`, `cdecl`, format first).
const SCRIPT_LOG: u32 = 0x005b_5e40;
/// `thiscall` on a reference (`fallout shared/tesobjectrefr.cpp`): whether it
/// can be moved.
const REFERENCE_CAN_BE_MOVED: u32 = 0x0057_2c80;
/// `thiscall(form id)` on the data handler: true for ids from `0xff000000`.
const IS_DYNAMIC_FORM_ID: u32 = 0x0046_9860;
/// `cdecl(task, reference, axis, amount: double)` after the queue: the task
/// queue entry point (`fallout/misc`).
const QUEUE_TASK: u32 = 0x0087_a8b0;
/// The setting object whose value (2 or more) sends the move and turn
/// commands through the task queue.
const SETTING_011C3EA4: u32 = 0x011c_3ea4;
/// Task number of "set position" in the queue.
const TASK_SET_POSITION: u32 = 0x1007;
/// Task number of "set angle" in the queue.
const TASK_SET_ANGLE: u32 = 0x1009;
/// `GetPosConditionFunction` (Xbox PDB), `cdecl(object, axis, 0, result)`.
const GET_POS_CONDITION: u32 = 0x0059_c0c0;
/// `GetStartingPosConditionFunction` (Xbox PDB), same arguments.
const GET_STARTING_POS_CONDITION: u32 = 0x0059_c230;
/// `GetAngleConditionFunction` (Xbox PDB), same arguments.
const GET_ANGLE_CONDITION: u32 = 0x0059_c170;
/// `GetStartingAngleConditionFunction` (Xbox PDB), same arguments.
const GET_STARTING_ANGLE_CONDITION: u32 = 0x0059_c2d0;
/// `thiscall` on a reference: `this + 0x24`, its rotation (3 floats).
const REFERENCE_ROTATION: u32 = 0x0043_0830;
/// `double`: the radians in one degree.
const DOUBLE_RADIANS_PER_DEGREE: u32 = 0x0102_3128;
/// `double` `6.2831855` (`2 * pi` as a float).
const DOUBLE_TWO_PI: u32 = 0x0101_ff48;
/// The object whose float at `+0xc` `0084d030` returns.
const FRAME_DATA: u32 = 0x011f_6394;
/// `thiscall`: the float at `this + 0xc` (`ST0`).
const FRAME_DATA_FLOAT: u32 = 0x0084_d030;
/// `TESObjectREFR::SetAngleOnReferenceX`, `thiscall(float)`: stores the float
/// at `this + 0x24` and calls slot `0x48(2)`.
const REFERENCE_SET_ANGLE_X: u32 = 0x0057_5770;
/// `TESObjectREFR::SetAngleOnReferenceY` (Xbox PDB), `thiscall(float)`.
const REFERENCE_SET_ANGLE_Y: u32 = 0x0057_57a0;
/// `TESObjectREFR::SetAngleOnReferenceZ`, `thiscall(float)`.
const REFERENCE_SET_ANGLE_Z: u32 = 0x0057_57d0;
/// `TESObjectREFR::GetOrientation` (Xbox PDB), `thiscall(out)`: writes the
/// 9-float orientation into `out` and returns it.
const REFERENCE_GET_ORIENTATION: u32 = 0x0056_fa00;
/// `thiscall(matrix)` on a node: copies the 9 floats to `this + 0x34`
/// (`fallout shared/modelloader.cpp`).
const NODE_SET_ORIENTATION: u32 = 0x0043_fa80;
/// `thiscall(vector)` on a node: copies the 3 floats to `this + 0x58`.
const NODE_SET_POSITION: u32 = 0x0044_0460;
/// Constructor `thiscall(float, byte, byte)` of the 12-byte update data.
const UPDATE_DATA_CONSTRUCT: u32 = 0x0043_d410;
/// `thiscall(update data)` on a node: updates it.
const NODE_UPDATE: u32 = 0x00a5_9c60;
/// Constructor of a four-float colour: `thiscall(r, g, b, a)`, returns `this`.
const COLOR_CONSTRUCT: u32 = 0x0041_4430;
/// The colour (4 floats) `005c0300` sets.
const GLOBAL_COLOR: u32 = 0x011f_a090;
/// `double` `256.0`.
const DOUBLE_256: u32 = 0x0102_31d8;
/// The 3x3 identity matrix (9 floats).
const IDENTITY_MATRIX: u32 = 0x011a_9448;
/// The zero vector (3 floats).
const ZERO_VECTOR: u32 = 0x011f_426c;
/// `NiMatrix3::MakeXRotation` (Xbox PDB), `thiscall(angle)`.
const MATRIX_MAKE_X_ROTATION: u32 = 0x0052_4ac0;
/// `NiMatrix3::MakeYRotation` (Xbox PDB), `thiscall(angle)`.
const MATRIX_MAKE_Y_ROTATION: u32 = 0x0043_f850;
/// `thiscall(angle)` (`fallout shared/bgsdecalmanager.cpp`): the rotation
/// about Z.
const MATRIX_MAKE_Z_ROTATION: u32 = 0x004a_0c90;
/// `NiMatrix3::operator*` (Xbox PDB), `thiscall(out, right)`: returns `out`.
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;

// ---- Helpers ------------------------------------------------------------------------------

/// Whether `_strnicmp(literal, text, count)` says equal.
fn starts_with_no_case(e: &mut Engine, literal: u32, text: u32, count: u32) -> bool {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_7ec0,
        crate::crt::string::strnicmp(
            e,
            crate::word_as(literal),
            crate::word_as(text),
            crate::word_as(count)
        )
    )
    .into_ret()
    .i32()
        == 0
}

/// `Interface::PrintLine` with a copy of the `BSStringT` at `string`: the
/// 8-byte copy is passed by value (two words), the callee destroys it.
fn print_line(e: &mut Engine, string: u32) {
    let copy = e.mem.alloc(8);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_47f0,
        crate::magic::methods::effectitem_query_in_order(
            e,
            crate::word_as(copy),
            crate::word_as(string)
        )
    );
    let (first, second) = (e.mem.u32(copy), e.mem.u32(copy + 4));
    e.call(PRINT_LINE, &args![first, second]);
    e.mem.free(copy);
}

/// The object `005bf8d0` and `005bf9e0` reach through the `TES` singleton:
/// `word(word(tes + 0x68) + 0x20)`.
fn tes_holder(e: &mut Engine) -> u32 {
    let tes = e.global::<u32>(TES_SINGLETON);
    let inner = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, tes));
    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, inner))
}

/// Copies `words` 32-bit words from `from` to `to`.
fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for i in 0..words {
        let value = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, value);
    }
}

/// The constructor + update the position and angle commands finish with:
/// builds the 12-byte update data (`0.0, 0, 0`) and updates the node.
fn update_node(e: &mut Engine, node: u32) {
    let data = e.mem.alloc(12);
    typed_call!(
        crate::game_update::FAMILY,
        0x0043_d410,
        crate::game_update::frame::update_data_new(
            e,
            crate::word_as(data),
            crate::word_as(0.0f32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_9c60,
        crate::scene::walk::update(e, crate::word_as(node), crate::word_as(data))
    );
    e.mem.free(data);
}

/// Calls the setter of `REFERENCE_SET_ANGLE_X/Y/Z` for the axis letter
/// (`'X'`, `'Y'`, `'Z'`; nothing for any other).
fn set_reference_angle(e: &mut Engine, reference: Ptr, axis: u8, angle: f32) {
    let setter = match axis {
        b'X' => REFERENCE_SET_ANGLE_X,
        b'Y' => REFERENCE_SET_ANGLE_Y,
        b'Z' => REFERENCE_SET_ANGLE_Z,
        _ => return,
    };
    e.call(setter, &args![reference, angle]);
}

/// The bodies of `GetPos`, `GetStartingPos`, `GetAngle` and
/// `GetStartingAngle`: parse an axis letter and forward to the condition
/// function `condition(thisObj, axis, 0, result)`.
fn get_axis_command(e: &mut Engine, a: ScriptArgs, condition: u32) -> bool {
    let Some([axis]) = parse_into(e, a, [0]) else {
        return false;
    };
    let axis = axis as u8 as i8 as i32;
    e.call(condition, &args![a.this_obj, axis, 0u32, a.result])
        .bool()
}

/// The body of `SetPos` and `SetAngle`: for a reference that cannot be moved
/// prints why (and logs the script that tried), otherwise either queues the
/// task (when the setting `011c3ea4` is above 1) or runs `base` directly.
fn move_command(
    e: &mut Engine,
    a: ScriptArgs,
    task: u32,
    base: fn(&mut Engine, Ptr, u8, f32),
    axis: u8,
    amount: f32,
) -> bool {
    if !a.this_obj.is_null()
        && !typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_2c80,
            crate::refr_3d::queries::fn_00572c80(e, crate::word_as(a.this_obj))
        )
        .into_ret()
        .bool()
    {
        if echo_enabled(e) {
            let name = e.vcall(a.this_obj.addr(), 0x130, &args![]).u32();
            console_print(e, &args![MSG_CANNOT_BE_MOVED, name]);
        }
        let script_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, a.script_obj));
        let data_handler = e.global::<u32>(DATA_HANDLER);
        if !typed_call!(
            crate::save::FAMILY,
            0x0046_9860,
            crate::save::refs::is_created_id(
                e,
                crate::word_as(data_handler),
                crate::word_as(script_id)
            )
        )
        .into_ret()
        .bool()
        {
            let reference_id =
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, a.this_obj));
            let reference_name = e.vcall(a.this_obj.addr(), 0x130, &args![]).u32();
            let script_id =
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, a.script_obj));
            let script_name = e.vcall(a.script_obj.addr(), 0x130, &args![]).u32();
            e.call(
                SCRIPT_LOG,
                &args![
                    MSG_SCRIPT_MOVE_LOG,
                    script_name,
                    script_id,
                    reference_name,
                    reference_id
                ],
            );
        }
        return true;
    }
    if setting_value(e, SETTING_011C3EA4) > 1 {
        let queue = typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        )
        .into_ret()
        .u32();
        e.call(
            QUEUE_TASK,
            &args![queue, task, a.this_obj, axis as i8 as i32, amount as f64],
        );
    } else {
        base(e, a.this_obj, axis, amount);
    }
    true
}

// Typed from 005be900
// ---- Settings: reading and writing ------------------------------------------------

/// Console command that reads a game setting: parses its name (up to 512
/// characters), stores `0.0` in the result first (also when the parse
/// fails), looks the setting up in the game setting collection and, for
/// integer (3) and float (5) settings, stores the value in the result. When
/// commands echo, prints `GameSetting <name> >> <value>` (or `NOT FOUND`,
/// the string value for type 6, `UNKNOWN TYPE`).
pub fn fn_005be900(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    let name = e.mem.alloc(TEXT_PARAMETER_SIZE);
    let ok = parse(e, a, &[name]);
    if ok {
        let collection = typed_call!(
            crate::magic::FAMILY,
            0x0040_4a70,
            crate::magic::methods::effectitem_read_global(e)
        )
        .addr();
        let setting = typed_call!(
            crate::forms::FAMILY,
            0x004f_8a30,
            crate::forms::unplaced_a_004::addon_map_lookup_value(
                e,
                crate::word_as(collection),
                crate::word_as(name)
            )
        )
        .into_ret()
        .u32();
        if setting == 0 {
            if echo_enabled(e) {
                // The extra argument is what the null setting answers.
                let value = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3df0,
                    crate::game_update::readers::setting_string(e, crate::word_as(setting))
                )
                .into_ret()
                .u32();
                console_print(e, &args![MSG_GAME_NOT_FOUND, name, value]);
            }
        } else {
            match typed_call!(
                crate::dispatch::FAMILY,
                0x004f_8940,
                crate::dispatch::misc_018::fn_004f8940(e, crate::word_as(setting))
            )
            .into_ret()
            .u32()
            {
                3 => {
                    let address = typed_call!(
                        crate::multibound::FAMILY,
                        0x0043_d4d0,
                        crate::multibound::getters::setting_value(e, crate::word_as(setting))
                    )
                    .into_ret()
                    .u32();
                    let value = e.mem.i32(address);
                    e.mem.set_f64(a.result.addr(), value as f64);
                    if echo_enabled(e) {
                        let address = typed_call!(
                            crate::multibound::FAMILY,
                            0x0043_d4d0,
                            crate::multibound::getters::setting_value(e, crate::word_as(setting))
                        )
                        .into_ret()
                        .u32();
                        let value = e.mem.u32(address);
                        let setting_name =
                            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, setting));
                        console_print(e, &args![MSG_GAME_INT, setting_name, value]);
                    }
                }
                5 => {
                    let address = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3e20,
                        crate::game_update::readers::setting_float(e, crate::word_as(setting))
                    )
                    .into_ret()
                    .u32();
                    let value = e.mem.f32(address);
                    e.mem.set_f64(a.result.addr(), value as f64);
                    if echo_enabled(e) {
                        let address = typed_call!(
                            crate::game_update::FAMILY,
                            0x0040_3e20,
                            crate::game_update::readers::setting_float(e, crate::word_as(setting))
                        )
                        .into_ret()
                        .u32();
                        let value = e.mem.f32(address);
                        let setting_name =
                            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, setting));
                        console_print(e, &args![MSG_GAME_FLOAT, setting_name, value as f64]);
                    }
                }
                6 => {
                    if echo_enabled(e) {
                        let value = typed_call!(
                            crate::game_update::FAMILY,
                            0x0040_3df0,
                            crate::game_update::readers::setting_string(e, crate::word_as(setting))
                        )
                        .into_ret()
                        .u32();
                        let setting_name =
                            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, setting));
                        console_print(e, &args![MSG_GAME_STRING, setting_name, value]);
                    }
                }
                _ => {
                    if echo_enabled(e) {
                        let setting_name =
                            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, setting));
                        console_print(e, &args![MSG_GAME_UNKNOWN, setting_name]);
                    }
                }
            }
        }
    }
    e.mem.free(name);
    ok
}

// Typed from 005beb00
/// Console command that sets a game setting: parses a name and a value
/// (both texts of up to 512 characters), looks the setting up and stores the
/// value by type (integer 3 through `atol`, float 5 through `atof`, string
/// 6); echoes the new value when commands echo. A missing setting and an
/// unknown type are always reported.
pub fn fn_005beb00(e: &mut Engine, a: ScriptArgs) -> bool {
    let name = e.mem.alloc(TEXT_PARAMETER_SIZE);
    let value_text = e.mem.alloc(TEXT_PARAMETER_SIZE);
    let ok = parse(e, a, &[name, value_text]);
    if ok {
        let collection = typed_call!(
            crate::magic::FAMILY,
            0x0040_4a70,
            crate::magic::methods::effectitem_read_global(e)
        )
        .addr();
        let setting = typed_call!(
            crate::forms::FAMILY,
            0x004f_8a30,
            crate::forms::unplaced_a_004::addon_map_lookup_value(
                e,
                crate::word_as(collection),
                crate::word_as(name)
            )
        )
        .into_ret()
        .u32();
        if setting == 0 {
            console_print(e, &args![MSG_GAME_NOT_FOUND, name]);
        } else {
            match typed_call!(
                crate::dispatch::FAMILY,
                0x004f_8940,
                crate::dispatch::misc_018::fn_004f8940(e, crate::word_as(setting))
            )
            .into_ret()
            .u32()
            {
                3 => {
                    let number = typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_a6d3,
                        crate::crt::str2::atol(e, crate::word_as(value_text))
                    )
                    .into_ret()
                    .i32();
                    typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_ce80,
                        crate::game_update::tes_settings::set_word_4_through(
                            e,
                            crate::word_as(setting),
                            crate::word_as(number)
                        )
                    );
                    if echo_enabled(e) {
                        let address = typed_call!(
                            crate::multibound::FAMILY,
                            0x0043_d4d0,
                            crate::multibound::getters::setting_value(e, crate::word_as(setting))
                        )
                        .into_ret()
                        .u32();
                        let value = e.mem.u32(address);
                        let setting_name =
                            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, setting));
                        console_print(e, &args![MSG_GAME_INT, setting_name, value]);
                    }
                }
                5 => {
                    let number = typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_a573,
                        crate::crt::str2::atof(e, crate::word_as(value_text))
                    )
                    .into_ret()
                    .f64() as f32;
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004e_d780,
                        crate::cell_refs::lifecycle::teswater_query_setting_store_float(
                            e,
                            crate::word_as(setting),
                            crate::word_as(number)
                        )
                    );
                    if echo_enabled(e) {
                        let address = typed_call!(
                            crate::game_update::FAMILY,
                            0x0040_3e20,
                            crate::game_update::readers::setting_float(e, crate::word_as(setting))
                        )
                        .into_ret()
                        .u32();
                        let value = e.mem.f32(address);
                        let setting_name =
                            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, setting));
                        console_print(e, &args![MSG_GAME_FLOAT, setting_name, value as f64]);
                    }
                }
                6 => {
                    typed_call!(
                        crate::scripts::FAMILY,
                        0x005e_0190,
                        crate::scripts::lifecycle::tesscriptfunctions_query_message_set_text(
                            e,
                            crate::word_as(setting),
                            crate::word_as(value_text)
                        )
                    );
                    if echo_enabled(e) {
                        let value = typed_call!(
                            crate::game_update::FAMILY,
                            0x0040_3df0,
                            crate::game_update::readers::setting_string(e, crate::word_as(setting))
                        )
                        .into_ret()
                        .u32();
                        let setting_name =
                            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, setting));
                        console_print(e, &args![MSG_GAME_STRING, setting_name, value]);
                    }
                }
                _ => console_print(e, &args![MSG_GAME_UNKNOWN, name]),
            }
        }
    }
    e.mem.free(value_text);
    e.mem.free(name);
    ok
}

/// The INI setting `name` of the two INI setting collections (the second is
/// asked when the first has none), or 0.
fn find_ini_setting(e: &mut Engine, name: u32) -> u32 {
    let collection = typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_f560,
        crate::cell_refs::operations::modelloader_read_global_5(e)
    )
    .addr();
    let mut setting = typed_call!(
        crate::scripts::FAMILY,
        0x005e_02b0,
        crate::scripts::command_queries::find_entry(
            e,
            crate::word_as(collection),
            crate::word_as(name)
        )
    )
    .into_ret()
    .u32();
    if setting == 0 {
        let fallback = typed_call!(
            crate::forms::FAMILY,
            0x004d_e490,
            crate::forms::operations::ini_pref_setting_collection_read_global(e)
        )
        .addr();
        setting = typed_call!(
            crate::scripts::FAMILY,
            0x005e_02b0,
            crate::scripts::command_queries::find_entry(
                e,
                crate::word_as(fallback),
                crate::word_as(name)
            )
        )
        .into_ret()
        .u32();
    }
    setting
}

// Typed from 005becf0
/// Console command that reads an INI setting: parses its name, looks it up
/// in the INI setting collection and then in the second one, and prints
/// `INISetting <name> >> <value>` by type (0 boolean, 3 integer, 5 float, 6
/// string), `UNKNOWN TYPE` or `NOT FOUND`. Prints whether or not commands
/// echo.
pub fn fn_005becf0(e: &mut Engine, a: ScriptArgs) -> bool {
    let name = e.mem.alloc(TEXT_PARAMETER_SIZE);
    let ok = parse(e, a, &[name]);
    if ok {
        let setting = find_ini_setting(e, name);
        if setting == 0 {
            console_print(e, &args![MSG_INI_NOT_FOUND, name]);
        } else {
            match typed_call!(
                crate::dispatch::FAMILY,
                0x004f_8940,
                crate::dispatch::misc_018::fn_004f8940(e, crate::word_as(setting))
            )
            .into_ret()
            .u32()
            {
                0 => {
                    let address = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_8d60,
                        crate::game_update::readers::setting_byte(e, crate::word_as(setting))
                    )
                    .into_ret()
                    .u32();
                    let value = e.mem.u8(address) != 0;
                    console_print(e, &args![MSG_INI_INT, name, value]);
                }
                3 => {
                    let address = typed_call!(
                        crate::multibound::FAMILY,
                        0x0043_d4d0,
                        crate::multibound::getters::setting_value(e, crate::word_as(setting))
                    )
                    .into_ret()
                    .u32();
                    let value = e.mem.u32(address);
                    console_print(e, &args![MSG_INI_INT, name, value]);
                }
                5 => {
                    let address = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3e20,
                        crate::game_update::readers::setting_float(e, crate::word_as(setting))
                    )
                    .into_ret()
                    .u32();
                    let value = e.mem.f32(address);
                    console_print(e, &args![MSG_INI_FLOAT, name, value as f64]);
                }
                6 => {
                    let address = typed_call!(
                        crate::multibound::FAMILY,
                        0x0043_d4d0,
                        crate::multibound::getters::setting_value(e, crate::word_as(setting))
                    )
                    .into_ret()
                    .u32();
                    let value = e.mem.u32(address);
                    console_print(e, &args![MSG_INI_STRING, name, value]);
                }
                _ => console_print(e, &args![MSG_INI_UNKNOWN, name]),
            }
        }
    }
    e.mem.free(name);
    ok
}

// Typed from 005bee90
/// Console command that sets an INI setting: parses a name and a value text,
/// finds the setting as `005becf0` does and stores the value by type
/// (boolean 0 and integer 3 through `atol`, float 5 through `atof`, string
/// 6), echoing the new value when commands echo. A missing setting and an
/// unknown type are always reported.
pub fn fn_005bee90(e: &mut Engine, a: ScriptArgs) -> bool {
    let name = e.mem.alloc(TEXT_PARAMETER_SIZE);
    let value_text = e.mem.alloc(TEXT_PARAMETER_SIZE);
    let ok = parse(e, a, &[name, value_text]);
    if ok {
        let setting = find_ini_setting(e, name);
        if setting == 0 {
            console_print(e, &args![MSG_INI_NOT_FOUND, name]);
        } else {
            match typed_call!(
                crate::dispatch::FAMILY,
                0x004f_8940,
                crate::dispatch::misc_018::fn_004f8940(e, crate::word_as(setting))
            )
            .into_ret()
            .u32()
            {
                0 => {
                    let number = typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_a6d3,
                        crate::crt::str2::atol(e, crate::word_as(value_text))
                    )
                    .into_ret()
                    .i32();
                    typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_ce80,
                        crate::game_update::tes_settings::set_word_4_through(
                            e,
                            crate::word_as(setting),
                            crate::word_as(number)
                        )
                    );
                    if echo_enabled(e) {
                        let address = typed_call!(
                            crate::game_update::FAMILY,
                            0x0040_8d60,
                            crate::game_update::readers::setting_byte(e, crate::word_as(setting))
                        )
                        .into_ret()
                        .u32();
                        let value = e.mem.u8(address) != 0;
                        console_print(e, &args![MSG_INI_INT, name, value]);
                    }
                }
                3 => {
                    let number = typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_a6d3,
                        crate::crt::str2::atol(e, crate::word_as(value_text))
                    )
                    .into_ret()
                    .i32();
                    typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_ce80,
                        crate::game_update::tes_settings::set_word_4_through(
                            e,
                            crate::word_as(setting),
                            crate::word_as(number)
                        )
                    );
                    if echo_enabled(e) {
                        let address = typed_call!(
                            crate::multibound::FAMILY,
                            0x0043_d4d0,
                            crate::multibound::getters::setting_value(e, crate::word_as(setting))
                        )
                        .into_ret()
                        .u32();
                        let value = e.mem.u32(address);
                        console_print(e, &args![MSG_INI_INT, name, value]);
                    }
                }
                5 => {
                    let number = typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_a573,
                        crate::crt::str2::atof(e, crate::word_as(value_text))
                    )
                    .into_ret()
                    .f64() as f32;
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004e_d780,
                        crate::cell_refs::lifecycle::teswater_query_setting_store_float(
                            e,
                            crate::word_as(setting),
                            crate::word_as(number)
                        )
                    );
                    if echo_enabled(e) {
                        let address = typed_call!(
                            crate::game_update::FAMILY,
                            0x0040_3e20,
                            crate::game_update::readers::setting_float(e, crate::word_as(setting))
                        )
                        .into_ret()
                        .u32();
                        let value = e.mem.f32(address);
                        console_print(e, &args![MSG_INI_FLOAT, name, value as f64]);
                    }
                }
                6 => {
                    typed_call!(
                        crate::scripts::FAMILY,
                        0x005e_0190,
                        crate::scripts::lifecycle::tesscriptfunctions_query_message_set_text(
                            e,
                            crate::word_as(setting),
                            crate::word_as(value_text)
                        )
                    );
                    if echo_enabled(e) {
                        let address = typed_call!(
                            crate::multibound::FAMILY,
                            0x0043_d4d0,
                            crate::multibound::getters::setting_value(e, crate::word_as(setting))
                        )
                        .into_ret()
                        .u32();
                        let value = e.mem.u32(address);
                        console_print(e, &args![MSG_INI_STRING, name, value]);
                    }
                }
                _ => console_print(e, &args![MSG_INI_UNKNOWN, name]),
            }
        }
    }
    e.mem.free(value_text);
    e.mem.free(name);
    ok
}

/// The part of the `1` and `4` options that depends on the text being a
/// single character: marks bits `0xe` and, when `004dc060(0)` is at least 2,
/// `0x20` of `mask`.
fn single_character_flags(e: &mut Engine, text: u32, mask: &mut u16) {
    if typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(text))
    )
    .into_ret()
    .u32()
        == 1
    {
        *mask |= 0x0e;
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c060,
            crate::cell_refs::methods::renderer_get_value_when_set(e, crate::word_as(0u32))
        )
        .into_ret()
        .i32()
            >= 2
        {
            *mask |= 0x20;
        }
    }
}

/// The body of `005bf130` after the parameter parse: acts on the option text
/// and finishes with the flags in `mask` (`004bc3d0`) unless the option
/// returns early.
fn render_option(e: &mut Engine, this_obj: Ptr, text: u32) {
    let mut mask: u16 = 0;
    match e.mem.u8(text) {
        b'1' => {
            mask = 1;
            typed_call!(
                crate::draw::FAMILY,
                0x00b4_f450,
                crate::draw::own::select_shader_mode(e, crate::word_as(0u32))
            );
            typed_call!(
                crate::scripts::FAMILY,
                0x005b_f7f0,
                crate::scripts::fields::tesscriptfunctions_write_global_u32(
                    e,
                    crate::word_as(0u32)
                )
            );
            single_character_flags(e, text, &mut mask);
        }
        b'2' => {
            mask = 1;
            typed_call!(
                crate::scripts::FAMILY,
                0x005b_f7f0,
                crate::scripts::fields::tesscriptfunctions_write_global_u32(
                    e,
                    crate::word_as(1u32)
                )
            );
        }
        b'3' => {
            mask = 1;
            typed_call!(
                crate::scripts::FAMILY,
                0x005b_f7f0,
                crate::scripts::fields::tesscriptfunctions_write_global_u32(
                    e,
                    crate::word_as(2u32)
                )
            );
        }
        b'4' => {
            mask = 1;
            typed_call!(
                crate::draw::FAMILY,
                0x00b4_f450,
                crate::draw::own::select_shader_mode(e, crate::word_as(3u32))
            );
            typed_call!(
                crate::scripts::FAMILY,
                0x005b_f7f0,
                crate::scripts::fields::tesscriptfunctions_write_global_u32(
                    e,
                    crate::word_as(0u32)
                )
            );
            single_character_flags(e, text, &mut mask);
        }
        b'5' => {}
        _ => {
            if starts_with_no_case(e, OPTION_TEX, text, 3) {
                mask = 1;
                typed_call!(
                    crate::scripts::FAMILY,
                    0x005b_f7f0,
                    crate::scripts::fields::tesscriptfunctions_write_global_u32(
                        e,
                        crate::word_as(4u32)
                    )
                );
            } else if starts_with_no_case(e, OPTION_DEGRADE, text, 7) {
                mask = 1;
                typed_call!(
                    crate::scripts::FAMILY,
                    0x005b_f7f0,
                    crate::scripts::fields::tesscriptfunctions_write_global_u32(
                        e,
                        crate::word_as(5u32)
                    )
                );
            } else if starts_with_no_case(e, OPTION_SH, text, 2) {
                if e.mem.u8(text + 2) == 0 {
                    let enabled = engine_core::typed_call!(
                        crate::scripts::FAMILY,
                        0x005b_f7b0,
                        crate::scripts::methods::tesscriptfunctions_read_global_2(e)
                    );
                    typed_call!(
                        crate::scripts::FAMILY,
                        0x005b_f770,
                        crate::scripts::methods::tesscriptfunctions_clear_render_flags(
                            e,
                            crate::word_as(!enabled as u8)
                        )
                    );
                    mask = typed_call!(
                        crate::forms::FAMILY,
                        0x004b_c3e0,
                        crate::forms::fields::read_global_u32_1(e)
                    )
                    .into_ret()
                    .u16();
                    if mask & 0x80 == 0 {
                        mask |= 0x80;
                    } else {
                        mask &= !0x80;
                    }
                } else {
                    let mut level = e.mem.i8(text + 2) as i32 - 0x30;
                    if level == 1 || level == 2 {
                        level = 3;
                    }
                    let smaller = typed_call!(
                        crate::forms::FAMILY,
                        0x004a_8f20,
                        crate::forms::methods::object_get_2(
                            e,
                            crate::word_as(3i32),
                            crate::word_as(level)
                        )
                    )
                    .into_ret()
                    .i32();
                    let level = typed_call!(
                        crate::forms::FAMILY,
                        0x0064_7b70,
                        crate::forms::methods::object_get_3(
                            e,
                            crate::word_as(0i32),
                            crate::word_as(smaller)
                        )
                    )
                    .into_ret()
                    .u32();
                    e.set_global(GLOBAL_011F91B0, level);
                    typed_call!(
                        crate::shader::FAMILY,
                        0x00b5_57d0,
                        crate::shader::manager::refresh_shaders(e)
                    );
                    mask = typed_call!(
                        crate::forms::FAMILY,
                        0x004b_c3e0,
                        crate::forms::fields::read_global_u32_1(e)
                    )
                    .into_ret()
                    .u16();
                    mask |= 0x80;
                }
            } else if starts_with_no_case(e, OPTION_SC, text, 2) {
                let value = e.global::<u8>(GLOBAL_011F9441);
                e.set_global(GLOBAL_011F9441, (value == 0) as u8);
                mask = typed_call!(
                    crate::forms::FAMILY,
                    0x004b_c3e0,
                    crate::forms::fields::read_global_u32_1(e)
                )
                .into_ret()
                .u16();
            } else if starts_with_no_case(e, OPTION_PSH, text, 2) {
                let flags = typed_call!(
                    crate::forms::FAMILY,
                    0x004b_c3e0,
                    crate::forms::fields::read_global_u32_1(e)
                )
                .into_ret()
                .u32();
                if flags & 0x20 == 0 {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x005b_f840,
                        crate::dispatch::forward::tesscriptfunctions_forward_renderer_set_byte(
                            e,
                            crate::word_as(1u8)
                        )
                    );
                    let tes = e.global::<u32>(TES_SINGLETON);
                    let target = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, tes));
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004b_af10,
                        crate::forms::run_004baf10::fn_004baf10(e, crate::word_as(target))
                    );
                    let current = typed_call!(
                        crate::forms::FAMILY,
                        0x004b_c3e0,
                        crate::forms::fields::read_global_u32_1(e)
                    )
                    .into_ret()
                    .u16();
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004b_c3d0,
                        crate::forms::fields::write_global_u32_1(
                            e,
                            crate::word_as((current | 0x20) as u32)
                        )
                    );
                } else {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x005b_f840,
                        crate::dispatch::forward::tesscriptfunctions_forward_renderer_set_byte(
                            e,
                            crate::word_as(0u8)
                        )
                    );
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0045_1570,
                        crate::dispatch::forward::tes_forward(e, crate::word_as(0u32))
                    );
                    let current = typed_call!(
                        crate::forms::FAMILY,
                        0x004b_c3e0,
                        crate::forms::fields::read_global_u32_1(e)
                    )
                    .into_ret()
                    .u16();
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004b_c3d0,
                        crate::forms::fields::write_global_u32_1(
                            e,
                            crate::word_as((current & !0x20) as u32)
                        )
                    );
                }
                return;
            } else if e.mem.u8(text) == b't' {
                let value = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_a6d3,
                    crate::crt::str2::atol(e, crate::word_as(text + 1))
                )
                .into_ret()
                .u32();
                e.set_global(GLOBAL_011AD828, value);
            } else if starts_with_no_case(e, OPTION_DSH, text, 3) {
                if !this_obj.is_null() {
                    let list = typed_call!(
                        crate::multibound::FAMILY,
                        0x0045_0b80,
                        crate::multibound::getters::shadow_scene_node(e, crate::word_as(0u32))
                    )
                    .into_ret()
                    .u32();
                    let mut node = typed_call!(
                        crate::setup::FAMILY,
                        0x00b5_afc0,
                        crate::setup::lists::first_shadow_light(e, crate::word_as(list))
                    )
                    .into_ret()
                    .u32();
                    while node != 0 {
                        let node_value = typed_call!(
                            crate::scripts::FAMILY,
                            0x005b_f820,
                            crate::scripts::methods::tesscriptfunctions_get_step(
                                e,
                                crate::word_as(Ptr::<()>::new(node))
                            )
                        )
                        .into_ret()
                        .u32();
                        let object_value = e.vcall(this_obj.addr(), 0x1d0, &args![]).u32();
                        if node_value == object_value {
                            let flag = typed_call!(
                                crate::ai::FAMILY,
                                0x008d_8220,
                                crate::ai::fields::middle_high_process_is_current_weapon_grenade(
                                    e,
                                    crate::word_as(node)
                                )
                            )
                            .into_ret()
                            .bool();
                            typed_call!(
                                crate::scripts::FAMILY,
                                0x005b_f800,
                                crate::scripts::fields::tesscriptfunctions_write_u8_at_124(
                                    e,
                                    crate::word_as(Ptr::<()>::new(node)),
                                    crate::word_as(!flag as u8)
                                )
                            );
                        }
                        node = typed_call!(
                            crate::setup::FAMILY,
                            0x00b5_b010,
                            crate::setup::lists::next_shadow_light(e, crate::word_as(list))
                        )
                        .into_ret()
                        .u32();
                    }
                }
                return;
            } else if starts_with_no_case(e, OPTION_OPT, text, 3) {
                let value = e.global::<u8>(GLOBAL_011AD80D);
                e.set_global(GLOBAL_011AD80D, (value == 0) as u8);
                mask = typed_call!(
                    crate::forms::FAMILY,
                    0x004b_c3e0,
                    crate::forms::fields::read_global_u32_1(e)
                )
                .into_ret()
                .u16();
                mask |= 0x100;
            } else if starts_with_no_case(e, OPTION_ALPHA, text, 5) {
                return;
            }
        }
    }
    // The characters after the first select further bits.
    if e.mem.u8(text + 1) == b'1' {
        mask |= 2;
    }
    if e.mem.u8(text + 2) == b'1' {
        mask |= 4;
    }
    if e.mem.u8(text + 3) == b'1' {
        mask |= 8;
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c060,
        crate::cell_refs::methods::renderer_get_value_when_set(e, crate::word_as(0u32))
    )
    .into_ret()
    .i32()
        >= 2
        && e.mem.u8(text + 4) != b'0'
    {
        mask |= 0x20;
    }
    typed_call!(
        crate::forms::FAMILY,
        0x004b_c3d0,
        crate::forms::fields::write_global_u32_1(e, crate::word_as(mask as u32))
    );
}

// Typed from 005bf130
/// The render options console command: parses a text (up to 512 characters)
/// and acts on it. A first character `1` to `5` selects a shader mode (`1`
/// and `4` also set the shader table through `00b4f450`), `tex`, `degrade`,
/// `sh` (toggle, or `sh<digit>` for a level 0 to 3), `sc`, `psh`, `t<number>`,
/// `dsh` (clears the flag of the shadow nodes of the command's reference),
/// `opt` and `alpha` are the named options; characters 2 to 5 of the text
/// add bits to the flags word, which is stored through `004bc3d0`
/// (`psh`, `dsh` and `alpha` leave without). True whenever the parameters
/// parse.
pub fn fn_005bf130(e: &mut Engine, a: ScriptArgs) -> bool {
    let text = e.mem.alloc(TEXT_PARAMETER_SIZE);
    let ok = parse(e, a, &[text]);
    if ok {
        render_option(e, a.this_obj, text);
    }
    e.mem.free(text);
    ok
}

// Typed from 005bf8d0
// ---- Small accessors and the screen-position commands ---------------------------------

/// Parses two integers (default 0). When the object reached through the
/// `TES` singleton (`word(word(word(tes + 0x68) + 0x20) + 0xc)`) exists,
/// stores them as floats at its `+0x2c`/`+0x30` ([`fn_005bf9a0`]) and sets
/// the byte at `+0x18` of the holder to "both zero" ([`fn_005bf9c0`]).
pub fn fn_005bf8d0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([x, y]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    let holder = tes_holder(e);
    let target = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, crate::word_as(holder))
    )
    .addr();
    if target != 0 {
        let both_zero = x == 0 && y == 0;
        let holder = tes_holder(e);
        typed_call!(
            crate::scripts::FAMILY,
            0x005b_f9c0,
            crate::scripts::fields::tesscriptfunctions_write_u8_at_18(
                e,
                crate::word_as(Ptr::<()>::new(holder)),
                crate::word_as(both_zero as u8)
            )
        );
        typed_call!(
            crate::scripts::FAMILY,
            0x005b_f9a0,
            crate::scripts::methods::tesscriptfunctions_initialize_step(
                e,
                crate::word_as(Ptr::<()>::new(target)),
                crate::word_as(x as i32 as f32),
                crate::word_as(y as i32 as f32)
            )
        );
    }
    true
}

// Typed from 005bf9e0
/// Parses a distance (default 0.0) and sets the camera's far plane to it:
/// a distance of 0 or less becomes `163840.0` and sets the holder's flag
/// byte ([`fn_005bf9c0`]) to 1, a distance above `163840.0` is limited to
/// it. When the camera exists and its far distance differs, the far
/// distance, the far-to-near ratio (`0x507700`) and the view frustum
/// (`NiCamera::SetViewFrustum`) are updated and the holder's flag byte is
/// stored. True whenever the parameter parses.
pub fn fn_005bf9e0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([bits]) = parse_into(e, a, [0]) else {
        return false;
    };
    let mut distance = f32::from_bits(bits);
    let mut at_limit = 0u8;
    let limit = e.global::<f32>(FLOAT_FAR_LIMIT);
    if distance as f64 <= e.global::<f64>(DOUBLE_ZERO) {
        distance = limit;
        at_limit = 1;
    } else if distance as f64 > e.global::<f64>(DOUBLE_FAR_LIMIT) {
        distance = limit;
    }
    let holder = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    )
    .into_ret()
    .u32();
    let camera = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(holder))
    )
    .into_ret()
    .u32();
    if camera != 0 {
        let source = typed_call!(
            crate::draw::FAMILY,
            0x0045_bbe0,
            crate::draw::packet::camera_port(e, crate::word_as(camera))
        )
        .into_ret()
        .u32();
        let frustum = e.mem.alloc(0x1c);
        copy_words(e, source, frustum, 7);
        let near = e.mem.f32(frustum + 0x10);
        if e.mem.f32(frustum + 0x14) != distance {
            e.mem.set_f32(frustum + 0x14, distance);
            let ratio = (distance as f64 / near as f64) as f32;
            typed_call!(
                crate::forms::FAMILY,
                0x0050_7700,
                crate::forms::unplaced_a_004::set_float_fc(
                    e,
                    crate::word_as(camera),
                    crate::word_as(ratio)
                )
            );
            typed_call!(
                crate::culling::FAMILY,
                0x00a6_faf0,
                crate::culling::camera::set_view_frustum(
                    e,
                    crate::word_as(camera),
                    crate::word_as(frustum)
                )
            );
            let holder = tes_holder(e);
            typed_call!(
                crate::scripts::FAMILY,
                0x005b_f9c0,
                crate::scripts::fields::tesscriptfunctions_write_u8_at_18(
                    e,
                    crate::word_as(Ptr::<()>::new(holder)),
                    crate::word_as(at_limit)
                )
            );
        }
        e.mem.free(frustum);
    }
    true
}

// Typed from 005bfaf0
/// Parses three floats whose defaults are the values of the settings
/// `011db200`, `011db238` and `011db25c` (read before the parse, and a
/// fourth word the command does not use) and hands them to the interface
/// object: the first through `005bfbb0`, the second through `005bfbd0`, the
/// third through `004ee4b0`. Returns whether the parse succeeded.
pub fn fn_005bfaf0(e: &mut Engine, a: ScriptArgs) -> bool {
    let mut defaults = [0u32; 4];
    for (slot, setting) in
        defaults
            .iter_mut()
            .zip([SETTING_011DB200, SETTING_011DB238, SETTING_011DB25C])
    {
        let address = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(setting))
        )
        .into_ret()
        .u32();
        *slot = e.mem.u32(address);
    }
    let Some([first, second, third, _unused]) = parse_into(e, a, defaults) else {
        return false;
    };
    let object = e.call(INTERFACE_OBJECT, &args![]).u32();
    typed_call!(
        crate::scripts::FAMILY,
        0x005b_fbb0,
        crate::scripts::fields::tesscriptfunctions_write_f32_at_58(
            e,
            crate::word_as(Ptr::<()>::new(object)),
            crate::word_as(f32::from_bits(first))
        )
    );
    let object = e.call(INTERFACE_OBJECT, &args![]).u32();
    typed_call!(
        crate::scripts::FAMILY,
        0x005b_fbd0,
        crate::scripts::fields::tesscriptfunctions_write_f32_at_60(
            e,
            crate::word_as(Ptr::<()>::new(object)),
            crate::word_as(f32::from_bits(second))
        )
    );
    let object = e.call(INTERFACE_OBJECT, &args![]).u32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x004e_e4b0,
        crate::dispatch::decal_node::set_property_float(
            e,
            crate::word_as(object),
            crate::word_as(f32::from_bits(third))
        )
    );
    true
}

// Typed from 005bfbf0
/// `Script::SetTreeMipmapBias` (Xbox PDB): parses two floats (defaults: the
/// current values of `011f9484`, the local trees, and `011f9480`, the LOD
/// trees), prints the old values (`Old values:   [ Local Trees: %f | LOD
/// Trees: %f ]`), stores the new ones and prints them. The output goes
/// through a `BSStringT` formatted by `00406f60` and printed by
/// `Interface::PrintLine`. The compiler's exception-unwinding frame is not
/// translated.
pub fn script_set_tree_mipmap_bias(e: &mut Engine, a: ScriptArgs) -> bool {
    let local = e.global::<u32>(TREE_MIPMAP_LOCAL);
    let lod = e.global::<u32>(TREE_MIPMAP_LOD);
    let Some([new_local, new_lod]) = parse_into(e, a, [local, lod]) else {
        return false;
    };
    let old_lod = e.global::<f32>(TREE_MIPMAP_LOD);
    let old_local = e.global::<f32>(TREE_MIPMAP_LOCAL);
    let string = e.mem.alloc(8);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(string))
    );
    e.call(
        BS_STRING_FORMAT,
        &args![string, MSG_OLD_VALUES, old_local as f64, old_lod as f64],
    );
    print_line(e, string);
    e.set_global(TREE_MIPMAP_LOD, new_lod);
    e.set_global(TREE_MIPMAP_LOCAL, new_local);
    e.call(
        BS_STRING_FORMAT,
        &args![
            string,
            MSG_NEW_VALUES,
            f32::from_bits(new_local) as f64,
            f32::from_bits(new_lod) as f64
        ],
    );
    print_line(e, string);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(string))
    );
    e.mem.free(string);
    true
}

// Typed from 005bfd50
/// `Script::ForceCloseFile` (Xbox PDB): parses a file name (up to 512
/// characters) and, when commands echo, reports `ERR: No Filename.` for an
/// empty one; otherwise looks the file up in the data handler
/// (`TESDataHandler::GetListFile`) and closes it (`TESFile::CloseTES`)
/// between two `0x61d` byte stores of the data handler (1, then 0), or
/// reports that it was not found. True whenever the parameter parses.
pub fn script_force_close_file(e: &mut Engine, a: ScriptArgs) -> bool {
    let name = e.mem.alloc(TEXT_PARAMETER_SIZE);
    e.mem.set_u8(name, 0);
    let ok = parse(e, a, &[name]);
    if ok {
        if e.mem.i8(name) != 0 {
            let data_handler = e.global::<u32>(DATA_HANDLER);
            let file = typed_call!(
                crate::forms::FAMILY,
                0x0046_2f40,
                crate::forms::record_values::tes_data_handler_get_list_file(
                    e,
                    crate::word_as(data_handler),
                    crate::word_as(name)
                )
            )
            .addr();
            if file != 0 {
                let data_handler = e.global::<u32>(DATA_HANDLER);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_0b40,
                    crate::cell_refs::fields::tes_write_u8_at_61d(
                        e,
                        crate::word_as(data_handler),
                        crate::word_as(1u32)
                    )
                );
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_1130,
                    crate::forms::plugin_loading::close_tes(e, crate::word_as(file))
                );
                let data_handler = e.global::<u32>(DATA_HANDLER);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_0b40,
                    crate::cell_refs::fields::tes_write_u8_at_61d(
                        e,
                        crate::word_as(data_handler),
                        crate::word_as(0u32)
                    )
                );
                if echo_enabled(e) {
                    console_print(e, &args![MSG_FILE_CLOSED, name]);
                }
            } else if echo_enabled(e) {
                console_print(e, &args![MSG_FILE_NOT_FOUND, name]);
            }
        } else if echo_enabled(e) {
            console_print(e, &args![MSG_NO_FILENAME]);
        }
    }
    e.mem.free(name);
    ok
}

// Typed from 005bfe90
/// Fills in a 0x74-byte request (`004a37b0`, `fallout shared/
/// bgsdecalmanager.cpp`) from the camera and submits it (`004a3fe0`). The
/// parameters are not parsed. The request starts with the camera position.
/// Without a reference only two lookups happen (the current cell of the
/// `TES` singleton, or the player's `+0x40` word). With a reference that has
/// a `+0x40` word and a slot `0x1d0` object, the request gets: a location
/// found from the player's current weapon (for an actor through its slot and
/// the weapon's node, otherwise through the weapon's `+0x24c` part; falling
/// back to `fn_005c02f0`'s object and index 6), flag bits 1 to 15 for an
/// actor, `-1` at `+0x34`, a random number in `0.0..4.0` rounded into the
/// byte at `+0x70`, a random number between the bounds of the found object
/// at `+0x38`/`+0x3c`, `1000.0` at `+0x40`, `90.0` at `+0x58`, and the
/// direction vector: the camera's for a reference with a `+0xbc` word or an
/// actor (mode 2, the reference at `+0x24`), the camera's negated otherwise
/// (mode 1, the `+0x1d0` object at `+0x28`). True.
pub fn fn_005bfe90(e: &mut Engine, a: ScriptArgs) -> bool {
    let holder = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    )
    .into_ret()
    .u32();
    let camera = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(holder))
    )
    .into_ret()
    .u32();
    // 004a37b0 clears bytes up to +0x79, so the request is 0x7c bytes (EBP-0x88 in the exe).
    let request = e.mem.alloc(0x7c);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_37b0,
        crate::cell_refs::bgsdecalmanager::fn_004a37b0(e, crate::word_as(request))
    );
    let position = typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(camera))
    )
    .into_ret()
    .u32();
    copy_words(e, position, request, 3);
    if a.this_obj.is_null() {
        let tes = e.global::<u32>(TES_SINGLETON);
        if typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(tes))
        )
        .into_ret()
        .u32()
            != 0
        {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_7070,
                crate::cell_refs::tes::tes_get_current_cell(e, crate::word_as(tes))
            );
        } else {
            let player = e.global::<u32>(PLAYER);
            typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
            );
        }
    } else {
        decal_request_for_reference(e, a.this_obj, camera, request);
    }
    e.mem.free(request);
    true
}

/// The part of `005bfe90` for a reference: see there.
fn decal_request_for_reference(e: &mut Engine, reference: Ptr, camera: u32, request: u32) {
    let object = reference.addr();
    let world = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(object))
    )
    .into_ret()
    .u32();
    if e.vcall(object, 0x1d0, &args![]).u32() == 0 {
        return;
    }
    let held = e.vcall(object, 0x1d0, &args![]).u32();
    let player = e.global::<u32>(PLAYER);
    let weapon = typed_call!(
        crate::ai::FAMILY,
        0x008a_1710,
        crate::ai::actor_update::current_weapon(e, crate::word_as(player))
    )
    .into_ret()
    .u32();
    let mut found = if e.vcall(object, 0x100, &args![]).bool() {
        let actor = cast_to_actor(e, reference);
        let slot = if typed_call!(
            crate::ai::FAMILY,
            0x008b_a410,
            crate::ai::actor_step::power_armor_test(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
        {
            4
        } else {
            let part = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(actor))
            )
            .into_ret()
            .u32()
                + 0x30;
            e.vcall(part, 0x58, &args![]).u32()
        };
        let node = if weapon != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x008d_8ac0,
                crate::ai::fields::middle_high_process_get_face_skinned_node(
                    e,
                    crate::word_as(weapon)
                )
            )
            .addr()
        } else {
            0
        };
        if node != 0 {
            e.call(NODE_LOOKUP_BY_SLOT, &args![node, slot]).u32()
        } else {
            0
        }
    } else if weapon != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0052_2ba0,
            crate::forms::unplaced_a_005::weapons::weapon_impact_for_material(
                e,
                crate::word_as(weapon),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    let mut location = if found != 0 {
        typed_call!(
            crate::multibound::FAMILY,
            0x0067_33e0,
            crate::multibound::getters::word_at_48(e, crate::word_as(found))
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    if location == 0 {
        let owner = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005c_02f0,
            crate::scripts::fields::tesscriptfunctions_read_global_u32(e)
        );
        found = typed_call!(
            crate::forms::FAMILY,
            0x004f_b7a0,
            crate::forms::bgs_explosion::impact_entry(
                e,
                crate::word_as(owner),
                crate::word_as(6u32)
            )
        )
        .into_ret()
        .u32();
        location = if found != 0 {
            typed_call!(
                crate::multibound::FAMILY,
                0x0067_33e0,
                crate::multibound::getters::word_at_48(e, crate::word_as(found))
            )
            .into_ret()
            .u32()
        } else {
            0
        };
    }
    e.mem.set_u32(request + 0x30, location);
    if e.vcall(object, 0x100, &args![]).bool() {
        let mut mask = e.mem.u32(request + 0x6c);
        for bit in 0..0xf {
            mask |= 1 << (bit + 1);
        }
        e.mem.set_u32(request + 0x6c, mask);
    }
    e.mem.set_u32(request + 0x34, 0xffff_ffff);
    let value = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4240,
        crate::cell_refs::operations::query_elapsed_time_owner(e)
    )
    .into_ret()
    .f32();
    e.mem.set_f32(request + 0x44, value);
    let upper = e.global::<f32>(FLOAT_ROUND_RANGE);
    let random = typed_call!(
        crate::forms::FAMILY,
        0x0047_6b70,
        crate::forms::operations::random_float(e, crate::word_as(0.0f32), crate::word_as(upper))
    )
    .into_ret()
    .f32();
    let rounded = typed_call!(
        crate::crt::FAMILY,
        0x0040_6cc0,
        crate::crt::game_wrappers::floor_float_copy(e, crate::word_as(random))
    )
    .into_ret()
    .f64();
    let byte = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, rounded)
    )
    .into_ret()
    .u8();
    e.mem.set_u8(request + 0x70, byte);
    let high = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_40c0,
        crate::cell_refs::operations::query_offset_2(e, crate::word_as(found))
    )
    .into_ret()
    .f32();
    let low = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_40a0,
        crate::cell_refs::operations::query_offset(e, crate::word_as(found))
    )
    .into_ret()
    .f32();
    let random = typed_call!(
        crate::forms::FAMILY,
        0x0047_6b70,
        crate::forms::operations::random_float(e, crate::word_as(low), crate::word_as(high))
    )
    .into_ret()
    .f32();
    e.mem.set_f32(request + 0x3c, random);
    e.mem.set_f32(request + 0x38, random);
    let thousand = e.global::<f32>(FLOAT_DECAL_1000);
    e.mem.set_f32(request + 0x40, thousand);
    let ninety = e.global::<f32>(FLOAT_DECAL_90);
    e.mem.set_f32(request + 0x58, ninety);
    let has_word = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_fad0,
        crate::cell_refs::operations::ni_pointer_address_of_offset(e, crate::word_as(held))
    )
    .addr()
        != 0;
    if has_word || e.vcall(object, 0x100, &args![]).bool() {
        let direction = e.mem.alloc(12);
        let result = typed_call!(
            crate::draw::FAMILY,
            0x0045_bba0,
            crate::draw::packet::rotation_column_0(
                e,
                crate::word_as(camera),
                crate::word_as(direction)
            )
        )
        .into_ret()
        .u32();
        copy_words(e, result, request + 0xc, 3);
        e.mem.free(direction);
        e.mem.set_u32(request + 0x24, object);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3fe0,
            crate::cell_refs::methods::bgs_decal_emitter_update_decal_manager_instance(
                e,
                crate::word_as(world),
                crate::word_as(request),
                crate::word_as(2u32),
                crate::word_as(1u32)
            )
        );
    } else {
        let direction = e.mem.alloc(12);
        let negated = e.mem.alloc(12);
        let result = typed_call!(
            crate::draw::FAMILY,
            0x0045_bba0,
            crate::draw::packet::rotation_column_0(
                e,
                crate::word_as(camera),
                crate::word_as(direction)
            )
        )
        .into_ret()
        .u32();
        let result = typed_call!(
            crate::pathing::FAMILY,
            0x004a_0bd0,
            crate::pathing::point::negated(e, crate::word_as(result), crate::word_as(negated))
        )
        .addr();
        copy_words(e, result, request + 0xc, 3);
        e.mem.free(negated);
        e.mem.free(direction);
        let linked = e.vcall(object, 0x1d0, &args![]).u32();
        e.mem.set_u32(request + 0x28, linked);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3fe0,
            crate::cell_refs::methods::bgs_decal_emitter_update_decal_manager_instance(
                e,
                crate::word_as(world),
                crate::word_as(request),
                crate::word_as(1u32),
                crate::word_as(1u32)
            )
        );
    }
}

// Typed from 005c0300
/// Parses three integers (default 0), builds the colour `(r / 256, g / 256,
/// b / 256, 1.0)` and stores its four floats at `011fa090`. True whenever
/// the parameters parse.
pub fn fn_005c0300(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([red, green, blue]) = parse_into(e, a, [0, 0, 0]) else {
        return false;
    };
    let scale = e.global::<f64>(DOUBLE_256);
    let channel = |value: u32| (value as i32 as f64 / scale) as f32;
    let color = e.mem.alloc(16);
    let result = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_4430,
        crate::extra_data::records::color_new(
            e,
            crate::word_as(color),
            crate::word_as(channel(red)),
            crate::word_as(channel(green)),
            crate::word_as(channel(blue)),
            crate::word_as(1.0f32)
        )
    )
    .into_ret()
    .u32();
    copy_words(e, result, GLOBAL_COLOR, 4);
    e.mem.free(color);
    true
}

// Typed from 005c03d0
/// `Script::RotateFunction` (Xbox PDB): parses an axis letter (`X`, `Y` or
/// `Z`) and an integer number of degrees. For a reference with a slot
/// `0x1d0` object, adds `degrees * (pi / 180) * (the float of 0084d030 on
/// 011f6394)` to that axis of the reference's rotation, wraps it into
/// `0..2pi`, stores it (`SetAngleOnReference`), copies the new orientation
/// to the object and, unless slot `0x1e4` says otherwise, updates the node.
/// True whenever the parameters parse.
pub fn script_rotate_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([axis, degrees]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    let axis = axis as u8;
    if a.this_obj.is_null() {
        return true;
    }
    let object = a.this_obj.addr();
    let node = e.vcall(object, 0x1d0, &args![]).u32();
    if node == 0 {
        return true;
    }
    let mut angle = 0.0f32;
    if matches!(axis, b'X' | b'Y' | b'Z') {
        let rotation = typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, crate::word_as(a.this_obj))
        )
        .into_ret()
        .u32();
        angle = e.mem.f32(rotation + 4 * (axis - b'X') as u32);
    }
    let radians =
        (x87_step(degrees as i32 as f64) * e.global::<f64>(DOUBLE_RADIANS_PER_DEGREE)).value();
    let frame = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(FRAME_DATA))
    )
    .into_ret()
    .f32();
    angle = (x87_step(frame as f64) * radians + angle as f64).single();
    let two_pi = e.global::<f64>(DOUBLE_TWO_PI);
    while angle as f64 >= two_pi {
        angle = (x87_step(angle as f64) - two_pi).single();
    }
    while (angle as f64) < e.global::<f64>(DOUBLE_ZERO) {
        angle = (x87_step(angle as f64) + two_pi).single();
    }
    set_reference_angle(e, a.this_obj, axis, angle);
    let orientation = e.mem.alloc(0x24);
    let result = typed_call!(
        crate::refr_3d::FAMILY,
        0x0056_fa00,
        crate::refr_3d::collision::tes_object_refr_get_orientation(
            e,
            crate::word_as(a.this_obj),
            crate::word_as(orientation)
        )
    )
    .addr();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_fa80,
        crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
            e,
            crate::word_as(node),
            crate::word_as(result)
        )
    );
    e.mem.free(orientation);
    if e.vcall(object, 0x1e4, &args![]).u32() == 0 {
        update_node(e, node);
    }
    true
}

// Typed from 005c0590
/// `Script::GetPosFunction` (Xbox PDB): parses an axis letter and forwards
/// to `GetPosConditionFunction(thisObj, axis, 0, result)`.
pub fn script_get_pos_function(e: &mut Engine, a: ScriptArgs) -> bool {
    get_axis_command(e, a, GET_POS_CONDITION)
}

// Typed from 005c05f0
/// `Script::SetPosFunction` (Xbox PDB): parses an axis letter and a float
/// (default 0.0). A reference that cannot be moved (`00572c80`) is reported
/// (see [`move_command`]); otherwise the position is set through the task
/// queue (task `0x1007`) when the setting `011c3ea4` is above 1, or by
/// [`script_set_pos_base`]. True whenever the parameters parse.
pub fn script_set_pos_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([axis, amount]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    move_command(
        e,
        a,
        TASK_SET_POSITION,
        |e, reference, axis, value| {
            e.inline_helper()
                .call(0x005c_0740, &args![reference, u32::from(axis), value]);
        },
        axis as u8,
        f32::from_bits(amount),
    )
}

// Typed from 005c08a0
/// `Script::GetStartingPosFunction` (Xbox PDB): parses an axis letter and
/// forwards to `GetStartingPosConditionFunction(thisObj, axis, 0, result)`.
pub fn script_get_starting_pos_function(e: &mut Engine, a: ScriptArgs) -> bool {
    get_axis_command(e, a, GET_STARTING_POS_CONDITION)
}

// Typed from 005c0900
/// `Script::GetAngleFunction` (Xbox PDB): parses an axis letter and forwards
/// to `GetAngleConditionFunction(thisObj, axis, 0, result)`.
pub fn script_get_angle_function(e: &mut Engine, a: ScriptArgs) -> bool {
    get_axis_command(e, a, GET_ANGLE_CONDITION)
}

// Typed from 005c0960
/// `Script::GetStartingAngleFunction` (Xbox PDB): parses an axis letter and
/// forwards to `GetStartingAngleConditionFunction(thisObj, axis, 0,
/// result)`.
pub fn script_get_starting_angle_function(e: &mut Engine, a: ScriptArgs) -> bool {
    get_axis_command(e, a, GET_STARTING_ANGLE_CONDITION)
}

// Typed from 005c09c0
/// `Script::SetAngleFunction` (Xbox PDB): as [`script_set_pos_function`]
/// for an angle in degrees (task `0x1009`, [`script_set_angle_base`]).
pub fn script_set_angle_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([axis, amount]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    move_command(
        e,
        a,
        TASK_SET_ANGLE,
        |e, reference, axis, degrees| {
            typed_call!(
                crate::scripts::FAMILY,
                0x005c_0b10,
                crate::scripts::quest_commands::script_set_angle_base(
                    e,
                    crate::word_as(reference),
                    crate::word_as(axis),
                    crate::word_as(degrees)
                )
            );
        },
        axis as u8,
        f32::from_bits(amount),
    )
}

// Typed from 005c0bf0
/// `Script::SetAtStartFunction` (Xbox PDB): puts a reference back at its
/// start. For a reference with a slot `0x1d0` object: calls slot `0x174`
/// with the zero vector, builds the orientation as the product of the
/// rotations about X, Y and Z by the three angles of slot `0x16c` (each new
/// rotation multiplied by the running matrix, which starts as the identity),
/// gives the object the position of slot `0x170` and that orientation, and
/// unless slot `0x1e4` says otherwise updates the node. True.
pub fn script_set_at_start_function(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return true;
    }
    let object = a.this_obj.addr();
    let node = e.vcall(object, 0x1d0, &args![]).u32();
    if node == 0 {
        return true;
    }
    let rotation = e.mem.alloc(0x24);
    let running = e.mem.alloc(0x24);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, running));
    copy_words(e, IDENTITY_MATRIX, running, 9);
    let zero = [
        e.mem.u32(ZERO_VECTOR),
        e.mem.u32(ZERO_VECTOR + 4),
        e.mem.u32(ZERO_VECTOR + 8),
    ];
    e.vcall(object, 0x174, &args![zero[0], zero[1], zero[2]]);
    for (index, make_rotation) in [
        MATRIX_MAKE_X_ROTATION,
        MATRIX_MAKE_Y_ROTATION,
        MATRIX_MAKE_Z_ROTATION,
    ]
    .into_iter()
    .enumerate()
    {
        let out = e.mem.alloc(12);
        let angles = e.vcall(object, 0x16c, &args![out]).u32();
        let angle = e.mem.f32(angles + 4 * index as u32);
        e.call(make_rotation, &args![rotation, angle]);
        let product_out = e.mem.alloc(0x24);
        let product = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(
                e,
                crate::word_as(rotation),
                crate::word_as(product_out),
                crate::word_as(running)
            )
        )
        .addr();
        copy_words(e, product, running, 9);
        e.mem.free(product_out);
        e.mem.free(out);
    }
    let out = e.mem.alloc(12);
    let position = e.vcall(object, 0x170, &args![out]).u32();
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(position))
    );
    e.mem.free(out);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_fa80,
        crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
            e,
            crate::word_as(node),
            crate::word_as(running)
        )
    );
    if e.vcall(object, 0x1e4, &args![]).u32() == 0 {
        update_node(e, node);
    }
    e.mem.free(running);
    e.mem.free(rotation);
    true
}

// Animation groups and sequences.
/// `Actor::GetAnimGroup` (Xbox PDB), `thiscall(group, 0, 0, 0)`: the
/// animation group number for the actor, in `AX`.
const ACTOR_GET_ANIM_GROUP: u32 = 0x0089_7910;
/// `Actor::SetAnimAction` (Xbox PDB), `thiscall(action, value)`.
const ACTOR_SET_ANIM_ACTION: u32 = 0x008a_73e0;
/// `Actor::GetAnimAction` (Xbox PDB), `thiscall`.
const ACTOR_GET_ANIM_ACTION: u32 = 0x008a_7570;
/// `Animation::PlayGroup` (Xbox PDB), `thiscall(group, value, -1, -1)` on
/// the reference's animation object (slot `0x1e4`).
const ANIMATION_PLAY_GROUP: u32 = 0x0049_4740;
/// `thiscall(index)` on the animation object: the word at `this + 0xe0 +
/// 4 * index` (the indexes `0x14` and `0x15` stand for 1 and 4).
const ANIMATION_SLOT_OBJECT: u32 = 0x0049_1040;
/// `thiscall(index)` on the animation object: the 16-bit word at `this +
/// 0x4c + 2 * index` (same index remapping); the debug dump hands it to
/// `TESAnimGroup::GetType` and its relatives.
const ANIMATION_SLOT_GROUP: u32 = 0x0043_01b0;
/// `fastcall` on the animation object: the length of the list of nodes
/// that starts at `this + 0x104` (the "anims loading" count).
const ANIMATION_LOADING_COUNT: u32 = 0x0049_bd30;
/// Interface message with icon (`cdecl(text, 0, icon path, sound, float,
/// 0)`, `fallout/interface/interface.cpp`).
const SHOW_MESSAGE: u32 = 0x0070_52f0;
/// `TESAnimGroup::GetType` (Xbox PDB), `cdecl(group)`.
const ANIM_GROUP_GET_TYPE: u32 = 0x005f_2440;
/// `TESAnimGroup::GetWeapon` (Xbox PDB), `cdecl(group)`.
const ANIM_GROUP_GET_WEAPON: u32 = 0x005f_2400;
/// `TESAnimGroup::GetMove_ov2` (Xbox PDB), `cdecl(group)`.
const ANIM_GROUP_GET_MOVE: u32 = 0x005f_23c0;
/// Table of animation group names: entries of `0x24` bytes whose first
/// word is the name text (the entry of the type, see
/// [`ANIM_GROUP_GET_TYPE`]); entry 0 is the idle group the commands keep
/// running.
const ANIM_GROUP_TABLE: u32 = 0x0119_77d8;
/// Field of the same entries read by `IsAnimPlaying` (`entry + 8`).
const ANIM_GROUP_SLOT_FIELD: u32 = 0x0119_77e0;
/// Table of `char*`, indexed by the result of [`ANIM_GROUP_GET_WEAPON`].
const ANIM_WEAPON_NAMES: u32 = 0x0119_77a4;
/// Table of `char*`, indexed by the result of [`ANIM_GROUP_GET_MOVE`].
const ANIM_MOVE_NAMES: u32 = 0x0119_7794;
/// Table of `char*` naming the eight animation slots.
const ANIM_SLOT_NAMES: u32 = 0x0119_9b2c;
/// Table of `char*`, indexed by the process level (`ShowAnim`).
const PROCESS_LEVEL_NAMES: u32 = 0x011a_363c;
/// Table of `char*`, indexed by the animation action.
const ANIM_ACTION_NAMES: u32 = 0x011a_3738;
/// Table of `char*`, indexed by the life state.
const LIFE_STATE_NAMES: u32 = 0x0118_c690;
/// Table of `char*`, indexed by the sit/sleep state.
const SIT_SLEEP_STATE_NAMES: u32 = 0x0118_c6a8;
/// Table of `char*`, indexed by the knock state.
const KNOCK_STATE_NAMES: u32 = 0x0118_c6d4;
/// Type descriptor the commands cast a node's controller to (the object
/// that carries the sequences: the callee [`CONTROLLER_MANAGER_GET_SEQUENCE_AT`]
/// is `NiControllerManager::GetSequenceAt` (Xbox PDB); the module
/// `modelloader` does not identify the class either).
const TYPE_DESCRIPTOR_011F36AC: u32 = 0x011f_36ac;
/// `cdecl(type, object)`: the object when it is of that type, else 0 (0
/// for a null object).
const CAST_TO_TYPE: u32 = 0x0065_3270;
/// `cdecl(type, object)`: whether the object is of that type (false for a
/// null object).
const IS_KIND_OF: u32 = 0x0043_b300;
/// `fastcall`: `*this`.
const DEREFERENCE: u32 = 0x0043_b230;
/// `fastcall`: `*this` (same body as [`DEREFERENCE`], another instance).
const DEREFERENCE_LINK: u32 = 0x004a_8a90;
/// `thiscall(index)`: the element at the index of the array at `this`,
/// without a range check, dereferenced.
const ARRAY_ELEMENT: u32 = 0x0043_b4a0;
/// `thiscall(index)`: as [`ARRAY_ELEMENT`] but 0 when the index is not
/// below the array's count.
const ARRAY_ELEMENT_CHECKED: u32 = 0x0045_bc00;
/// `NiFixedString` constructor, `thiscall(text)`: stores the interned text
/// (a default string for a null text) in the one-word object; returns
/// `this`.
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
/// Its destructor, `fastcall`.
const FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
/// `fastcall` on a `NiFixedString`: the text it holds.
const FIXED_STRING_TEXT: u32 = 0x0043_b1b0;
/// `thiscall(name object)` on the sequence holder: looks the name up in the
/// table at `this + 0x50`; the sequence or 0.
const CONTROLLER_MANAGER_FIND_SEQUENCE: u32 = 0x0047_a520;
/// `fastcall` on the sequence holder: the number of sequences.
const CONTROLLER_MANAGER_SEQUENCE_COUNT: u32 = 0x0049_5d00;
/// `NiControllerManager::GetSequenceAt` (Xbox PDB), `thiscall(index)`.
const CONTROLLER_MANAGER_GET_SEQUENCE_AT: u32 = 0x0049_5d20;
/// `fastcall` on a sequence: the address of its name (`this + 8`).
const SEQUENCE_NAME_FIELD: u32 = 0x0041_3f40;
/// `cdecl(a, b)`: `_stricmp`.
const STRING_COMPARE_NO_CASE: u32 = 0x0040_4dc0;
/// `thiscall(sequence, float)` on the sequence holder: calls the sequence's
/// slot `0x8c` with `(float, 0, holder)`.
const CONTROLLER_MANAGER_DEACTIVATE: u32 = 0x0047_b220;
/// `thiscall(sequence, byte, byte, float, float, word)` on the sequence
/// holder.
const CONTROLLER_MANAGER_ACTIVATE: u32 = 0x0047_aab0;
/// `thiscall(float)` on a sequence: stores the float at `this + 0x48`.
const SEQUENCE_SET_FLOAT_48: u32 = 0x0098_adb0;
/// `thiscall(byte)` on the sequence holder (calls `0047aa60(byte, 8)`).
const CONTROLLER_MANAGER_FINISH: u32 = 0x0047_aa40;
/// `fastcall` on a sequence: the word at `this + 0x44` (the map names this
/// folded body `LowProcess::GetGenericLocation`).
const SEQUENCE_ACTIVE_WORD: u32 = 0x0080_41a0;
/// `fastcall`: the word at `this + 0x2c`; `ShowAnim` applies it to the entry at
/// `+0x124`/`+0x128`, and slot `0x130` of the result is the name (the map gives no name).
const IDLE_FORM: u32 = 0x0055_b980;

// Actors, magic and combat.
/// `fastcall` on an actor: the byte at `this + 0x104`.
const ACTOR_FLAG_104: u32 = 0x0049_3bb0;
/// `Actor::GetCurrentPackageTarget` (Xbox PDB), `thiscall`.
const ACTOR_CURRENT_PACKAGE_TARGET: u32 = 0x0088_1650;
/// `MobileObject::IsinDialogue` (Xbox PDB), `thiscall` on the actor.
const IS_IN_DIALOGUE: u32 = 0x0093_36c0;
/// `PlayerCharacter::IsSleepingorResting` (Xbox PDB), `thiscall` on the
/// player.
const PLAYER_IS_SLEEPING_OR_RESTING: u32 = 0x0094_df60;
/// `ProcessLists::RemoveActorFromTempChangeList` (Xbox PDB), `thiscall(actor)`
/// on the process lists singleton.
const REMOVE_ACTOR_FROM_TEMP_CHANGE_LIST: u32 = 0x0096_f400;
/// `CombatController::IsActoraCombatTarget` (Xbox PDB), `thiscall(actor)`.
const COMBAT_CONTROLLER_IS_TARGET: u32 = 0x0097_fa10;
/// `MagicCaster::InterruptCast` (Xbox PDB), `thiscall` on the caster.
const MAGIC_CASTER_INTERRUPT_CAST: u32 = 0x0081_5b00;
/// `MagicCaster::CastSpell` (Xbox PDB), `thiscall(spell, target, 0)`.
const MAGIC_CASTER_CAST_SPELL: u32 = 0x0081_5480;
/// `TES::IsCellLoaded` (Xbox PDB), `thiscall(cell, flag)` on the `TES`
/// singleton.
const TES_IS_CELL_LOADED: u32 = 0x0045_11e0;
/// `fastcall` on a reference: the word at `this + 0x40` (its cell).
const REFERENCE_CELL: u32 = 0x008d_6f30;
/// `thiscall` on a name field: its text, or `""` for none (the map names
/// the folded body `MapMarkerData::GetLocationName`).
const NAME_FIELD_TEXT: u32 = 0x0040_8da0;
/// The setting whose string value is the "effect added" message prefix.
const SETTING_ADDED_EFFECT_PREFIX: u32 = 0x011d_3654;
/// `TESObjectREFR::GetScale` (Xbox PDB), `thiscall`: the scale in `ST0`.
const REFERENCE_GET_SCALE: u32 = 0x0056_7400;
/// `TESObjectREFR::SetScale` (Xbox PDB), `cdecl(reference, float)`.
const REFERENCE_SET_SCALE: u32 = 0x005c_1c10;
/// Task number the queue gets for a scale change.
const TASK_SET_SCALE: u32 = 0x113c;

// Sound handles (`BSAudio`).
/// Getter of the audio singleton (loads global `011f6d98`); no argument.
const AUDIO_SINGLETON: u32 = 0x0045_3a70;
/// `BSAudio::GetSoundHandleByNumericID` (Xbox PDB), `thiscall(handle out,
/// form id, flags)` on the audio singleton.
const AUDIO_SOUND_HANDLE_BY_ID: u32 = 0x00ad_73b0;
/// `thiscall(source handle)`: copies the 12-byte handle.
const SOUND_HANDLE_ASSIGN: u32 = 0x0041_8900;
/// `BSSoundHandle::Play` (Xbox PDB), `thiscall(flag)`.
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
/// `BSSoundHandle::SetPosition` (Xbox PDB), `thiscall(x, y, z)`.
const SOUND_HANDLE_SET_POSITION: u32 = 0x00ad_8b60;
/// `BSSoundHandle::SetObjectToFollow` (Xbox PDB), `thiscall(object)`.
const SOUND_HANDLE_FOLLOW_OBJECT: u32 = 0x00ad_8f20;
/// `BSAudio::MuteType` (Xbox PDB), `thiscall(type, milliseconds, 6000)` on
/// the audio singleton.
const AUDIO_MUTE_TYPE: u32 = 0x00ad_8480;

// String literals of these commands.
/// `"SCRIPT: '%s' (PlayGroup Error) No 3d or controllers found for '%s' (%08X)."`
const MSG_PLAY_GROUP_NO_3D: u32 = 0x0103_a5b0;
/// `"SCRIPT: '%s' (PlayGroup Error) No NiControllerManager found for '%s' (%08X)."`
const MSG_PLAY_GROUP_NO_MANAGER: u32 = 0x0103_a600;
/// `"SCRIPT: '%s' (PlayGroup Error) Sequence '%s' not found for '%s' (%08X)."`
const MSG_PLAY_GROUP_NO_SEQUENCE: u32 = 0x0103_a650;
/// `"ANIMATION: (PlayExplosion Error) No 3d or controllers found for '%s' (%08X)."`
const MSG_PLAY_EXPLOSION_NO_3D: u32 = 0x0103_a698;
/// `"ANIMATION: (PlayExplosion Error) No NiControllerManager found for '%s' (%08X)."`
const MSG_PLAY_EXPLOSION_NO_MANAGER: u32 = 0x0103_a6e8;
/// `"ANIMATION: (PlayExplosion Error) Sequence '%s' not found for '%s' (%08X)."`
const MSG_PLAY_EXPLOSION_NO_SEQUENCE: u32 = 0x0103_a738;
/// `"SpecialIdle_AreaEffect"`
const TEXT_AREA_EFFECT_SEQUENCE: u32 = 0x0102_054c;
/// `"IsAnimPlaying -> %1.0f"`
const MSG_IS_ANIM_PLAYING: u32 = 0x0103_a784;
/// `"COMBAT: %s is in conversation so will not go into combat. Do not put
/// startcombat in the dialogue results"`
const MSG_COMBAT_IN_CONVERSATION: u32 = 0x0103_a7a0;
/// `"Actor Effect '%s' not added to %s"`
const MSG_EFFECT_NOT_ADDED: u32 = 0x0103_a80c;
/// `"Interface\Icons\Message Icons\glow_message_vaultboy_very_happy.dds"`
const TEXT_HAPPY_ICON: u32 = 0x0103_a830;
/// `"Actor Effect '%s' added to %s"`
const MSG_EFFECT_ADDED: u32 = 0x0103_a874;
/// `"Actor Effect '%s' not found in %s"`
const MSG_EFFECT_NOT_FOUND: u32 = 0x0103_a894;
/// `"Actor Effect '%s' removed from %s"`
const MSG_EFFECT_REMOVED: u32 = 0x0103_a8b8;
/// `"%s %s"`
const FORMAT_TWO_STRINGS: u32 = 0x0101_2058;
/// `"No variables in script %s"`
const MSG_NO_VARIABLES: u32 = 0x0103_ab6c;
/// `"%s->%s = (%08X)"`
const MSG_VARIABLE_REFERENCE: u32 = 0x0103_ab5c;
/// `"%s->%s = %d"`
const MSG_VARIABLE_INTEGER: u32 = 0x0103_ab50;
/// `"%s->%s = %0.4f"`
const MSG_VARIABLE_FLOAT: u32 = 0x0103_ab40;
/// `"--- Global Variables -----------------------------"`
const HEADER_GLOBAL_VARIABLES: u32 = 0x0103_ab0c;
/// `"%s = %d"`
const MSG_GLOBAL_INTEGER: u32 = 0x0103_ab04;
/// `"%s = %0.4f"`
const MSG_GLOBAL_FLOAT: u32 = 0x0103_aaf8;
/// `"No script variables on quest %s"`
const MSG_NO_QUEST_VARIABLES: u32 = 0x0103_abfc;
/// `"--- Quest state -----------------------------"`
const HEADER_QUEST_STATE: u32 = 0x0103_abcc;
/// `"No"`
const TEXT_NO: u32 = 0x0103_abc4;
/// `"Yes"`
const TEXT_YES: u32 = 0x0103_abc8;
/// `"Running?       %s"`
const MSG_QUEST_RUNNING: u32 = 0x0103_abb0;
/// `"Current stage: %d"`
const MSG_QUEST_STAGE: u32 = 0x0103_ab9c;
/// `"Priority:      %d"`
const MSG_QUEST_PRIORITY: u32 = 0x0103_ab88;
/// `"--- Actor Variables -----------------------------"`
const HEADER_ACTOR_VARIABLES: u32 = 0x0103_ad90;
/// `"Process Level: %s"`
const MSG_PROCESS_LEVEL: u32 = 0x0103_ad7c;
/// `"Wants Weapon Drawn %d, Weapon Drawn %d"`
const MSG_WEAPON_DRAWN: u32 = 0x0103_ad54;
/// `"Animation Action: %s"`
const MSG_ANIMATION_ACTION: u32 = 0x0103_ad3c;
/// `"Life State: %s"`
const MSG_LIFE_STATE: u32 = 0x0103_ad2c;
/// `"Sit/Sleep State: %s"`
const MSG_SIT_SLEEP_STATE: u32 = 0x0103_ad18;
/// `"Knock State: %s"`
const MSG_KNOCK_STATE: u32 = 0x0103_ad08;
/// `"Has RagDoll: %s"`
const MSG_HAS_RAGDOLL: u32 = 0x0103_acf8;
/// `"In Combat with \"%s\" (%08x)"`
const MSG_IN_COMBAT_WITH: u32 = 0x0103_acdc;
/// `"Current package target \"%s\" (%08x)"`
const MSG_PACKAGE_TARGET: u32 = 0x0103_acb8;
/// `"--- Animation -------------------------------"`
const HEADER_ANIMATION: u32 = 0x0103_ac88;
/// `"Anims Loading: %d"`
const MSG_ANIMS_LOADING: u32 = 0x0103_ac74;
/// `"%s -> %s/%s/%s"`
const MSG_ANIMATION_SLOT: u32 = 0x0103_ac64;
/// `"IdleAnim: %s"`
const MSG_IDLE_ANIM: u32 = 0x0103_ac54;
/// `"IdleAnim Queued: %s"`
const MSG_IDLE_ANIM_QUEUED: u32 = 0x0103_ac40;

// Script variables and quests.
/// `TESObjectREFR::GetScriptPointer` (Xbox PDB), `thiscall`.
const REFERENCE_SCRIPT: u32 = 0x0056_73c0;
/// `TESObjectREFR::GetScriptVariables` (Xbox PDB), `thiscall`: the locals.
const REFERENCE_SCRIPT_LOCALS: u32 = 0x0056_73e0;
/// `fastcall` on a script: the address of its variable list (`this +
/// 0x4c`).
const SCRIPT_VARIABLE_LIST: u32 = 0x005d_43e0;
/// `thiscall(variable index)` on the locals: whether the variable at that
/// index is a reference variable.
const LOCALS_IS_REFERENCE: u32 = 0x005a_9480;
/// `ScriptLocals::GetVariable` (Xbox PDB), `thiscall(index, 0)`: the value
/// in `ST0`.
const LOCALS_GET_VARIABLE: u32 = 0x005a_9140;
/// `cdecl(destination, source)`: copies four bytes.
const COPY_FOUR_BYTES: u32 = 0x005a_cc90;
/// `TESObjectREFR::HasContainer` (Xbox PDB), `thiscall`: the container
/// part or 0.
const REFERENCE_CONTAINER: u32 = 0x0055_d310;
/// `InventoryChanges::GetInventoryChanges` (Xbox PDB), `cdecl(reference)`.
const GET_INVENTORY_CHANGES: u32 = 0x004b_f220;
/// `thiscall(flag)` on the inventory changes (`inventorychanges.cpp`): the
/// number of items.
const INVENTORY_CHANGES_COUNT: u32 = 0x004c_8fd0;
/// `thiscall(index)` on the inventory changes: the item change.
const INVENTORY_CHANGES_ITEM: u32 = 0x004c_94f0;
/// `ItemChange::GetScript` (Xbox PDB), `thiscall`.
const ITEM_CHANGE_SCRIPT: u32 = 0x004b_de40;
/// `ItemChange::GetScriptLocals` (Xbox PDB), `thiscall`.
const ITEM_CHANGE_SCRIPT_LOCALS: u32 = 0x004b_dea0;
/// `fastcall` on the data handler: the address of its global variable list
/// (`this + 0xe8`).
const DATA_HANDLER_GLOBALS: u32 = 0x0046_1190;
/// `fastcall` on a global variable: its type letter (`this + 0x20`).
const GLOBAL_TYPE: u32 = 0x0052_9ea0;
/// `fastcall` on a global variable: its value in `ST0` (the map names the
/// body `BSMultiBoundCapsule::QMultiBoundRadius`, a folded body).
const GLOBAL_VALUE: u32 = 0x0052_6ac0;
/// `fastcall` on a quest: its locals (`this + 0x5c`).
const QUEST_LOCALS: u32 = 0x0059_e300;
/// `fastcall` on a quest: bit 0 of the flags word.
const QUEST_IS_RUNNING: u32 = 0x0045_5620;
/// `TESQuest::GetCurrentStage` (Xbox PDB), `thiscall`.
const QUEST_CURRENT_STAGE: u32 = 0x0060_d700;

// Constants read from the exe's data.
/// `double` `0.1f`: the fade time per unit of the `PlayGroup` number.
const FADE_PER_UNIT: u32 = 0x0101_ffa0;
/// `FLT_MAX` (`float`); the sequence commands store its negation.
const LARGEST_FLOAT: u32 = 0x0103_9310;
/// `2.0f`.
const FLOAT_TWO: u32 = 0x0101_62c0;
/// `0.5f`.
const FLOAT_HALF: u32 = 0x0101_6248;
/// `2.0` (`double`).
const DOUBLE_TWO: u32 = 0x0101_1590;
/// `0.5` (`double`).
const DOUBLE_HALF: u32 = 0x0101_1588;

/// `ST0` of a call that returned a `double`; a leading `f64` argument is
/// how [`FTOL`] takes it.
fn truncate_to_int(e: &mut Engine, value: f64) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    )
    .into_ret()
    .u32()
}

/// The 3D-node answer of a reference's slot `0x1d0` object, slot `0xc`: the
/// object whose sequences the animation commands use, or 0.
fn reference_node(e: &mut Engine, reference: u32) -> u32 {
    let object = e.vcall(reference, 0x1d0, &args![]).u32();
    if object == 0 {
        0
    } else {
        e.vcall(object, 0xc, &args![]).u32()
    }
}

/// Builds a `NiFixedString` from `name` and looks the sequence up in the
/// sequence holder `manager`.
fn find_sequence_by_name(e: &mut Engine, manager: u32, name: u32) -> u32 {
    let fixed = e.mem.alloc(4);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_8170,
        crate::cell_refs::methods::fixed_string_construct(
            e,
            crate::word_as(fixed),
            crate::word_as(name)
        )
    );
    let sequence = typed_call!(
        crate::forms::FAMILY,
        0x0047_a520,
        crate::forms::bgsopencloseform::fn_0047a520(
            e,
            crate::word_as(manager),
            crate::word_as(fixed)
        )
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_81b0,
        crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(fixed))
    );
    e.mem.free(fixed);
    sequence
}

/// Deactivates every sequence of the holder whose name differs from the
/// name of animation group 0 (compared without case).
fn deactivate_other_sequences(e: &mut Engine, manager: u32) {
    let mut index = 0u32;
    while index
        < typed_call!(
            crate::animation::FAMILY,
            0x0049_5d00,
            crate::animation::controllers::sequence_count(e, crate::word_as(manager))
        )
        .into_ret()
        .u32()
    {
        let sequence = typed_call!(
            crate::game_update::FAMILY,
            0x0049_5d20,
            crate::game_update::cell_frame::manager_sequence_at(
                e,
                crate::word_as(manager),
                crate::word_as(index)
            )
        )
        .into_ret()
        .u32();
        let name_field = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_3f40,
            crate::extra_data::records::plane_center(e, crate::word_as(sequence))
        )
        .into_ret()
        .u32();
        let name = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b1b0,
            crate::dispatch::forward::modelloader_forward(e, crate::word_as(name_field))
        )
        .into_ret()
        .u32();
        let idle_name = e.global::<u32>(ANIM_GROUP_TABLE);
        let differs = e
            .call(STRING_COMPARE_NO_CASE, &args![name, idle_name])
            .u32()
            != 0;
        if differs {
            typed_call!(
                crate::game_update::FAMILY,
                0x0047_b220,
                crate::game_update::cell_frame::manager_finish_sequence(
                    e,
                    crate::word_as(manager),
                    crate::word_as(sequence),
                    crate::word_as(0.0f32)
                )
            );
        }
        index += 1;
    }
}

/// Finds the first object of the chain starting at `first` that is of the
/// type [`TYPE_DESCRIPTOR_011F36AC`], following [`DEREFERENCE_LINK`]; 0 when
/// none is.
fn find_sequence_holder_in_chain(e: &mut Engine, first: u32) -> u32 {
    let mut current = first;
    while current != 0 {
        if typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(
                e,
                crate::word_as(TYPE_DESCRIPTOR_011F36AC),
                crate::word_as(current)
            )
        )
        .into_ret()
        .bool()
        {
            return current;
        }
        current = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_8a90,
            crate::dispatch::scene::next_controller(e, crate::word_as(current))
        )
        .into_ret()
        .u32();
    }
    0
}

// Typed from 005c0df0
/// `Script::PlayGroupFunction` (Xbox PDB): parses an animation group number
/// (`0xff` means none) and a number (default 0). For a reference: slot
/// `0x48(0x10000000)`. When it has an animation object (slot `0x1e4`) and
/// is an actor (slot `0x100`): asks the actor for its animation group
/// (`Actor::GetAnimGroup`), plays it on the animation object with the
/// number, then sets the actor's animation action to `0xe` (with the
/// animation object's slot 1 entry) when the group is not 0, or clears
/// the action when it is 0 and the action is `0xe`. Otherwise, unless the
/// group is `0xff`, it finds the controller manager under the 3D node
/// (slot `0x1d0`, then slot `0xc`), logs the error messages for a missing
/// 3D node, manager or sequence, and else deactivates the manager's other
/// sequences, activates the named one (with a fade of 0.1 per unit of the
/// number when it is not 0), sets a float of `-FLT_MAX` on it and calls the
/// manager's finish function. Ends with slot `0xc8(1)`. True when the
/// parameters parse.
pub fn script_play_group_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([group, number]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    if a.this_obj.is_null() {
        return true;
    }
    let this = a.this_obj.addr();
    e.vcall(this, 0x48, &args![0x1000_0000u32]);
    let node = e.vcall(this, 0x1e4, &args![]).u32();
    if node != 0 && e.vcall(this, 0x100, &args![]).bool() {
        let actor = cast_to_actor(e, a.this_obj);
        let anim_group = typed_call!(
            crate::ai::FAMILY,
            0x0089_7910,
            crate::ai::actor_p3::actor_get_anim_group(
                e,
                crate::word_as(actor),
                crate::word_as(group),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u16() as u32;
        let animation = e.vcall(this, 0x1e4, &args![]).u32();
        typed_call!(
            crate::animation::FAMILY,
            0x0049_4740,
            crate::animation::anim_object::play_group(
                e,
                crate::word_as(animation),
                crate::word_as(anim_group),
                crate::word_as(number),
                crate::word_as(0xffff_ffffu32),
                crate::word_as(0xffff_ffffu32)
            )
        );
        if group != 0 {
            let animation = e.vcall(this, 0x1e4, &args![]).u32();
            let slot = typed_call!(
                crate::animation::FAMILY,
                0x0049_1040,
                crate::animation::anim_object::current_sequence_of_group(
                    e,
                    crate::word_as(animation),
                    crate::word_as(1u32)
                )
            )
            .addr();
            typed_call!(
                crate::ai::FAMILY,
                0x008a_73e0,
                crate::ai::actor_packages::set_anim_action(
                    e,
                    crate::word_as(actor),
                    crate::word_as(0xeu32),
                    crate::word_as(slot)
                )
            );
        } else if typed_call!(
            crate::ai::FAMILY,
            0x008a_7570,
            crate::ai::actor_steps::anim_action(e, crate::word_as(actor))
        )
        .into_ret()
        .u32()
            == 0xe
        {
            typed_call!(
                crate::ai::FAMILY,
                0x008a_73e0,
                crate::ai::actor_packages::set_anim_action(
                    e,
                    crate::word_as(actor),
                    crate::word_as(0xffff_ffffu32),
                    crate::word_as(0u32)
                )
            );
        }
    } else if group != 0xff {
        let node = reference_node(e, this);
        if node == 0
            || typed_call!(
                crate::multibound::FAMILY,
                0x0045_bc00,
                crate::multibound::getters::node_child(
                    e,
                    crate::word_as(node),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32()
                == 0
        {
            play_group_error(e, a, MSG_PLAY_GROUP_NO_3D, None);
        } else {
            let element = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4a0,
                crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(0u32))
            )
            .addr();
            let root = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b230,
                crate::dispatch::scene::first_controller(e, crate::word_as(element))
            )
            .addr();
            let mut manager = typed_call!(
                crate::dispatch::FAMILY,
                0x0065_3270,
                crate::dispatch::scene::cast_if(
                    e,
                    crate::word_as(TYPE_DESCRIPTOR_011F36AC),
                    crate::word_as(root)
                )
            )
            .into_ret()
            .u32();
            if manager == 0 {
                let root = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b230,
                    crate::dispatch::scene::first_controller(e, crate::word_as(node))
                )
                .addr();
                manager = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0065_3270,
                    crate::dispatch::scene::cast_if(
                        e,
                        crate::word_as(TYPE_DESCRIPTOR_011F36AC),
                        crate::word_as(root)
                    )
                )
                .into_ret()
                .u32();
            }
            if manager == 0 {
                play_group_error(e, a, MSG_PLAY_GROUP_NO_MANAGER, None);
            } else {
                let group_name = e
                    .mem
                    .u32(ANIM_GROUP_TABLE.wrapping_add(group.wrapping_mul(0x24)));
                let sequence = find_sequence_by_name(e, manager, group_name);
                if sequence == 0 {
                    play_group_error(e, a, MSG_PLAY_GROUP_NO_SEQUENCE, Some(group_name));
                } else {
                    deactivate_other_sequences(e, manager);
                    if number == 0 {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0047_aab0,
                            crate::forms::components::bgsopencloseform_invoke_sequence_activate(
                                e,
                                crate::word_as(manager),
                                crate::word_as(sequence),
                                crate::word_as(0u32),
                                crate::word_as(0u32),
                                crate::word_as(1.0f32),
                                crate::word_as(0.0f32),
                                crate::word_as(0u32)
                            )
                        );
                    } else {
                        let fade = (number as i32 as f64 * e.global::<f64>(FADE_PER_UNIT)) as f32;
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0047_aab0,
                            crate::forms::components::bgsopencloseform_invoke_sequence_activate(
                                e,
                                crate::word_as(manager),
                                crate::word_as(sequence),
                                crate::word_as(0u32),
                                crate::word_as(1u32),
                                crate::word_as(1.0f32),
                                crate::word_as(fade),
                                crate::word_as(0u32)
                            )
                        );
                    }
                    let lowest = -e.global::<f32>(LARGEST_FLOAT);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0098_adb0,
                        crate::ai::fields::combatgroup_write_f32_at_48(
                            e,
                            crate::word_as(sequence),
                            crate::word_as(lowest)
                        )
                    );
                    typed_call!(
                        crate::game_update::FAMILY,
                        0x0047_aa40,
                        crate::game_update::cell_frame::manager_set_active(
                            e,
                            crate::word_as(manager),
                            crate::word_as(1u32)
                        )
                    );
                }
            }
        }
    }
    e.vcall(this, 0xc8, &args![1u32]);
    true
}

/// The error line of `PlayGroup`: `format(script name, [group name,]
/// reference name, reference form id)`; the form id is read first, then the
/// two names.
fn play_group_error(e: &mut Engine, a: ScriptArgs, format: u32, group_name: Option<u32>) {
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, a.this_obj));
    let this_name = e.vcall(a.this_obj.addr(), 0x130, &args![]).u32();
    let script_name = e.vcall(a.script_obj.addr(), 0x130, &args![]).u32();
    match group_name {
        Some(group_name) => e.call(
            SCRIPT_LOG,
            &args![format, script_name, group_name, this_name, form_id],
        ),
        None => e.call(SCRIPT_LOG, &args![format, script_name, this_name, form_id]),
    };
}

// Typed from 005c12a0
/// `Script::PlayExplosionFunction` (Xbox PDB): for a reference (the
/// parameters are not parsed), finds the sequence holder under its 3D node
/// (the first object of the chain after the node's first element that is
/// of the holder type), logs an error for a missing 3D node, holder or
/// sequence named by the global [`AREA_EFFECT_SEQUENCE_NAME`] (the text
/// `SpecialIdle_AreaEffect`), and else deactivates the other sequences,
/// activates that one (no fade), sets a float of `-FLT_MAX` on it and calls
/// the holder's finish function. Ends with slot `0xc8(1)`. True.
pub fn script_play_explosion_function(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return true;
    }
    let this = a.this_obj.addr();
    let node = reference_node(e, this);
    if node == 0
        || typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(node))
        )
        .addr()
            == 0
    {
        play_explosion_error(e, a, MSG_PLAY_EXPLOSION_NO_3D, false);
    } else {
        let first = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(node))
        )
        .addr();
        let manager = find_sequence_holder_in_chain(e, first);
        if manager == 0 {
            play_explosion_error(e, a, MSG_PLAY_EXPLOSION_NO_MANAGER, false);
        } else {
            let name = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005c_1490,
                crate::scripts::fields::tesscriptfunctions_read_area_effect_sequence_name(e)
            );
            let sequence = typed_call!(
                crate::forms::FAMILY,
                0x0047_a520,
                crate::forms::bgsopencloseform::fn_0047a520(
                    e,
                    crate::word_as(manager),
                    crate::word_as(name)
                )
            )
            .into_ret()
            .u32();
            if sequence == 0 {
                play_explosion_error(e, a, MSG_PLAY_EXPLOSION_NO_SEQUENCE, true);
            } else {
                deactivate_other_sequences(e, manager);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_aab0,
                    crate::forms::components::bgsopencloseform_invoke_sequence_activate(
                        e,
                        crate::word_as(manager),
                        crate::word_as(sequence),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(1.0f32),
                        crate::word_as(0.0f32),
                        crate::word_as(0u32)
                    )
                );
                let lowest = -e.global::<f32>(LARGEST_FLOAT);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0098_adb0,
                    crate::ai::fields::combatgroup_write_f32_at_48(
                        e,
                        crate::word_as(sequence),
                        crate::word_as(lowest)
                    )
                );
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0047_aa40,
                    crate::game_update::cell_frame::manager_set_active(
                        e,
                        crate::word_as(manager),
                        crate::word_as(1u32)
                    )
                );
            }
        }
    }
    e.vcall(this, 0xc8, &args![1u32]);
    true
}

/// The error line of `PlayExplosion`: `format([sequence text,] reference
/// name, reference form id)`; the form id is read first.
fn play_explosion_error(e: &mut Engine, a: ScriptArgs, format: u32, with_sequence: bool) {
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, a.this_obj));
    let name = typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(a.this_obj))
    )
    .into_ret()
    .u32();
    if with_sequence {
        e.call(
            SCRIPT_LOG,
            &args![format, TEXT_AREA_EFFECT_SEQUENCE, name, form_id],
        );
    } else {
        e.call(SCRIPT_LOG, &args![format, name, form_id]);
    }
}

// Typed from 005c14a0
/// `Script::IsAnimPlayingFunction` (Xbox PDB): parses an animation group
/// number (default `0xff`) and stores `0.0` in the result, then `1.0` when
/// something plays. For a reference with an animation object (slot
/// `0x1e4`): any of the eight slots (`0xff`) or the group's slot has an
/// entry. Without one: through the 3D node (slot `0x1d0`, then slot
/// `0xc`) and its first element's slot `0x88` holder, any sequence (`0xff`)
/// or the group's named sequence has a non-zero word at `+0x44`. When
/// commands echo prints `IsAnimPlaying -> <result>`. True when the
/// parameters parse.
pub fn script_is_anim_playing_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([group]) = parse_into(e, a, [0xff]) else {
        return false;
    };
    e.mem.set_f64(a.result.addr(), 0.0);
    if a.this_obj.is_null() {
        return true;
    }
    let this = a.this_obj.addr();
    if e.vcall(this, 0x1e4, &args![]).u32() != 0 {
        let animation = e.vcall(this, 0x1e4, &args![]).u32();
        if group == 0xff {
            for slot in 0..8u32 {
                if typed_call!(
                    crate::animation::FAMILY,
                    0x0049_1040,
                    crate::animation::anim_object::current_sequence_of_group(
                        e,
                        crate::word_as(animation),
                        crate::word_as(slot)
                    )
                )
                .addr()
                    != 0
                {
                    e.mem.set_f64(a.result.addr(), 1.0);
                }
            }
        } else {
            let entry = e
                .mem
                .u32(ANIM_GROUP_SLOT_FIELD.wrapping_add(group.wrapping_mul(0x24)));
            if typed_call!(
                crate::animation::FAMILY,
                0x0049_1040,
                crate::animation::anim_object::current_sequence_of_group(
                    e,
                    crate::word_as(animation),
                    crate::word_as(entry)
                )
            )
            .addr()
                != 0
            {
                e.mem.set_f64(a.result.addr(), 1.0);
            }
        }
    } else {
        let node = reference_node(e, this);
        if node != 0
            && typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b230,
                crate::dispatch::scene::first_controller(e, crate::word_as(node))
            )
            .addr()
                != 0
        {
            let root = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b230,
                crate::dispatch::scene::first_controller(e, crate::word_as(node))
            )
            .addr();
            let manager = e.vcall(root, 0x88, &args![]).u32();
            if manager != 0 {
                if group == 0xff {
                    let mut index = 0u32;
                    while index
                        < typed_call!(
                            crate::animation::FAMILY,
                            0x0049_5d00,
                            crate::animation::controllers::sequence_count(
                                e,
                                crate::word_as(manager)
                            )
                        )
                        .into_ret()
                        .u32()
                    {
                        let sequence = typed_call!(
                            crate::game_update::FAMILY,
                            0x0049_5d20,
                            crate::game_update::cell_frame::manager_sequence_at(
                                e,
                                crate::word_as(manager),
                                crate::word_as(index)
                            )
                        )
                        .into_ret()
                        .u32();
                        if sequence != 0
                            && typed_call!(
                                crate::ai::FAMILY,
                                0x0080_41a0,
                                crate::ai::actor_frame::generic_location(
                                    e,
                                    crate::word_as(sequence)
                                )
                            )
                            .into_ret()
                            .u32()
                                != 0
                        {
                            e.mem.set_f64(a.result.addr(), 1.0);
                        }
                        index += 1;
                    }
                } else {
                    let name = e
                        .mem
                        .u32(ANIM_GROUP_TABLE.wrapping_add(group.wrapping_mul(0x24)));
                    let sequence = find_sequence_by_name(e, manager, name);
                    if sequence != 0
                        && typed_call!(
                            crate::ai::FAMILY,
                            0x0080_41a0,
                            crate::ai::actor_frame::generic_location(e, crate::word_as(sequence))
                        )
                        .into_ret()
                        .u32()
                            != 0
                    {
                        e.mem.set_f64(a.result.addr(), 1.0);
                    }
                }
            }
        }
    }
    if echo_enabled(e) {
        let value = e.mem.f64(a.result.addr());
        console_print(e, &args![MSG_IS_ANIM_PLAYING, value]);
    }
    true
}

// Typed from 005c1750
/// `Script::StartCombatFunction` (Xbox PDB): parses the target reference.
/// For an actor (cast of the reference) and a target (slot `0x22c(0)`
/// false on both, both with a process): a target other than the player
/// while the actor is in dialogue only logs a message. Otherwise a sleeping
/// or resting player target gets [`fn_005c1a00`]`(0, 1)` and the actor is
/// removed from the temporary change list. Unless the combat controller
/// (slot `0x428`) already has the target as a combat target, the process
/// gets slot `0x33c` (start combat with the actor and target). When the
/// actor's slot `0x304` is false, [`fn_005c1a30`] is set on the player and
/// the process gets slot `0x340(actor, target)`. Finally, with a combat
/// controller and a current package spell, the spell is cast on the actor
/// (`MagicCaster::CastSpell` at `+0x88` with the magic target `+0x94`).
/// True when the parameters parse.
pub fn script_start_combat_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([target]) = parse_into(e, a, [0]) else {
        return false;
    };
    if a.this_obj.is_null() {
        return true;
    }
    let actor = cast_to_actor(e, a.this_obj);
    if actor == 0 {
        return true;
    }
    if e.vcall(actor, 0x22c, &args![0u32]).bool() {
        return true;
    }
    if target == 0 || e.vcall(target, 0x22c, &args![0u32]).bool() {
        return true;
    }
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) == 0
        || typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target)) == 0
    {
        return true;
    }
    let player = e.global::<u32>(PLAYER);
    if typed_call!(
        crate::ai::FAMILY,
        0x0093_36c0,
        crate::ai::mobile_object::is_in_dialogue(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
        && target != player
    {
        let name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        e.call(SCRIPT_LOG, &args![MSG_COMBAT_IN_CONVERSATION, name]);
        return true;
    }
    if target == player
        && typed_call!(
            crate::ai::FAMILY,
            0x0094_df60,
            crate::ai::movement::is_sleeping_or_resting(e, crate::word_as(player))
        )
        .into_ret()
        .bool()
    {
        typed_call!(
            crate::scripts::FAMILY,
            0x005c_1a00,
            crate::scripts::lifecycle::tesscriptfunctions_initialize_field_654(
                e,
                crate::word_as(Ptr::<()>::new(player)),
                crate::word_as(0u32),
                crate::word_as(1u8)
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0096_f400,
            crate::ai::process_lists::remove_actor_from_temp_change_list(
                e,
                crate::word_as(PROCESS_LISTS),
                crate::word_as(actor)
            )
        );
    }
    let not_alarmed = !e.vcall(actor, 0x304, &args![]).bool();
    let mut already_target = false;
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x0049_3bb0,
        crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
    {
        if e.vcall(actor, 0x428, &args![]).u32() == 0 {
            already_target = true;
        } else {
            let controller = e.vcall(actor, 0x428, &args![]).u32();
            if typed_call!(
                crate::ai::FAMILY,
                0x0097_fa10,
                crate::ai::methods::combat_controller_is_actora_combat_target(
                    e,
                    crate::word_as(controller),
                    crate::word_as(target)
                )
            )
            .into_ret()
            .bool()
            {
                already_target = true;
            }
        }
    }
    if !already_target && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(
            process,
            0x33c,
            &args![
                actor,
                target,
                1u32,
                1u32,
                0u32,
                0u32,
                0u32,
                not_alarmed,
                0u32,
                1u32,
                0u32,
                1u32,
                0u32
            ],
        );
    }
    if !not_alarmed {
        typed_call!(
            crate::scripts::FAMILY,
            0x005c_1a30,
            crate::scripts::fields::tesscriptfunctions_write_u8_at_7c4(
                e,
                crate::word_as(Ptr::<()>::new(player)),
                crate::word_as(1u8)
            )
        );
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(process, 0x340, &args![actor, target]);
    }
    if e.vcall(actor, 0x428, &args![]).u32() != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        if e.vcall(process, 0x4c, &args![]).u32() != 0 {
            let target_part = actor + 0x94;
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            let spell = e.vcall(process, 0x4c, &args![]).u32();
            typed_call!(
                crate::magic::FAMILY,
                0x0081_5480,
                crate::magic::magic_caster::magic_caster_cast_spell(
                    e,
                    crate::word_as(actor + 0x88),
                    crate::word_as(spell),
                    crate::word_as(target_part),
                    crate::word_as(0u32)
                )
            );
        }
    }
    true
}

// Typed from 005c1b80
/// `Script::SetScaleFunction` (Xbox PDB): parses a float (default 0.0). When
/// the setting `011c3ea4` is above 1 the scale goes through the task queue
/// (task `0x113c`), otherwise `TESObjectREFR::SetScale(reference, scale)`
/// is called. True when the parameter parses.
pub fn script_set_scale_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([scale]) = parse_into(e, a, [0]) else {
        return false;
    };
    let scale = f32::from_bits(scale);
    if setting_value(e, SETTING_011C3EA4) > 1 {
        let queue = typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        )
        .into_ret()
        .u32();
        e.call(
            QUEUE_TASK,
            &args![queue, TASK_SET_SCALE, a.this_obj, scale as f64],
        );
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x005c_1c10,
            crate::cell_refs::methods::tes_object_refr_set_scale(
                e,
                crate::word_as(a.this_obj),
                crate::word_as(scale)
            )
        );
    }
    true
}

// Typed from 005c1c40
/// `Script::ModScaleFunction` (Xbox PDB): parses a float (default 0.0). For
/// a reference: adds it to the reference's scale, limits the sum to the
/// range from the float at `01016248` to the float at `010162c0` (compared
/// as `double`s read from `01011588` and `01011590`) and sets the scale.
/// True when the parameter parses.
pub fn script_mod_scale_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([amount]) = parse_into(e, a, [0]) else {
        return false;
    };
    if a.this_obj.is_null() {
        return true;
    }
    let scale = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7400,
        crate::cell_refs::refr_ownership::scale(e, crate::word_as(a.this_obj))
    )
    .into_ret()
    .f64();
    let mut scale = (scale + f32::from_bits(amount) as f64) as f32;
    if scale as f64 > e.global::<f64>(DOUBLE_TWO) {
        scale = e.global::<f32>(FLOAT_TWO);
    } else if (scale as f64) < e.global::<f64>(DOUBLE_HALF) {
        scale = e.global::<f32>(FLOAT_HALF);
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x005c_1c10,
        crate::cell_refs::methods::tes_object_refr_set_scale(
            e,
            crate::word_as(a.this_obj),
            crate::word_as(scale)
        )
    );
    true
}

// Typed from 005c1d40
/// `Script::AddSpellFunction` (Xbox PDB): parses a spell. For an actor
/// (cast of the reference): slot `0x3e0(spell)` adds it. On success the
/// result is `1.0`, `Actor Effect '<spell>' added to <actor>` is printed
/// and, for the player, an interface message (`"<setting prefix> <spell>"`,
/// happy icon, 2.0 seconds) is shown; on failure `Actor Effect '<spell>'
/// not added to <actor>` is printed. The prints do not depend on the echo
/// setting. True when the parameter parses.
pub fn script_add_spell_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([spell]) = parse_into(e, a, [0]) else {
        return false;
    };
    if a.this_obj.is_null() {
        return true;
    }
    let actor = cast_to_actor(e, a.this_obj);
    if actor == 0 {
        return true;
    }
    if e.vcall(actor, 0x3e0, &args![spell]).bool() {
        e.mem.set_f64(a.result.addr(), 1.0);
        let actor_name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        let spell_name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(spell + 0x18))
        )
        .into_ret()
        .u32();
        console_print(e, &args![MSG_EFFECT_ADDED, spell_name, actor_name]);
        if actor == e.global::<u32>(PLAYER) {
            show_effect_added_message(e, spell);
        }
    } else {
        let actor_name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        let spell_name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(spell + 0x18))
        )
        .into_ret()
        .u32();
        console_print(e, &args![MSG_EFFECT_NOT_ADDED, spell_name, actor_name]);
    }
    true
}

/// The interface message `AddSpell` shows for the player.
fn show_effect_added_message(e: &mut Engine, spell: u32) {
    let message = e.mem.alloc(8);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(message))
    );
    let prefix = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(SETTING_ADDED_EFFECT_PREFIX))
    )
    .into_ret()
    .u32();
    let spell_name = typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(spell + 0x18))
    )
    .into_ret()
    .u32();
    e.call(
        BS_STRING_FORMAT,
        &args![message, FORMAT_TWO_STRINGS, spell_name, prefix],
    );
    let icon = e.mem.alloc(8);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(icon))
    );
    e.call(
        BS_STRING_FORMAT,
        &args![icon, FORMAT_STRING, TEXT_HAPPY_ICON],
    );
    let seconds = e.global::<f32>(FLOAT_TWO);
    let icon_text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, icon));
    let message_text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, message));
    e.call(
        SHOW_MESSAGE,
        &args![message_text, 0u32, icon_text, 0u32, seconds, 0u32],
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(icon))
    );
    e.mem.free(icon);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(message))
    );
    e.mem.free(message);
}

// Typed from 005c1f00
/// `Script::RemoveSpellFunction` (Xbox PDB): parses a spell. For an actor
/// (cast of the reference): slot `0x3e4(spell)` removes it; on success the
/// result is `1.0` and `Actor Effect '<spell>' removed from <actor>` is
/// printed, otherwise `Actor Effect '<spell>' not found in <actor>`. True
/// when the parameter parses.
pub fn script_remove_spell_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([spell]) = parse_into(e, a, [0]) else {
        return false;
    };
    if a.this_obj.is_null() {
        return true;
    }
    let actor = cast_to_actor(e, a.this_obj);
    if actor == 0 {
        return true;
    }
    if e.vcall(actor, 0x3e4, &args![spell]).bool() {
        e.mem.set_f64(a.result.addr(), 1.0);
        let actor_name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        let spell_name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(spell + 0x18))
        )
        .into_ret()
        .u32();
        console_print(e, &args![MSG_EFFECT_REMOVED, spell_name, actor_name]);
    } else {
        let actor_name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        let spell_name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(spell + 0x18))
        )
        .into_ret()
        .u32();
        console_print(e, &args![MSG_EFFECT_NOT_FOUND, spell_name, actor_name]);
    }
    true
}

// Typed from 005c1fe0
/// `Script::CastImmediateOnSelfFunction` (Xbox PDB): parses a spell. For a
/// reference and a spell (whose slot `0x18` is not 4): interrupts the
/// caster (slot `0x198`), and, when the reference's cell (`+0x40`) and
/// both `IsCellLoaded` checks (flag 1 and 0) hold, casts through the
/// caster's slot `0xc(spell, 0, slot 0x19c answer, 1.0, 0)`. True when the
/// parameter parses.
pub fn script_cast_immediate_on_self_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([spell]) = parse_into(e, a, [0]) else {
        return false;
    };
    if a.this_obj.is_null() {
        return true;
    }
    if spell == 0 || e.vcall(spell, 0x18, &args![]).u32() == 4 {
        return true;
    }
    let this = a.this_obj.addr();
    let caster = e.vcall(this, 0x198, &args![]).u32();
    let source = e.vcall(this, 0x19c, &args![]).u32();
    typed_call!(
        crate::magic::FAMILY,
        0x0081_5b00,
        crate::magic::magic_caster::magic_caster_interrupt_cast(e, crate::word_as(caster))
    );
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(a.this_obj))
    )
    .into_ret()
    .u32();
    if cell != 0 {
        let tes = e.global::<u32>(TES_SINGLETON);
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_11e0,
            crate::cell_refs::attach::is_cell_loaded(
                e,
                crate::word_as(tes),
                crate::word_as(cell),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .bool()
        {
            let tes = e.global::<u32>(TES_SINGLETON);
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_11e0,
                crate::cell_refs::attach::is_cell_loaded(
                    e,
                    crate::word_as(tes),
                    crate::word_as(cell),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .bool()
            {
                e.vcall(caster, 0xc, &args![spell, 0u32, source, 1.0f32, 0u32]);
            }
        }
    }
    true
}

// Typed from 005c21e0
/// Parses a form and a number (default 0) and plays the form's sound
/// through a sound handle (`GetSoundHandleByNumericID(form id, flags)`,
/// flags `0x101` plus `0x40000000` for a number of 0 or less and `0x20`
/// for a greater one), without a position. True, also when the parameters
/// do not parse.
pub fn fn_005c21e0(e: &mut Engine, a: ScriptArgs) -> bool {
    let handle = e.mem.alloc(12);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
    );
    if let Some([form, number]) = parse_into(e, a, [0, 0]) {
        let high = if (number as i32) <= 0 {
            0
        } else {
            0xc000_0020u32
        };
        let flags = high.wrapping_add(0x4000_0000) | 0x101;
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        play_sound_handle(e, handle, form_id, flags);
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
        );
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
    );
    e.mem.free(handle);
    true
}

/// Asks the audio singleton for the sound `form_id` with `flags` and copies
/// the answer into `handle`.
fn play_sound_handle(e: &mut Engine, handle: u32, form_id: u32, flags: u32) {
    let temporary = e.mem.alloc(12);
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    )
    .into_ret()
    .u32();
    let found = e
        .call(
            AUDIO_SOUND_HANDLE_BY_ID,
            &args![audio, temporary, form_id, flags],
        )
        .u32();
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8900,
        crate::extra_data::access::sound_handle_copy(
            e,
            crate::word_as(handle),
            crate::word_as(found)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
    );
    e.mem.free(temporary);
}

// Typed from 005c22f0
/// Parses a form. For a reference with a slot `0x1d0` object: plays the
/// form's sound (flags `0x102`) at the reference's position (slot `0x1f4`),
/// following the object (slot `0x1d0`). True when the parameter parses,
/// false otherwise.
pub fn fn_005c22f0(e: &mut Engine, a: ScriptArgs) -> bool {
    let handle = e.mem.alloc(12);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
    );
    let mut result = false;
    if let Some([form]) = parse_into(e, a, [0]) {
        if !a.this_obj.is_null() {
            let this = a.this_obj.addr();
            if e.vcall(this, 0x1d0, &args![]).u32() != 0 {
                let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
                play_sound_handle(e, handle, form_id, 0x102);
                let position = e.vcall(this, 0x1f4, &args![]).u32();
                let x = e.mem.u32(position);
                let y = e.mem.u32(position + 4);
                let z = e.mem.u32(position + 8);
                e.call(
                    SOUND_HANDLE_SET_POSITION,
                    &args![
                        handle,
                        f32::from_bits(x),
                        f32::from_bits(y),
                        f32::from_bits(z)
                    ],
                );
                let object = match jip_sound_node(e, this) {
                    Some(node) => node,
                    None => e.vcall(this, 0x1d0, &args![]).u32(),
                };
                typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8f20,
                    crate::bs_audio::handle::set_object_to_follow(
                        e,
                        crate::word_as(handle),
                        crate::word_as(object)
                    )
                );
                typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8830,
                    crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
                );
            }
        }
        result = true;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
    );
    e.mem.free(handle);
    result
}

/// JIP LN NVSE's G34 (`SAFE_WRITE_BUF(0x5C240D, ...)`, step 3.9): the object the sound follows is read
/// as the reference's root node where the exe asks slot `0x1D0`. The fixes' bit is tested first; then
/// JIP's handler at `0x5C240D` gets the reference and answers the node (`None`: the exe's call).
fn jip_sound_node(e: &mut Engine, this: u32) -> Option<u32> {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES == 0 {
        return None;
    }
    e.site(0x005c_240d, &[this])
}

// Typed from 005c2460
/// Parses one text parameter (up to 512 characters) into a buffer and
/// ignores it; the parse result is not checked. True.
pub fn fn_005c2460(e: &mut Engine, a: ScriptArgs) -> bool {
    let text = e.mem.alloc(TEXT_PARAMETER_SIZE);
    parse(e, a, &[text]);
    e.mem.free(text);
    true
}

// Typed from 005c2500
/// Parses a float (default 1.0); when it parses, calls
/// `BSAudio::MuteType(0x18002003, truncated float * 1000, 6000)` on the
/// audio singleton (the float is truncated toward zero). True.
pub fn fn_005c2500(e: &mut Engine, a: ScriptArgs) -> bool {
    if let Some([seconds]) = parse_into(e, a, [1.0f32.to_bits()]) {
        let seconds = f32::from_bits(seconds);
        // `FISTP` with truncation: values outside the 64-bit range give the
        // "integer indefinite" value, whose low word is 0.
        let whole = if seconds.is_nan() || seconds.abs() >= 9.223_372e18 {
            0
        } else {
            seconds.trunc() as i64 as u32
        };
        let milliseconds = whole.wrapping_mul(1000);
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        )
        .into_ret()
        .u32();
        e.call(
            AUDIO_MUTE_TYPE,
            &args![audio, 0x1800_2003u32, milliseconds, 6000u32],
        );
    }
    true
}

// Typed from 005c2580
/// Parses a number and stores whether it is non-zero in the byte at
/// `011cabb8` ([`fn_005c25e0`]). True when it parses.
pub fn fn_005c2580(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        crate::scripts::FAMILY,
        0x005c_25e0,
        crate::scripts::fields::tesscriptfunctions_write_global_u8_2(
            e,
            crate::word_as((value != 0) as u8)
        )
    );
    true
}

/// Whether the variable list of `script` is empty (`fastcall` pair
/// [`SCRIPT_VARIABLE_LIST`] and [`LIST_IS_EMPTY`]).
fn script_has_no_variables(e: &mut Engine, script: u32) -> bool {
    let list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43e0,
        crate::scripts::commands::fn_005d43e0(e, crate::word_as(script))
    )
    .into_ret()
    .u32();
    typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list))
}

/// Prints one line per variable of the script (`<script>-><variable> =
/// <value>`): references as a form id, integers as `%d`, the rest as
/// `%0.4f`. Stops at the end of the list, at a node without an item or when
/// `locals` is null.
fn print_script_variables(e: &mut Engine, script: u32, locals: u32) {
    let mut node = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43e0,
        crate::scripts::commands::fn_005d43e0(e, crate::word_as(script))
    )
    .into_ret()
    .u32();
    while locals != 0 && node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        let index = e.mem.u32(item);
        if typed_call!(
            crate::scripts::FAMILY,
            0x005a_9480,
            crate::scripts::tesscript::fn_005a9480(
                e,
                crate::word_as(locals),
                crate::word_as(index)
            )
        )
        .into_ret()
        .bool()
        {
            let form_id = e.mem.alloc(4);
            e.mem.set_u32(form_id, 0);
            let value = typed_call!(
                crate::scripts::FAMILY,
                0x005a_9140,
                crate::scripts::value::get_variable(
                    e,
                    crate::word_as(locals),
                    crate::word_as(index),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .f64();
            let value_slot = e.mem.alloc(8);
            e.mem.set_f64(value_slot, value);
            typed_call!(
                crate::scripts::FAMILY,
                0x005a_cc90,
                crate::scripts::tesscript::fn_005acc90(
                    e,
                    crate::word_as(form_id),
                    crate::word_as(value_slot)
                )
            );
            let form = e.mem.u32(form_id);
            let name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item + 0x18));
            let script_name = e.vcall(script, 0x130, &args![]).u32();
            console_print(e, &args![MSG_VARIABLE_REFERENCE, script_name, name, form]);
            e.mem.free(value_slot);
            e.mem.free(form_id);
        } else if e.mem.u8(item + 0x10) != 0 {
            let value = typed_call!(
                crate::scripts::FAMILY,
                0x005a_9140,
                crate::scripts::value::get_variable(
                    e,
                    crate::word_as(locals),
                    crate::word_as(index),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .f64();
            let integer = truncate_to_int(e, value);
            let name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item + 0x18));
            let script_name = e.vcall(script, 0x130, &args![]).u32();
            console_print(e, &args![MSG_VARIABLE_INTEGER, script_name, name, integer]);
        } else {
            let value = typed_call!(
                crate::scripts::FAMILY,
                0x005a_9140,
                crate::scripts::value::get_variable(
                    e,
                    crate::word_as(locals),
                    crate::word_as(index),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .f64();
            let name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item + 0x18));
            let script_name = e.vcall(script, 0x130, &args![]).u32();
            console_print(e, &args![MSG_VARIABLE_FLOAT, script_name, name, value]);
        }
    }
}

// Typed from 005c3450
/// `Script::ShowVarsFunction` (Xbox PDB): prints the script variables of
/// the reference (`No variables in script <name>` for none), then those of
/// every inventory item that has a script (when the reference has a
/// container); when neither printed anything, prints the global variables
/// (`--- Global Variables ---`, one line per global by its type letter:
/// `f` float, `l` and `s` integer, the short as a signed 16-bit value).
/// True; the parameters are not parsed.
pub fn script_show_vars_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let mut show_globals = true;
    if !a.this_obj.is_null() {
        let this = a.this_obj.addr();
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_73c0,
            crate::cell_refs::refr_ownership::script_pointer(e, crate::word_as(this))
        )
        .into_ret()
        .u32()
            != 0
        {
            let script = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_73c0,
                crate::cell_refs::refr_ownership::script_pointer(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            let locals = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_73e0,
                crate::cell_refs::refr_ownership::script_variables(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            if script_has_no_variables(e, script) {
                let name = e.vcall(script, 0x130, &args![]).u32();
                console_print(e, &args![MSG_NO_VARIABLES, name]);
            } else {
                print_script_variables(e, script, locals);
            }
            show_globals = false;
        }
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d310,
            crate::cell_refs::script::has_container(e, crate::word_as(this))
        )
        .into_ret()
        .u32()
            != 0
        {
            let changes = typed_call!(
                crate::forms::FAMILY,
                0x004b_f220,
                crate::forms::component_queries::inventory_changes_get_inventory_changes(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .u32();
            let count = typed_call!(
                crate::forms::FAMILY,
                0x004c_8fd0,
                crate::forms::actor_inventory::visible_stack_count(
                    e,
                    crate::word_as(changes),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .i32();
            let mut index = 0i32;
            while index < count {
                let item = typed_call!(
                    crate::forms::FAMILY,
                    0x004c_94f0,
                    crate::forms::actor_inventory::stack_by_index(
                        e,
                        crate::word_as(changes),
                        crate::word_as(index)
                    )
                )
                .into_ret()
                .u32();
                if item != 0
                    && typed_call!(
                        crate::forms::FAMILY,
                        0x004b_de40,
                        crate::forms::record_streams::item_change_get_script(
                            e,
                            crate::word_as(item)
                        )
                    )
                    .into_ret()
                    .u32()
                        != 0
                {
                    let script = typed_call!(
                        crate::forms::FAMILY,
                        0x004b_de40,
                        crate::forms::record_streams::item_change_get_script(
                            e,
                            crate::word_as(item)
                        )
                    )
                    .into_ret()
                    .u32();
                    let locals = typed_call!(
                        crate::forms::FAMILY,
                        0x004b_dea0,
                        crate::forms::record_streams::item_change_get_script_locals(
                            e,
                            crate::word_as(item)
                        )
                    )
                    .into_ret()
                    .u32();
                    if script_has_no_variables(e, script) {
                        let name = e.vcall(script, 0x130, &args![]).u32();
                        console_print(e, &args![MSG_NO_VARIABLES, name]);
                    } else {
                        print_script_variables(e, script, locals);
                    }
                    show_globals = false;
                }
                index += 1;
            }
        }
    }
    if show_globals {
        print_global_variables(e);
    }
    true
}

/// The global variable listing of `ShowVars`.
fn print_global_variables(e: &mut Engine) {
    let handler = e.global::<u32>(DATA_HANDLER);
    let mut list = typed_call!(
        crate::forms::FAMILY,
        0x0046_1190,
        crate::forms::unplaced_members::member_e8(e, crate::word_as(handler))
    )
    .into_ret()
    .u32();
    if list == 0 || typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        return;
    }
    console_print(e, &args![HEADER_GLOBAL_VARIABLES]);
    while list != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let global = e.mem.u32(slot);
        if global != 0 {
            let kind = typed_call!(
                crate::cell_refs::FAMILY,
                0x0052_9ea0,
                crate::cell_refs::fields::imagespacemodifierinstance_read_u8_at_20(
                    e,
                    crate::word_as(global)
                )
            )
            .into_ret()
            .u8();
            match kind {
                b'f' => {
                    let value = typed_call!(
                        crate::multibound::FAMILY,
                        0x0052_6ac0,
                        crate::multibound::bsmultiboundcapsule::fn_00526ac0(
                            e,
                            crate::word_as(global)
                        )
                    )
                    .into_ret()
                    .f64();
                    let name = e.vcall(global, 0x130, &args![]).u32();
                    console_print(e, &args![MSG_GLOBAL_FLOAT, name, value]);
                }
                b'l' => {
                    let value = typed_call!(
                        crate::multibound::FAMILY,
                        0x0052_6ac0,
                        crate::multibound::bsmultiboundcapsule::fn_00526ac0(
                            e,
                            crate::word_as(global)
                        )
                    )
                    .into_ret()
                    .f64();
                    let integer = truncate_to_int(e, value);
                    let name = e.vcall(global, 0x130, &args![]).u32();
                    console_print(e, &args![MSG_GLOBAL_INTEGER, name, integer]);
                }
                b's' => {
                    let value = typed_call!(
                        crate::multibound::FAMILY,
                        0x0052_6ac0,
                        crate::multibound::bsmultiboundcapsule::fn_00526ac0(
                            e,
                            crate::word_as(global)
                        )
                    )
                    .into_ret()
                    .f64();
                    let integer = truncate_to_int(e, value) as u16 as i16 as i32;
                    let name = e.vcall(global, 0x130, &args![]).u32();
                    console_print(e, &args![MSG_GLOBAL_INTEGER, name, integer]);
                }
                _ => {}
            }
        }
        list = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list));
    }
}

// Typed from 005c3960
/// `Script::ShowQuestVarsFunction` (Xbox PDB): parses a quest. For a
/// quest: prints the variables of its script (`No script variables on
/// quest <name>` for none), then the quest state: `Running?`, `Current
/// stage:` and `Priority:` (the byte at `+1` of the quest flags). True when
/// the parameter parses.
pub fn script_show_quest_vars_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([quest]) = parse_into(e, a, [0]) else {
        return false;
    };
    if quest != 0 {
        if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, quest + 0x18)) != 0 {
            let script = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, quest + 0x18));
            let locals = typed_call!(
                crate::scripts::FAMILY,
                0x0059_e300,
                crate::scripts::conditions::fn_0059e300(e, crate::word_as(quest))
            )
            .into_ret()
            .u32();
            if script_has_no_variables(e, script) {
                let name = e.vcall(quest, 0x138, &args![]).u32();
                console_print(e, &args![MSG_NO_QUEST_VARIABLES, name]);
            } else {
                print_script_variables(e, script, locals);
            }
        }
        console_print(e, &args![HEADER_QUEST_STATE]);
        let running = typed_call!(
            crate::game_update::FAMILY,
            0x0045_5620,
            crate::game_update::scripts::quest_running(e, crate::word_as(quest))
        )
        .into_ret()
        .bool();
        let text = if running { TEXT_YES } else { TEXT_NO };
        console_print(e, &args![MSG_QUEST_RUNNING, text]);
        let stage = typed_call!(
            crate::scripts::FAMILY,
            0x0060_d700,
            crate::scripts::quest_state::tes_quest_current_stage(e, crate::word_as(quest))
        )
        .into_ret()
        .u32();
        console_print(e, &args![MSG_QUEST_STAGE, stage]);
        let priority = typed_call!(
            crate::scripts::FAMILY,
            0x005c_3bd0,
            crate::scripts::methods::tesscriptfunctions_query_quest_flags_address(
                e,
                crate::word_as(Ptr::<()>::new(quest))
            )
        )
        .into_ret()
        .u8();
        console_print(e, &args![MSG_QUEST_PRIORITY, priority]);
    }
    true
}

// Typed from 005c3cf0
/// `Script::ShowAnimFunction` (Xbox PDB): the animation debug dump of a
/// reference that has an animation object (slot `0x1e4`) and is an actor
/// (slot `0x100`). For the actor (cast): process level, weapon drawn
/// flags, animation action, life state, sit/sleep state, knock state,
/// whether it has a ragdoll, its combat controller's target and its
/// current package target. Then the animation object: the loading count,
/// one line per animation slot that has an entry (slot name -> group
/// type/weapon/move names) and the idle animations (`+0x124` and `+0x128`).
/// True; the parameters are not parsed.
pub fn script_show_anim_function(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return true;
    }
    let this = a.this_obj.addr();
    if e.vcall(this, 0x1e4, &args![]).u32() == 0 {
        return true;
    }
    if !e.vcall(this, 0x100, &args![]).bool() {
        return true;
    }
    let actor = cast_to_actor(e, a.this_obj);
    if actor != 0 {
        show_actor_state(e, actor);
    }
    let animation = e.vcall(this, 0x1e4, &args![]).u32();
    if animation != 0 {
        show_animation_state(e, animation);
    }
    true
}

/// The actor part of `ShowAnim`.
fn show_actor_state(e: &mut Engine, actor: u32) {
    console_print(e, &args![HEADER_ACTOR_VARIABLES]);
    if typed_call!(
        crate::ai::FAMILY,
        0x0093_1850,
        crate::ai::mobile_object::current_process_type(e, crate::word_as(actor))
    )
    .into_ret()
    .i32()
        != -1
    {
        let level = typed_call!(
            crate::ai::FAMILY,
            0x0093_1850,
            crate::ai::mobile_object::current_process_type(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        let name = e
            .mem
            .u32(PROCESS_LEVEL_NAMES.wrapping_add(level.wrapping_mul(4)));
        console_print(e, &args![MSG_PROCESS_LEVEL, name]);
    }
    let first_process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    let second_process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    let is_drawn = e.vcall(first_process, 0x454, &args![]).u8() as u32;
    let wants_drawn = e.vcall(second_process, 0x44c, &args![]).u8() as u32;
    console_print(e, &args![MSG_WEAPON_DRAWN, wants_drawn, is_drawn]);
    if typed_call!(
        crate::ai::FAMILY,
        0x008a_7570,
        crate::ai::actor_steps::anim_action(e, crate::word_as(actor))
    )
    .into_ret()
    .i32()
        != -1
    {
        let action = typed_call!(
            crate::ai::FAMILY,
            0x008a_7570,
            crate::ai::actor_steps::anim_action(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        let name = e
            .mem
            .u32(ANIM_ACTION_NAMES.wrapping_add(action.wrapping_mul(4)));
        console_print(e, &args![MSG_ANIMATION_ACTION, name]);
    }
    let life_state = typed_call!(
        crate::dispatch::FAMILY,
        0x004f_8960,
        crate::dispatch::refs::word_108(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    let name = e
        .mem
        .u32(LIFE_STATE_NAMES.wrapping_add(life_state.wrapping_mul(4)));
    console_print(e, &args![MSG_LIFE_STATE, name]);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    let state = e.vcall(process, 0x4bc, &args![]).u32();
    let name = e
        .mem
        .u32(SIT_SLEEP_STATE_NAMES.wrapping_add(state.wrapping_mul(4)));
    console_print(e, &args![MSG_SIT_SLEEP_STATE, name]);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    let state = e.vcall(process, 0x40c, &args![]).u32();
    let name = e
        .mem
        .u32(KNOCK_STATE_NAMES.wrapping_add(state.wrapping_mul(4)));
    console_print(e, &args![MSG_KNOCK_STATE, name]);
    let has_ragdoll = e.vcall(actor, 0x38c, &args![]).bool();
    let text = if has_ragdoll { TEXT_YES } else { TEXT_NO };
    console_print(e, &args![MSG_HAS_RAGDOLL, text]);
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x0049_3bb0,
        crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
        && e.vcall(actor, 0x42c, &args![]).u32() != 0
    {
        let target = e.vcall(actor, 0x42c, &args![]).u32();
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, target));
        let target = e.vcall(actor, 0x42c, &args![]).u32();
        let name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(target))
        )
        .into_ret()
        .u32();
        console_print(e, &args![MSG_IN_COMBAT_WITH, name, form_id]);
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x0088_1650,
        crate::ai::actor_core_packages::current_package_target(e, crate::word_as(actor))
    )
    .into_ret()
    .u32()
        != 0
    {
        let target = typed_call!(
            crate::ai::FAMILY,
            0x0088_1650,
            crate::ai::actor_core_packages::current_package_target(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, target));
        let target = typed_call!(
            crate::ai::FAMILY,
            0x0088_1650,
            crate::ai::actor_core_packages::current_package_target(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        let name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(target))
        )
        .into_ret()
        .u32();
        console_print(e, &args![MSG_PACKAGE_TARGET, name, form_id]);
    }
}

/// The animation object part of `ShowAnim`.
fn show_animation_state(e: &mut Engine, animation: u32) {
    console_print(e, &args![HEADER_ANIMATION]);
    let loading = typed_call!(
        crate::animation::FAMILY,
        0x0049_bd30,
        crate::animation::bs_group::fn_0049bd30(e, crate::word_as(animation))
    )
    .into_ret()
    .u32();
    console_print(e, &args![MSG_ANIMS_LOADING, loading]);
    for slot in 0..8u32 {
        if typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                crate::word_as(slot)
            )
        )
        .addr()
            == 0
        {
            continue;
        }
        let group = typed_call!(
            crate::extra_data::FAMILY,
            0x0043_01b0,
            crate::extra_data::objects::sequence_word(
                e,
                crate::word_as(animation),
                crate::word_as(slot)
            )
        )
        .into_ret()
        .u16() as u32;
        let group_type = typed_call!(
            crate::animation::FAMILY,
            0x005f_2440,
            crate::animation::anim_group::type_of(e, crate::word_as(group))
        )
        .into_ret()
        .u32();
        let type_name = e
            .mem
            .u32(ANIM_GROUP_TABLE.wrapping_add(group_type.wrapping_mul(0x24)));
        let weapon = typed_call!(
            crate::animation::FAMILY,
            0x005f_2400,
            crate::animation::anim_group::weapon_of(e, crate::word_as(group))
        )
        .into_ret()
        .u32();
        let weapon_name = e
            .mem
            .u32(ANIM_WEAPON_NAMES.wrapping_add(weapon.wrapping_mul(4)));
        let movement = typed_call!(
            crate::animation::FAMILY,
            0x005f_23c0,
            crate::animation::anim_group::movement_of(e, crate::word_as(group))
        )
        .into_ret()
        .u32();
        let move_name = e
            .mem
            .u32(ANIM_MOVE_NAMES.wrapping_add(movement.wrapping_mul(4)));
        let slot_name = e.mem.u32(ANIM_SLOT_NAMES + 4 * slot);
        console_print(
            e,
            &args![
                MSG_ANIMATION_SLOT,
                slot_name,
                move_name,
                weapon_name,
                type_name
            ],
        );
    }
    for (offset, format) in [(0x124u32, MSG_IDLE_ANIM), (0x128, MSG_IDLE_ANIM_QUEUED)] {
        if typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, animation + offset)
        ) != 0
        {
            let idle = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, animation + offset)
            );
            let form = typed_call!(
                crate::ai_queries::FAMILY,
                0x0055_b980,
                crate::ai_queries::queries::word_at_2c(e, crate::word_as(idle))
            )
            .into_ret()
            .u32();
            let name = e.vcall(form, 0x130, &args![]).u32();
            console_print(e, &args![format, name]);
        }
    }
}

// ---- CalcLowPathToPoint (005c25f0) ---------------------------------------------

// Path building and the navigation mesh search.
/// `TeleportPath::TeleportPath` (Xbox PDB), `fastcall` on a `0x38`-byte
/// object.
const TELEPORT_PATH_CONSTRUCT: u32 = 0x006f_48b0;
/// `TeleportPath::~TeleportPath` (Xbox PDB), `fastcall`.
const TELEPORT_PATH_DESTRUCT: u32 = 0x006f_4930;
/// `TeleportPath::ComputeLength` (Xbox PDB), `fastcall`: the length in
/// `ST0`.
const TELEPORT_PATH_COMPUTE_LENGTH: u32 = 0x006f_49c0;
/// `thiscall(index)` on the path: the entry `*(this + 4) + 0xc * index`
/// (a byte at `+0`, words at `+4` and `+8`: the world space or the cell of
/// the entry).
const TELEPORT_PATH_ENTRY: u32 = 0x006a_1440;
/// `thiscall(index)` on the door array (the path at `+0x10`): the element
/// `*(this + 4) + 0x10 * index`, whose first word is the door reference and
/// whose position starts at `+4`.
const PATH_DOOR_ELEMENT: u32 = 0x0055_8dd0;
/// `fastcall`: whether the word at `this + 8` (the count) is 0.
const COUNT_IS_ZERO: u32 = 0x0076_b610;
/// `ActorLockData::ActorLockData` (Xbox PDB), `thiscall(actor)` on a
/// `0xc`-byte object.
const ACTOR_LOCK_DATA_CONSTRUCT: u32 = 0x0050_2670;
/// `PathingLocation::PathingLocation_ov3` (Xbox PDB), `thiscall(reference)`
/// on a `0x28`-byte object; returns `this`.
const PATHING_LOCATION_FROM_REFERENCE: u32 = 0x006d_cd70;
/// `PathingLocation::PathingLocation_ov7` (Xbox PDB), `thiscall(position,
/// entry word +8, entry word +4)`; returns `this`.
const PATHING_LOCATION_FROM_PARTS: u32 = 0x006d_cee0;
/// `PathingLocation::PathingLocation_ov2` (Xbox PDB), `thiscall(source)`:
/// copies a location; returns `this`.
const PATHING_LOCATION_COPY: u32 = 0x006d_cc40;
/// `PathingLocation::ResolveNavMeshInfo` (Xbox PDB), `thiscall(flag)`.
const PATHING_LOCATION_RESOLVE: u32 = 0x006d_d6f0;
/// `PathingLocation::GetBestNavMeshInfo` (Xbox PDB), `fastcall`.
const PATHING_LOCATION_BEST: u32 = 0x006d_d540;
/// `fastcall`: the destructor of a location (it only stores the vtable).
const PATHING_LOCATION_DESTRUCT: u32 = 0x004f_f7e0;
/// `Pathing::BuildLowPath` (Xbox PDB), `cdecl(start, goal, path, lock data,
/// flag)`.
const BUILD_LOW_PATH: u32 = 0x006d_4f70;
/// `fastcall`: constructor of the navigation mesh search object (about
/// `0x2100` bytes).
const NAV_SEARCH_CONSTRUCT: u32 = 0x006b_8340;
/// Its destructor, `fastcall`.
const NAV_SEARCH_DESTRUCT: u32 = 0x006b_8420;
/// `thiscall(lock data, start position, start info, goal position, goal
/// info, output a, output b, flag)` on the search object: whether a path
/// was found.
const NAV_SEARCH_RUN: u32 = 0x006b_8c50;
/// `fastcall` constructor of the first output object of the search (`0x10`
/// bytes).
const SEARCH_OUTPUT_A_CONSTRUCT: u32 = 0x005e_0510;
/// Its destructor.
const SEARCH_OUTPUT_A_DESTRUCT: u32 = 0x005e_0540;
/// `fastcall` constructor of the second output object (`0x10` bytes; the
/// word at `+8` is its count and `+4` its array).
const SEARCH_OUTPUT_B_CONSTRUCT: u32 = 0x005e_04c0;
/// Its destructor.
const SEARCH_OUTPUT_B_DESTRUCT: u32 = 0x005e_04f0;
/// `TESObjectREFR::GetLinkedDoorTeleportPosition` (Xbox PDB), `fastcall`:
/// the address of a position.
const DOOR_LINKED_POSITION: u32 = 0x0056_8fa0;
/// `fastcall` on a reference: a pointer read from its extra data list
/// (`00568e50`).
const REFERENCE_LINKED_ITEM: u32 = 0x0056_8e50;
/// `TESObjectREFR::GetLock` (Xbox PDB), `fastcall`.
const REFERENCE_LOCK: u32 = 0x0056_9160;
/// `fastcall` on a lock: bit 0 of the byte at `this + 8`.
const LOCK_IS_LOCKED: u32 = 0x0050_21a0;
/// `BSStringT<char>::operator=` (Xbox PDB), `thiscall(text)`: appends
/// the text to the string.
const BS_STRING_ASSIGN: u32 = 0x0040_4820;
/// `TESObjectDOOR::IsMinimalUse` (Xbox PDB), `fastcall`.
const DOOR_IS_MINIMAL_USE: u32 = 0x0051_8000;
/// `thiscall(out, other)`: stores `this - other` (three floats) in `out`;
/// returns `out`.
const VECTOR_DIFFERENCE: u32 = 0x0043_9ef0;
/// `fastcall`: the length of a vector, in `ST0`.
const VECTOR_LENGTH: u32 = 0x0045_7990;
/// `cdecl(index)`: the object of game value `index`, or 0.
const GAME_VALUE_OBJECT: u32 = 0x0048_39c0;
/// `Actor::GetCurrentSpeed` (Xbox PDB), `thiscall`: the speed in `ST0`.
const ACTOR_GET_CURRENT_SPEED: u32 = 0x008a_0b10;
/// `cdecl(second position, color, first position, color, 1)`: builds a
/// debug line object and returns it.
const DEBUG_LINE_OBJECT: u32 = 0x004b_3890;
/// `TES::AddTempDebugObject` (Xbox PDB), `thiscall(object, seconds)` on the
/// `TES` singleton.
const ADD_TEMP_DEBUG_OBJECT: u32 = 0x0045_8e20;
/// The game value index `CalcLowPathToPoint` asks [`GAME_VALUE_OBJECT`] for.
const GAME_VALUE_TRAVEL_FACTOR: u32 = 0x3a;
/// `3600.0` (`double`): the divisor of the travel time.
const DOUBLE_SECONDS_PER_HOUR: u32 = 0x0101_2640;
/// `30.0f`: how long the debug line stays.
const FLOAT_DEBUG_LINE_SECONDS: u32 = 0x0101_8f5c;
/// A colour (four floats) the debug line uses.
const DEBUG_LINE_COLOR: u32 = 0x011a_9c30;

// String literals.
/// `"Worldspace %s (%08x)"`
const MSG_WORLDSPACE: u32 = 0x0103_aae0;
/// `"Interior cell %s (%08x)"`
const MSG_INTERIOR_CELL: u32 = 0x0103_aac8;
/// `"Could not find navmesh path from Door %s (0x%08x) to Door %s
/// (0x%08x)"`
const MSG_NAVMESH_DOOR_TO_DOOR: u32 = 0x0103_aa80;
/// `"Could not find navmesh path from the Start to Door %s (0x%08x)"`
const MSG_NAVMESH_START_TO_DOOR: u32 = 0x0103_aa3c;
/// `"Could not find navmesh path from Door %s (0x%08x) to Goal"` (the game
/// prints it without its arguments)
const MSG_NAVMESH_DOOR_TO_GOAL: u32 = 0x0103_a96c;
/// `"Could not find navmesh path from the Start to Goal"`
const MSG_NAVMESH_START_TO_GOAL: u32 = 0x0103_a938;
/// `"Make sure that the navmeshes on the way are finalized and connected"`
const MSG_FINALIZE_NAVMESHES: u32 = 0x0103_a9f8;
/// `"Travel %f units"`
const MSG_TRAVEL: u32 = 0x0103_a9e4;
/// `"--Total distance: %.0f units."`
const MSG_TOTAL_DISTANCE: u32 = 0x0103_a918;
/// `"--Estimated Travel Time: %.2f game hours."`
const MSG_TRAVEL_TIME: u32 = 0x0103_a8ec;
/// `"No Path found."`
const MSG_NO_PATH_FOUND: u32 = 0x0103_a8dc;
/// `"Activate Door %s (%08x) (%s)"`
const MSG_ACTIVATE_DOOR: u32 = 0x0103_a9a8;
/// `"-Locked"`
const TEXT_LOCKED: u32 = 0x0103_a9dc;
/// `"-Disabled"`
const TEXT_DISABLED: u32 = 0x0103_a9d0;
/// `"-MinUse"`
const TEXT_MINIMAL_USE: u32 = 0x0103_a9c8;

/// Prints the world space (entry byte set) or cell of the path entry
/// `index` with its form id.
fn print_path_cell(e: &mut Engine, path: u32, index: u32) {
    let entry = typed_call!(
        crate::pathing::FAMILY,
        0x006a_1440,
        crate::pathing::navmesh::entry_12(e, crate::word_as(path), crate::word_as(index))
    )
    .into_ret()
    .u32();
    if e.mem.u8(entry) != 0 {
        let entry = typed_call!(
            crate::pathing::FAMILY,
            0x006a_1440,
            crate::pathing::navmesh::entry_12(e, crate::word_as(path), crate::word_as(index))
        )
        .into_ret()
        .u32();
        let world_space = e.mem.u32(entry + 4);
        let entry = typed_call!(
            crate::pathing::FAMILY,
            0x006a_1440,
            crate::pathing::navmesh::entry_12(e, crate::word_as(path), crate::word_as(index))
        )
        .into_ret()
        .u32();
        let form_id = typed_call!(
            leaf::FAMILY,
            0x0084_e3a0,
            leaf::word_at_c(e, e.mem.u32(entry + 4))
        );
        let name = e.vcall(world_space, 0x130, &args![]).u32();
        console_print(e, &args![MSG_WORLDSPACE, name, form_id]);
    } else {
        let entry = typed_call!(
            crate::pathing::FAMILY,
            0x006a_1440,
            crate::pathing::navmesh::entry_12(e, crate::word_as(path), crate::word_as(index))
        )
        .into_ret()
        .u32();
        let cell = e.mem.u32(entry + 8);
        let entry = typed_call!(
            crate::pathing::FAMILY,
            0x006a_1440,
            crate::pathing::navmesh::entry_12(e, crate::word_as(path), crate::word_as(index))
        )
        .into_ret()
        .u32();
        let form_id = typed_call!(
            leaf::FAMILY,
            0x0084_e3a0,
            leaf::word_at_c(e, e.mem.u32(entry + 8))
        );
        let name = e.vcall(cell, 0x130, &args![]).u32();
        console_print(e, &args![MSG_INTERIOR_CELL, name, form_id]);
    }
}

/// Builds the location the leg `index` of the path starts from (the player
/// for the first leg, else the previous door's position in the cell of the
/// entry `index`) and copies it into `copy`.
fn build_leg_start(e: &mut Engine, path: u32, array: u32, index: u32, player: u32, copy: u32) {
    let temporary = e.mem.alloc(0x30);
    let selected = if index == 0 {
        e.call(PATHING_LOCATION_FROM_REFERENCE, &args![temporary, player])
            .u32()
    } else {
        let entry = typed_call!(
            crate::pathing::FAMILY,
            0x006a_1440,
            crate::pathing::navmesh::entry_12(e, crate::word_as(path), crate::word_as(index))
        )
        .into_ret()
        .u32();
        let world_space = e.mem.u32(entry + 4);
        let entry = typed_call!(
            crate::pathing::FAMILY,
            0x006a_1440,
            crate::pathing::navmesh::entry_12(e, crate::word_as(path), crate::word_as(index))
        )
        .into_ret()
        .u32();
        let cell = e.mem.u32(entry + 8);
        let previous = typed_call!(
            crate::pathing::FAMILY,
            0x0055_8dd0,
            crate::pathing::navmesh::triangle_at(
                e,
                crate::word_as(array),
                crate::word_as(index - 1)
            )
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_cee0,
            crate::pathing::location::new_at(
                e,
                crate::word_as(temporary),
                crate::word_as(previous + 4),
                crate::word_as(cell),
                crate::word_as(world_space)
            )
        )
        .addr()
    };
    typed_call!(
        crate::pathing::FAMILY,
        0x006d_cc40,
        crate::pathing::location::copy(e, crate::word_as(copy), crate::word_as(selected))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x004f_f7e0,
        crate::forms::fields::write_save_game_vtable(e, crate::word_as(temporary))
    );
    e.mem.free(temporary);
}

/// Whether the navigation mesh search finds a path from `from` to `to`:
/// both locations must resolve their navigation mesh info; with
/// `check_output` the search's second output must also have only empty
/// words.
fn navmesh_path_exists(
    e: &mut Engine,
    from: u32,
    to: u32,
    lock_data: u32,
    avoid: bool,
    check_output: bool,
) -> bool {
    if !e.call(PATHING_LOCATION_RESOLVE, &args![from, 0u32]).bool() {
        return false;
    }
    if !e.call(PATHING_LOCATION_RESOLVE, &args![to, 0u32]).bool() {
        return false;
    }
    let search = e.mem.alloc(0x2200);
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_8340,
        crate::pathing::search::info_search_new(e, crate::word_as(search))
    );
    let output_a = e.mem.alloc(0x10);
    typed_call!(
        crate::scripts::FAMILY,
        0x005e_0510,
        crate::scripts::operations::tesscriptfunctions_construct_7(e, crate::word_as(output_a))
    );
    let output_b = e.mem.alloc(0x10);
    typed_call!(
        crate::scripts::FAMILY,
        0x005e_04c0,
        crate::scripts::operations::tesscriptfunctions_construct_6(e, crate::word_as(output_b))
    );
    let to_info = e.call(PATHING_LOCATION_BEST, &args![to]).u32();
    let to_position = e.mem.alloc(12);
    let to_position = typed_call!(
        crate::scripts::FAMILY,
        0x005c_3420,
        crate::scripts::quest_commands::copy_position_words(
            e,
            crate::word_as(to),
            crate::word_as(to_position)
        )
    )
    .addr();
    let from_info = e.call(PATHING_LOCATION_BEST, &args![from]).u32();
    let from_position = e.mem.alloc(12);
    let from_position = typed_call!(
        crate::scripts::FAMILY,
        0x005c_3420,
        crate::scripts::quest_commands::copy_position_words(
            e,
            crate::word_as(from),
            crate::word_as(from_position)
        )
    )
    .addr();
    let mut found = typed_call!(
        crate::pathing::FAMILY,
        0x006b_8c50,
        crate::pathing::info_search::run_from_locations(
            e,
            crate::word_as(search),
            crate::word_as(lock_data),
            crate::word_as(from_position),
            crate::word_as(from_info),
            crate::word_as(to_position),
            crate::word_as(to_info),
            crate::word_as(output_a),
            crate::word_as(output_b),
            crate::word_as(avoid)
        )
    )
    .into_ret()
    .bool();
    if found && check_output {
        let mut index = 0u32;
        while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, output_b)) {
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, output_b, index)
            );
            if e.mem.u32(slot) != 0 {
                found = false;
            }
            index += 1;
        }
    }
    typed_call!(
        crate::scripts::FAMILY,
        0x005e_04f0,
        crate::scripts::operations::bs_simple_array_destruct(e, crate::word_as(output_b))
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x005e_0540,
        crate::scripts::operations::bs_simple_array_destruct_2(e, crate::word_as(output_a))
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_8420,
        crate::pathing::info_search::info_search_dtor_body(e, crate::word_as(search))
    );
    e.mem.free(from_position);
    e.mem.free(to_position);
    e.mem.free(output_b);
    e.mem.free(output_a);
    e.mem.free(search);
    found
}

/// The length of the vector from `other` to `from` (`from - other`).
fn vector_distance(e: &mut Engine, from: u32, other: u32) -> f32 {
    let out = e.mem.alloc(12);
    let difference = typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(from),
            crate::word_as(out),
            crate::word_as(other)
        )
    )
    .addr();
    let length = typed_call!(
        crate::pathing::FAMILY,
        0x0045_7990,
        crate::pathing::point::length(e, crate::word_as(difference))
    )
    .into_ret()
    .f32();
    e.mem.free(out);
    length
}

/// What `CalcLowPathToPoint` prints about the door `index` of the path:
/// the activation line with the door's flags.
fn print_door_activation(e: &mut Engine, array: u32, index: u32) {
    let element = typed_call!(
        crate::pathing::FAMILY,
        0x0055_8dd0,
        crate::pathing::navmesh::triangle_at(e, crate::word_as(array), crate::word_as(index))
    )
    .addr();
    let door = e.mem.u32(element);
    let linked = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8e50,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
            e,
            crate::word_as(door)
        )
    )
    .into_ret()
    .u32();
    let text = e.mem.alloc(8);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
    );
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9160,
        crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(door))
    )
    .into_ret()
    .u32()
        != 0
    {
        let lock = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9160,
            crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(door))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::forms::FAMILY,
            0x0050_21a0,
            crate::forms::unplaced_a_004::flag_bit_0_at_8(e, crate::word_as(lock))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::magic::FAMILY,
                0x0040_4820,
                crate::magic::operations::bs_string_append(
                    e,
                    crate::word_as(text),
                    crate::word_as(TEXT_LOCKED)
                )
            );
        }
    }
    let mut disabled = typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, door));
    if !disabled {
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, linked));
        disabled = typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, target));
    }
    if disabled {
        typed_call!(
            crate::magic::FAMILY,
            0x0040_4820,
            crate::magic::operations::bs_string_append(
                e,
                crate::word_as(text),
                crate::word_as(TEXT_DISABLED)
            )
        );
    }
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, door));
    let mut minimal_use = typed_call!(
        crate::forms::FAMILY,
        0x0051_8000,
        crate::forms::operations::tes_object_door_is_minimal_use(e, crate::word_as(form))
    )
    .into_ret()
    .bool();
    if !minimal_use {
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, linked));
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, target));
        minimal_use = typed_call!(
            crate::forms::FAMILY,
            0x0051_8000,
            crate::forms::operations::tes_object_door_is_minimal_use(e, crate::word_as(form))
        )
        .into_ret()
        .bool();
    }
    if minimal_use {
        typed_call!(
            crate::magic::FAMILY,
            0x0040_4820,
            crate::magic::operations::bs_string_append(
                e,
                crate::word_as(text),
                crate::word_as(TEXT_MINIMAL_USE)
            )
        );
    }
    let element = typed_call!(
        crate::pathing::FAMILY,
        0x0055_8dd0,
        crate::pathing::navmesh::triangle_at(e, crate::word_as(array), crate::word_as(index))
    )
    .addr();
    let door = e.mem.u32(element);
    let flags_text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
    let element = typed_call!(
        crate::pathing::FAMILY,
        0x0055_8dd0,
        crate::pathing::navmesh::triangle_at(e, crate::word_as(array), crate::word_as(index))
    )
    .addr();
    let form_id = typed_call!(
        leaf::FAMILY,
        0x0084_e3a0,
        leaf::word_at_c(e, e.mem.u32(element))
    );
    let name = e.vcall(door, 0x130, &args![]).u32();
    console_print(e, &args![MSG_ACTIVATE_DOOR, name, form_id, flags_text]);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(text))
    );
    e.mem.free(text);
}

// Typed from 005c25f0
/// `Script::CalcLowPathToPointFunction` (Xbox PDB): parses a number (zero
/// means "do not avoid", passed to the path search) and two more that are
/// not used. Builds the teleport path from the player to the reference
/// (`Pathing::BuildLowPath`; `No Path found.` when there is none) and, when
/// it exists, prints for every door of the path its cell or world space,
/// then checks with the navigation mesh search that the way from the
/// previous door (or the player) to the door can be walked (otherwise the
/// two `Could not find navmesh path` lines and the finalize hint), prints
/// the travel distance, the door's flags (`-Locked`, `-Disabled`,
/// `-MinUse`) and `Activate Door`. After the last door it does the same
/// for the leg to the reference itself (the search there does not check the
/// output list), prints the totals (`ComputeLength`, divided by the
/// player's speed and `3600.0`, times the game value `0x3a`) and adds a
/// debug line from the player to the first door (or to the reference when
/// the path has no doors) that stays 30 seconds. True when the parameters
/// parse.
pub fn script_calc_low_path_to_point_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([avoid_word, _unused_1, _unused_2]) = parse_into(e, a, [0, 0, 0]) else {
        return false;
    };
    let avoid = avoid_word != 0;
    let player = e.global::<u32>(PLAYER);
    let reference = a.this_obj.addr();
    let path = e.mem.alloc(0x40);
    typed_call!(
        crate::pathing::FAMILY,
        0x006f_48b0,
        crate::pathing::teleport::teleport_path_new(e, crate::word_as(path))
    );
    // The array of doors, the start position and the goal position are
    // parts of the path object.
    let array = path + 0x10;
    let start_position = path + 0x20;
    let goal_position = path + 0x2c;
    let lock_data = e.mem.alloc(0x10);
    typed_call!(
        crate::door_lock::FAMILY,
        0x0050_2670,
        crate::door_lock::actor_lock_data_actor_lock_data(
            e,
            crate::word_as(lock_data),
            crate::word_as(player)
        )
    );
    let start = e.mem.alloc(0x30);
    e.call(PATHING_LOCATION_FROM_REFERENCE, &args![start, player]);
    let goal = e.mem.alloc(0x30);
    e.call(PATHING_LOCATION_FROM_REFERENCE, &args![goal, reference]);
    if !typed_call!(
        crate::pathing::FAMILY,
        0x006d_4f70,
        crate::pathing::pathfind_paths::pathing_build_low_path(
            e,
            crate::word_as(start),
            crate::word_as(goal),
            crate::word_as(path),
            crate::word_as(lock_data),
            crate::word_as(avoid)
        )
    )
    .into_ret()
    .bool()
    {
        console_print(e, &args![MSG_NO_PATH_FOUND]);
    } else {
        let from = e.mem.alloc(0x30);
        let to = e.mem.alloc(0x30);
        let mut index = 0u32;
        while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array)) {
            print_path_cell(e, path, index);
            build_leg_start(e, path, array, index, player, from);
            // The position of the door, in the cell of the entry.
            let entry = typed_call!(
                crate::pathing::FAMILY,
                0x006a_1440,
                crate::pathing::navmesh::entry_12(e, crate::word_as(path), crate::word_as(index))
            )
            .into_ret()
            .u32();
            let world_space = e.mem.u32(entry + 4);
            let entry = typed_call!(
                crate::pathing::FAMILY,
                0x006a_1440,
                crate::pathing::navmesh::entry_12(e, crate::word_as(path), crate::word_as(index))
            )
            .into_ret()
            .u32();
            let cell = e.mem.u32(entry + 8);
            let element = typed_call!(
                crate::pathing::FAMILY,
                0x0055_8dd0,
                crate::pathing::navmesh::triangle_at(
                    e,
                    crate::word_as(array),
                    crate::word_as(index)
                )
            )
            .addr();
            let door_position = e.mem.u32(element);
            let door_position = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8fa0,
                crate::cell_refs::operations::tes_object_refr_get_linked_door_teleport_position(
                    e,
                    crate::word_as(door_position)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::pathing::FAMILY,
                0x006d_cee0,
                crate::pathing::location::new_at(
                    e,
                    crate::word_as(to),
                    crate::word_as(door_position),
                    crate::word_as(cell),
                    crate::word_as(world_space)
                )
            );
            let found = navmesh_path_exists(e, from, to, lock_data, avoid, true);
            if !found {
                if index > 0 {
                    let element = typed_call!(
                        crate::pathing::FAMILY,
                        0x0055_8dd0,
                        crate::pathing::navmesh::triangle_at(
                            e,
                            crate::word_as(array),
                            crate::word_as(index)
                        )
                    )
                    .addr();
                    let door = e.mem.u32(element);
                    let previous_element = typed_call!(
                        crate::pathing::FAMILY,
                        0x0055_8dd0,
                        crate::pathing::navmesh::triangle_at(
                            e,
                            crate::word_as(array),
                            crate::word_as(index - 1)
                        )
                    )
                    .addr();
                    let previous_door = e.mem.u32(previous_element);
                    let element = typed_call!(
                        crate::pathing::FAMILY,
                        0x0055_8dd0,
                        crate::pathing::navmesh::triangle_at(
                            e,
                            crate::word_as(array),
                            crate::word_as(index)
                        )
                    )
                    .addr();
                    let form_id = typed_call!(
                        leaf::FAMILY,
                        0x0084_e3a0,
                        leaf::word_at_c(e, e.mem.u32(element))
                    );
                    let name = e.vcall(door, 0x130, &args![]).u32();
                    let previous_element = typed_call!(
                        crate::pathing::FAMILY,
                        0x0055_8dd0,
                        crate::pathing::navmesh::triangle_at(
                            e,
                            crate::word_as(array),
                            crate::word_as(index - 1)
                        )
                    )
                    .addr();
                    let previous_form_id = typed_call!(
                        leaf::FAMILY,
                        0x0084_e3a0,
                        leaf::word_at_c(e, e.mem.u32(previous_element))
                    );
                    let previous_name = e.vcall(previous_door, 0x130, &args![]).u32();
                    console_print(
                        e,
                        &args![
                            MSG_NAVMESH_DOOR_TO_DOOR,
                            previous_name,
                            previous_form_id,
                            name,
                            form_id
                        ],
                    );
                } else {
                    let element = typed_call!(
                        crate::pathing::FAMILY,
                        0x0055_8dd0,
                        crate::pathing::navmesh::triangle_at(
                            e,
                            crate::word_as(array),
                            crate::word_as(index)
                        )
                    )
                    .addr();
                    let door = e.mem.u32(element);
                    let element = typed_call!(
                        crate::pathing::FAMILY,
                        0x0055_8dd0,
                        crate::pathing::navmesh::triangle_at(
                            e,
                            crate::word_as(array),
                            crate::word_as(index)
                        )
                    )
                    .addr();
                    let form_id = typed_call!(
                        leaf::FAMILY,
                        0x0084_e3a0,
                        leaf::word_at_c(e, e.mem.u32(element))
                    );
                    let name = e.vcall(door, 0x130, &args![]).u32();
                    console_print(e, &args![MSG_NAVMESH_START_TO_DOOR, name, form_id]);
                }
                console_print(e, &args![MSG_FINALIZE_NAVMESHES]);
            }
            // The distance of the leg.
            let element = typed_call!(
                crate::pathing::FAMILY,
                0x0055_8dd0,
                crate::pathing::navmesh::triangle_at(
                    e,
                    crate::word_as(array),
                    crate::word_as(index)
                )
            )
            .addr();
            let door = e.mem.u32(element);
            let distance = if index > 0 {
                let position = e.vcall(door, 0x1f4, &args![]).u32();
                let previous = typed_call!(
                    crate::pathing::FAMILY,
                    0x0055_8dd0,
                    crate::pathing::navmesh::triangle_at(
                        e,
                        crate::word_as(array),
                        crate::word_as(index - 1)
                    )
                )
                .addr();
                vector_distance(e, previous + 4, position)
            } else {
                let position = e.vcall(door, 0x1f4, &args![]).u32();
                vector_distance(e, start_position, position)
            };
            console_print(e, &args![MSG_TRAVEL, distance as f64]);
            print_door_activation(e, array, index);
            typed_call!(
                crate::forms::FAMILY,
                0x004f_f7e0,
                crate::forms::fields::write_save_game_vtable(e, crate::word_as(to))
            );
            typed_call!(
                crate::forms::FAMILY,
                0x004f_f7e0,
                crate::forms::fields::write_save_game_vtable(e, crate::word_as(from))
            );
            index += 1;
        }
        // The last leg, to the reference itself.
        print_path_cell(e, path, index);
        build_leg_start(e, path, array, index, player, from);
        e.call(PATHING_LOCATION_FROM_REFERENCE, &args![to, reference]);
        let found = navmesh_path_exists(e, from, to, lock_data, avoid, false);
        if !found {
            if index > 0 {
                console_print(e, &args![MSG_NAVMESH_DOOR_TO_GOAL]);
            } else {
                console_print(e, &args![MSG_NAVMESH_START_TO_GOAL]);
            }
            console_print(e, &args![MSG_FINALIZE_NAVMESHES]);
        }
        let distance = if typed_call!(
            crate::scene::FAMILY,
            0x0076_b610,
            crate::scene::helpers::word_8_is_zero(e, crate::word_as(array))
        )
        .into_ret()
        .bool()
        {
            vector_distance(e, start_position, goal_position)
        } else {
            let previous = typed_call!(
                crate::pathing::FAMILY,
                0x0055_8dd0,
                crate::pathing::navmesh::triangle_at(
                    e,
                    crate::word_as(array),
                    crate::word_as(index - 1)
                )
            )
            .addr();
            vector_distance(e, previous + 4, goal_position)
        };
        console_print(e, &args![MSG_TRAVEL, distance as f64]);
        let total = typed_call!(
            crate::pathing::FAMILY,
            0x006f_49c0,
            crate::pathing::teleport::teleport_path_compute_length(e, crate::word_as(path))
        )
        .into_ret()
        .f32();
        let factor_object = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(GAME_VALUE_TRAVEL_FACTOR))
        )
        .into_ret()
        .u32();
        let speed = typed_call!(
            crate::ai::FAMILY,
            0x008a_0b10,
            crate::ai::actor_p3::actor_get_current_speed(e, crate::word_as(player))
        )
        .into_ret()
        .f64();
        let per_second = (total as f64 / speed) as f32;
        let per_hour = (per_second as f64 / e.global::<f64>(DOUBLE_SECONDS_PER_HOUR)) as f32;
        let factor = typed_call!(
            crate::multibound::FAMILY,
            0x0052_6ac0,
            crate::multibound::bsmultiboundcapsule::fn_00526ac0(e, crate::word_as(factor_object))
        )
        .into_ret()
        .f64();
        let hours = (factor * per_hour as f64) as f32;
        console_print(e, &args![MSG_TOTAL_DISTANCE, total as f64]);
        console_print(e, &args![MSG_TRAVEL_TIME, hours as f64]);
        // A debug line from the player to the first door, or to the
        // reference when the path has no door.
        let target = if typed_call!(
            crate::scene::FAMILY,
            0x0076_b610,
            crate::scene::helpers::word_8_is_zero(e, crate::word_as(array))
        )
        .into_ret()
        .bool()
        {
            reference
        } else {
            let element = typed_call!(
                crate::pathing::FAMILY,
                0x0055_8dd0,
                crate::pathing::navmesh::triangle_at(
                    e,
                    crate::word_as(array),
                    crate::word_as(0u32)
                )
            )
            .addr();
            e.mem.u32(element)
        };
        let target_position = e.vcall(target, 0x1f4, &args![]).u32();
        let player_position = e.vcall(player, 0x1f4, &args![]).u32();
        let line = typed_call!(
            crate::forms::FAMILY,
            0x004b_3890,
            crate::forms::impact_records::build_segment(
                e,
                crate::word_as(player_position),
                crate::word_as(DEBUG_LINE_COLOR),
                crate::word_as(target_position),
                crate::word_as(DEBUG_LINE_COLOR),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u32();
        let seconds = e.global::<f32>(FLOAT_DEBUG_LINE_SECONDS);
        let tes = e.global::<u32>(TES_SINGLETON);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8e20,
            crate::cell_refs::tes_p2::tes_add_temp_debug_object(
                e,
                crate::word_as(tes),
                crate::word_as(line),
                crate::word_as(seconds)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(to))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(from))
        );
        e.mem.free(to);
        e.mem.free(from);
    }
    typed_call!(
        crate::forms::FAMILY,
        0x004f_f7e0,
        crate::forms::fields::write_save_game_vtable(e, crate::word_as(goal))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x004f_f7e0,
        crate::forms::fields::write_save_game_vtable(e, crate::word_as(start))
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x006f_4930,
        crate::pathing::teleport::teleport_path_dtor(e, crate::word_as(path))
    );
    e.mem.free(goal);
    e.mem.free(start);
    e.mem.free(lock_data);
    e.mem.free(path);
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
        entry!(0x005b_c5f0, script_speak_sound_function(ScriptArgs) -> bool),
        entry!(0x005b_c950, script_help_function(ScriptArgs) -> bool),
        entry!(0x005b_cfe0, script_toggle_nav_mesh_function(ScriptArgs) -> bool),
        entry!(0x005b_d240, fn_005bd240(ScriptArgs) -> bool),
        entry!(0x005b_d300, fn_005bd300(ScriptArgs) -> bool),
        entry!(0x005b_d410, script_pick_ref_by_id_function(ScriptArgs) -> bool),
        entry!(0x005b_d5e0, script_center_on_cell_function(ScriptArgs) -> bool),
        entry!(0x005b_d660, script_center_on_exterior_function(ScriptArgs) -> bool),
        entry!(0x005b_d780, script_center_on_world_function(ScriptArgs) -> bool),
        entry!(0x005b_d960, script_get_actor_value_info_function(ScriptArgs) -> bool),
        entry!(0x005b_dcd0, fn_005bdcd0(ScriptArgs) -> bool),
        entry!(0x005b_de40, fn_005bde40(ScriptArgs) -> bool),
        entry!(0x005b_df20, fn_005bdf20(ScriptArgs) -> bool),
        entry!(0x005b_e080, script_restore_actor_value_function(ScriptArgs) -> bool),
        entry!(0x005b_e190, fn_005be190(ScriptArgs) -> bool),
        entry!(0x005b_e2a0, fn_005be2a0(ScriptArgs) -> bool),
        entry!(0x005b_e4f0, fn_005be4f0(ScriptArgs) -> bool),
        entry!(0x005b_e760, script_is_limb_gone_function(ScriptArgs) -> bool),
        entry!(0x005b_e870, fn_005be870(ScriptArgs) -> bool),
        entry!(0x005b_e900, fn_005be900(ScriptArgs) -> bool),
        entry!(0x005b_eb00, fn_005beb00(ScriptArgs) -> bool),
        entry!(0x005b_ecf0, fn_005becf0(ScriptArgs) -> bool),
        entry!(0x005b_ee90, fn_005bee90(ScriptArgs) -> bool),
        entry!(0x005b_f130, fn_005bf130(ScriptArgs) -> bool),
        entry!(0x005b_f8d0, fn_005bf8d0(ScriptArgs) -> bool),
        entry!(0x005b_f9e0, fn_005bf9e0(ScriptArgs) -> bool),
        entry!(0x005b_faf0, fn_005bfaf0(ScriptArgs) -> bool),
        entry!(0x005b_fbf0, script_set_tree_mipmap_bias(ScriptArgs) -> bool),
        entry!(0x005b_fd50, script_force_close_file(ScriptArgs) -> bool),
        entry!(0x005b_fe90, fn_005bfe90(ScriptArgs) -> bool),
        entry!(0x005c_0300, fn_005c0300(ScriptArgs) -> bool),
        entry!(0x005c_03d0, script_rotate_function(ScriptArgs) -> bool),
        entry!(0x005c_0590, script_get_pos_function(ScriptArgs) -> bool),
        entry!(0x005c_05f0, script_set_pos_function(ScriptArgs) -> bool),
        entry!(0x005c_08a0, script_get_starting_pos_function(ScriptArgs) -> bool),
        entry!(0x005c_0900, script_get_angle_function(ScriptArgs) -> bool),
        entry!(0x005c_0960, script_get_starting_angle_function(ScriptArgs) -> bool),
        entry!(0x005c_09c0, script_set_angle_function(ScriptArgs) -> bool),
        entry!(0x005c_0bf0, script_set_at_start_function(ScriptArgs) -> bool),
        entry!(0x005c_0df0, script_play_group_function(ScriptArgs) -> bool),
        entry!(0x005c_12a0, script_play_explosion_function(ScriptArgs) -> bool),
        entry!(0x005c_14a0, script_is_anim_playing_function(ScriptArgs) -> bool),
        entry!(0x005c_1750, script_start_combat_function(ScriptArgs) -> bool),
        entry!(0x005c_1b80, script_set_scale_function(ScriptArgs) -> bool),
        entry!(0x005c_1c40, script_mod_scale_function(ScriptArgs) -> bool),
        entry!(0x005c_1d40, script_add_spell_function(ScriptArgs) -> bool),
        entry!(0x005c_1f00, script_remove_spell_function(ScriptArgs) -> bool),
        entry!(0x005c_1fe0, script_cast_immediate_on_self_function(ScriptArgs) -> bool),
        entry!(0x005c_21e0, fn_005c21e0(ScriptArgs) -> bool),
        entry!(0x005c_22f0, fn_005c22f0(ScriptArgs) -> bool),
        entry!(0x005c_2460, fn_005c2460(ScriptArgs) -> bool),
        entry!(0x005c_2500, fn_005c2500(ScriptArgs) -> bool),
        entry!(0x005c_2580, fn_005c2580(ScriptArgs) -> bool),
        entry!(0x005c_25f0, script_calc_low_path_to_point_function(ScriptArgs) -> bool),
        entry!(0x005c_3450, script_show_vars_function(ScriptArgs) -> bool),
        entry!(0x005c_3960, script_show_quest_vars_function(ScriptArgs) -> bool),
        entry!(0x005c_3cf0, script_show_anim_function(ScriptArgs) -> bool),
    ]
}
