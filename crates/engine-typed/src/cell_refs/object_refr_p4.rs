use engine_core::prelude::*;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `TESObjectREFR` (Xbox PDB), 0x68 bytes on the PC; offsets are the Xbox
    /// ones minus 0x10 (see the module notes). The `TESForm` base is the first
    /// 0x18 bytes.
    pub struct TESObjectREFR: 0x68 {
        /// Vtable pointer of the `TESChildCell` base.
        0x18 vfptrTESChildCell: u32,
        /// `pRandomSound` (Xbox PDB): `TESSound*`.
        0x1C pRandomSound: Ptr,
        /// `data` (Xbox PDB): the embedded [`OBJ_REFR`].
        0x20 data: Inline<OBJ_REFR>,
        /// `fRefScale` (Xbox PDB).
        0x3C fRefScale: f32,
        /// `pParentCell` (Xbox PDB): `TESObjectCELL*`.
        0x40 pParentCell: Ptr,
        /// `pLoadedData` (Xbox PDB): `LOADED_REF_DATA*`.
        0x64 pLoadedData: Ptr,
    }
}

layout! {
    /// `OBJ_REFR` (Xbox PDB), 0x1C bytes: the reference's base object,
    /// rotation and position (two `NiPoint3`).
    #[allow(non_camel_case_types)]
    pub struct OBJ_REFR: 0x1c {
        /// `pObjectReference` (Xbox PDB): `TESBoundObject*`.
        0x00 pObjectReference: Ptr,
        /// `Angle` (Xbox PDB), `NiPoint3`.
        0x04 AngleX: f32,
        0x08 AngleY: f32,
        0x0C AngleZ: f32,
        /// `Location` (Xbox PDB), `NiPoint3`.
        0x10 LocationX: f32,
        0x14 LocationY: f32,
        0x18 LocationZ: f32,
    }
}

/// The CRT (called by address): `sprintf`, `memcmp`, `memset` (via the
/// wrapper at `00403d30`), `_finite` and `_isnan` (which take a `double`).
pub(crate) const SPRINTF: u32 = 0x00ec_623a;
/// `TESObjectREFR::GetRefPersists` (translated later in this unit).
pub(crate) const GET_REF_PERSISTS: u32 = 0x0056_53d0;

/// JIP LN NVSE's ash pile test (step 3.9 G06, JIP's own: "Recognize custom ashpile
/// activators") at `site`, the start of one of the exe's two compares of `refr`'s base form with
/// the ash pile forms (`011ca27c`, `011ca280`): JIP's 14 bytes there test the base's ash pile
/// bit instead. `Some(true)`: an ash pile (the compares' "equal" path), `Some(false)`: not one;
/// `None` (the bit clear, or no handler): the exe's compares run. One load while JIP is not
/// installed; the words are built after it.
pub(crate) fn jip_ash_pile_test(e: &mut Engine, site: u32, refr: u32) -> Option<bool> {
    if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED == 0 {
        return None;
    }
    e.site(site, &[refr]).map(|answer| answer & 0xff != 0)
}

/// `ExtraDataList` of a reference: `this + 0x44` (`005d43c0`).
const GET_EXTRA_LIST: u32 = 0x005d_43c0;
/// `cFormType`, the byte at `+4` of a form (`00401170`).
const FORM_TYPE: u32 = 0x0040_1170;
/// Parent cell of a reference, the word at `+0x40` (`008d6f30`).
const GET_PARENT_CELL: u32 = 0x008d_6f30;
/// Update of a node with an `NiUpdateData` (`00a59c60`): the node's virtual
/// at `+0xa4` with the data and 0, then the virtual at `+0xfc` of its parent
/// (`+0x18`) when it has one.
const NODE_UPDATE: u32 = 0x00a5_9c60;
/// `NiUpdateData` constructor (`0043d410`; 0xC bytes in the Xbox PDB):
/// `fTime`, then `bUpdateControllers` and `bParallelUpdate`; the other flags
/// are cleared.
const UPDATE_DATA_CONSTRUCTOR: u32 = 0x0043_d410;
/// The model loader pointer (`ModelLoader::` methods take it as `this`).
const GLOBAL_MODEL_LOADER: u32 = 0x011c_3b3c;
/// `PlayerCharacter *`.
const GLOBAL_PLAYER: u32 = 0x011d_ea3c;
/// The object `TES::GetCellPriority` and the nav-mesh helpers use as `this`.
const GLOBAL_TES: u32 = 0x011d_ea10;
/// The object whose `0042ce10` flag says "loading".
const GLOBAL_LOADING_OBJECT: u32 = 0x011d_df38;
/// `ProcessLists`.
const OBJECT_PROCESS_LISTS: u32 = 0x011e_0e80;
/// `TESSaveLoadGame *`.
const GLOBAL_SAVE_LOAD: u32 = 0x011d_e45c;
/// The zero `NiPoint3` the game keeps for "no bound".
const ZERO_VECTOR: u32 = 0x011f_426c;

fn extra_list(e: &mut Engine, refr: u32) -> u32 {
    typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(refr))
    )
    .into_ret()
    .u32()
}

fn base_form(e: &mut Engine, refr: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, refr))
}

fn form_type(e: &mut Engine, form: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )
    .into_ret()
    .u32()
}

fn parent_cell(e: &mut Engine, refr: u32) -> u32 {
    typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(refr))
    )
    .into_ret()
    .u32()
}

/// `IsActor` (virtual at +0x100).
fn is_actor(e: &mut Engine, refr: u32) -> bool {
    e.vcall(refr, 0x100, &args![]).bool()
}

/// The reference's node (virtual at +0x1d0).
fn node_of(e: &mut Engine, refr: u32) -> u32 {
    e.vcall(refr, 0x1d0, &args![]).u32()
}

/// Copies `words` dwords from `from` to `to`.
fn copy_words(e: &mut Engine, to: u32, from: u32, words: u32) {
    let bytes = e.mem.bytes(from, words * 4);
    e.mem.write(to, &bytes);
}

/// The model loader (`this` of the `ModelLoader::` methods).
fn model_loader(e: &Engine) -> u32 {
    e.global::<u32>(GLOBAL_MODEL_LOADER)
}

// Typed from 00572d50
/// Sets the bits `mask` in the same byte (`0041b440`). For the mask 4 the
/// reference first changes its form flag `0x800000`: removal
/// (`RemoveChange`, virtual at `+0x4c`) when its original open-by-default
/// state (`00561d90`) is set, addition (`AddChange`, `+0x48`) otherwise.
pub fn fn_00572d50(e: &mut Engine, this: Ptr<TESObjectREFR>, mask: u32) {
    let me = this.addr();
    if mask == 4 {
        let slot = if typed_call!(crate::cell_refs::FAMILY, 0x0056_1d90, crate::cell_refs::reference_lifecycle::tes_object_refr_get_original_open_by_default_state(e, crate::word_as(me))).into_ret().bool() {
            0x4c
        } else {
            0x48
        };
        e.vcall(me, slot, &args![0x0080_0000u32]);
    }
    let extra = extra_list(e, me);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_b440,
        crate::extra_data::setters::add_action_flags(
            e,
            crate::word_as(extra),
            crate::word_as(mask)
        )
    );
}

/// The player (`PlayerCharacter *`, `011dea3c`), read each time as the
/// game does.
fn player(e: &Engine) -> u32 {
    e.global::<u32>(GLOBAL_PLAYER)
}

/// The text `00403df0` reads from the setting `holder`, shown by the cdecl `007052f0`
/// with `(0, text, 0, <float at 010162c0>, 0)`.
fn show_message(e: &mut Engine, holder: u32, text: u32) {
    let seconds = e.global::<f32>(0x0101_62c0);
    // 005732f6 / 00573460: `00403df0` takes only the setting (ECX); the five pushed
    // words are the rest of the cdecl `007052f0` (ADD ESP,0x18).
    let message = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(holder))
    )
    .into_ret()
    .u32();
    e.call(
        0x0070_52f0,
        &args![message, 0u32, text, 0u32, seconds, 0u32],
    );
}

// Typed from 00573170
/// `TESObjectREFR::Activate` (Xbox PDB virtual `+0x128` is the activation of
/// the base object that this calls): `activator` activates the reference.
///
/// 1. An ash pile or similar (base object equal to the word at `011ca27c` or
///    `011ca280`) with an ash-pile reference in its extra list
///    (`0041e310`) hands the whole activation to that reference.
/// 2. The byte at `011ca428` ("activated") is cleared. The activator is
///    *busy* when it is an actor whose process (`008d8520`) has level
///    `0045cd60 == 0` and answers 4 to its virtual at `+0x610`.
/// 3. The player as activator is turned away (true, nothing happens) while
///    the pipboy is opening (`00709bc0`), false when `004eaf60` and
///    [`fn_005737e0`] differ, and with a message when its virtual `+0x1a0`
///    holds and `008859e0` does not.
/// 4. Several refusals follow (`00477ba0` on a non-actor reference gives
///    true; base form type `0x1c` activated by an actor with a zero byte at
///    `0055d520`, the player activating with that byte zero unless the base
///    form type is `0x23` or `0x16`, and `0057b460` give false; a locked
///    reference (`0041eb60`) that `0041e7b0` does not open shows a message to
///    the player and gives false).
/// 5. An activator that is not busy logs "'%s' activated %s '%s'" when the
///    reference is the one under the cursor (`00703180`); a reference other
///    than the player that is not yet flagged (`fn_00572d30(1)`) is then
///    flagged (`e.call(0x0057_2d50, &args![])`, `fn_00572e10(activator)`), runs its scripts
///    (`00565870`, at most 5 deep through the counter at `011ca424`) and
///    returns the byte at `011ca428`.
/// 6. Otherwise `004213c0(this, activator)` and the removal of the extra of
///    type `0x7c` (`00410140`) precede the switch on the base form type: no
///    base is false; `0x20`, `0x21`, `0x22`, `0x25` are false; `0x30` is
///    true; `0x1c` (doors) first sends a non-sleeping player through the
///    teleport cell of the door (`00568e50`, `0043a2b0`, `0054af80`); all
///    other types and the doors then run `0056a290` and the virtual `+0x124`
///    of the base object, which on success sets the byte at `011ca428` and
///    gives true.
///
/// The `flag`, `arg_10` and `arg_14` arguments are only forwarded. The stack
/// cookie check of the original is not translated.
pub fn tes_object_refr_activate(
    e: &mut Engine,
    this: Ptr<TESObjectREFR>,
    activator: u32,
    flag: u8,
    arg_10: u32,
    arg_14: u32,
) -> bool {
    // The seam at `0x0057318E` (ADR-0016): the script extender's OnActivate, first thing.
    e.site(0x0057_318e, &[this.addr(), activator]);
    let me = this.addr();
    let mut busy = false;
    // JIP's ash pile test replaces the two compares (`0x573194`, step 3.9 G06).
    let ash_pile = match jip_ash_pile_test(e, 0x0057_3194, me) {
        Some(ash_pile) => ash_pile,
        None => {
            typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me))
                == e.global::<u32>(0x011c_a27c)
                || typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me))
                    == e.global::<u32>(0x011c_a280)
        }
    };
    if ash_pile {
        let extra = extra_list(e, me);
        let ash_pile = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_e310,
            crate::extra_data::links::ash_pile_ref(e, crate::word_as(extra))
        )
        .into_ret()
        .u32();
        if ash_pile != 0 {
            return typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_3170,
                crate::cell_refs::object_refr_p4::tes_object_refr_activate(
                    e,
                    crate::word_as(Ptr::<()>::new(ash_pile)),
                    crate::word_as(activator),
                    crate::word_as(flag),
                    crate::word_as(arg_10),
                    crate::word_as(arg_14)
                )
            )
            .into_ret()
            .bool();
        }
    }
    e.set_global::<u8>(0x011c_a428, 0);
    if activator != 0
        && is_actor(e, activator)
        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, activator)) != 0
    {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, activator));
        if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, activator));
            if e.vcall(process, 0x610, &args![]).u32() == 4 {
                busy = true;
            }
        }
    }
    if activator == player(e) {
        if e.call(0x0070_9bc0, &args![]).bool() {
            return true;
        }
        let current = player(e);
        let first = typed_call!(
            crate::game_update::FAMILY,
            0x004e_af60,
            crate::game_update::readers::third_person(e, crate::word_as(current))
        )
        .into_ret()
        .u8();
        let current = player(e);
        let second = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_37e0,
            crate::cell_refs::fields::tesobjectrefr_read_u8_at_64c(
                e,
                crate::word_as(Ptr::<()>::new(current))
            )
        )
        .into_ret()
        .u8();
        if first != second {
            return false;
        }
        let current = player(e);
        if e.vcall(current, 0x1a0, &args![0u32]).bool() {
            let current = player(e);
            if !typed_call!(
                crate::ai::FAMILY,
                0x0088_59e0,
                crate::ai::actor_p2_speed::may_use_reference(
                    e,
                    crate::word_as(current),
                    crate::word_as(me)
                )
            )
            .into_ret()
            .bool()
            {
                show_message(e, 0x011d_4f84, 0);
                return true;
            }
        }
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_7ba0,
        crate::forms::fields::test_bit_23_at_8(e, crate::word_as(me))
    )
    .into_ret()
    .bool()
        && !is_actor(e, me)
    {
        return true;
    }
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me)) != 0 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
        )
        .into_ret()
        .i32()
            == 0x1c
            && activator != 0
            && is_actor(e, activator)
        {
            let state = typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(me))
            )
            .into_ret()
            .u32();
            if e.mem.u8(state) == 0 {
                return false;
            }
        }
    }
    if activator == player(e) {
        let state = typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(me))
        )
        .into_ret()
        .u32();
        if e.mem.u8(state) == 0 {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
            if typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
            )
            .into_ret()
            .i32()
                != 0x23
            {
                let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
                if typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_1170,
                    crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
                )
                .into_ret()
                .i32()
                    != 0x16
                {
                    return false;
                }
            }
        }
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_b460,
        crate::cell_refs::reference_queries::tesobjectrefr_test_argument(e, crate::word_as(me))
    )
    .into_ret()
    .bool()
    {
        return false;
    }
    let extra = extra_list(e, me);
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0041_eb60,
        crate::extra_data::links::activate_flag(e, crate::word_as(extra))
    )
    .into_ret()
    .bool()
    {
        let extra = extra_list(e, me);
        if typed_call!(
            crate::extra_data::FAMILY,
            0x0041_e7b0,
            crate::extra_data::links::activate_parent_entry(
                e,
                crate::word_as(extra),
                crate::word_as(activator)
            )
        )
        .into_ret()
        .u32()
            == 0
        {
            if activator == player(e) {
                show_message(e, 0x011d_2bf8, 0x0103_0e78);
            }
            return false;
        }
    }
    if activator != 0 && !busy {
        if e.call(0x0070_3180, &args![]).u32() == me {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
            let this_name = typed_call!(
                crate::forms::FAMILY,
                0x0048_2720,
                crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(base))
            )
            .addr();
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
            let verb_source = typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_0e30,
                crate::cell_refs::reference_updates::modelloader_get_c_form_type(
                    e,
                    crate::word_as(base)
                )
            )
            .into_ret()
            .u32();
            let verb = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(verb_source)); words verb_source ; unused 0u32);
            let activator_base =
                typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, activator));
            let activator_name = typed_call!(
                crate::forms::FAMILY,
                0x0048_2720,
                crate::forms::methods::tes_full_name_get_full_name(
                    e,
                    crate::word_as(activator_base)
                )
            )
            .addr();
            e.with_stack(0x10c, |e, text| {
                e.call(
                    SPRINTF,
                    &args![text, 0x0103_0e60u32, activator_name, verb, this_name],
                );
                e.call(0x0070_3c00, &args![text]);
            });
        }
        // The seam at `0x00573512` (JIP LN NVSE's DoActivate), in place of the "activated" test:
        // an answer counts as already activated (no scripts run here).
        if me != player(e)
            && !(e.hook_users(engine_core::extend::Hook::DoActivate) != 0
                && e.site(0x0057_3512, &[me]).is_some())
            && !typed_call!(
                crate::game_update::FAMILY,
                0x0057_2d30,
                crate::game_update::script_blocks::has_action(
                    e,
                    crate::word_as(this),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .bool()
        {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_2d50,
                crate::cell_refs::object_refr_p4::fn_00572d50(
                    e,
                    crate::word_as(this),
                    crate::word_as(2)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_2e10,
                crate::cell_refs::components::tesobjectrefr_invoke_in_order(
                    e,
                    crate::word_as(this),
                    crate::word_as(activator)
                )
            );
            if e.global::<i32>(0x011c_a424) < 5 {
                let depth = e.global::<i32>(0x011c_a424);
                e.set_global::<i32>(0x011c_a424, depth + 1);
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0056_5870,
                    crate::game_update::scripts::reference_run_script(e, crate::word_as(me))
                );
                let depth = e.global::<i32>(0x011c_a424);
                e.set_global::<i32>(0x011c_a424, depth - 1);
            }
            if e.global::<u8>(0x011c_a428) == 0 && activator != 0 && is_actor(e, activator) {
                typed_call!(
                    crate::ai::FAMILY,
                    0x008b_c980,
                    crate::ai::actor_p6b::start_speech(
                        e,
                        crate::word_as(activator),
                        crate::word_as(me),
                        crate::word_as(arg_10),
                        crate::word_as(arg_14),
                        crate::word_as(1u32)
                    )
                );
            }
            return e.global::<u8>(0x011c_a428) != 0;
        }
    }
    let extra = extra_list(e, me);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_13c0,
        crate::extra_data::rooms::guard_two_words(
            e,
            crate::word_as(extra),
            crate::word_as(me),
            crate::word_as(activator)
        )
    );
    let extra = extra_list(e, me);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0041_0140,
        crate::cell_refs::extra_list::remove_extra_of_type(
            e,
            crate::word_as(extra),
            crate::word_as(0x7cu32)
        )
    );
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me)) == 0 {
        return false;
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
    let kind = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
    )
    .into_ret()
    .i32();
    match kind {
        0x20 | 0x21 | 0x22 | 0x25 => return false,
        0x30 => return true,
        0x1c => {
            let door = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8e50,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                    e,
                    crate::word_as(me)
                )
            )
            .into_ret()
            .u32();
            // The seam at `0x00573673` (JIP LN NVSE's ActivateDoor), after the teleport read: an
            // answer is true at once (a teammate passing a locked door that leads nowhere).
            if e.hook_users(engine_core::extend::Hook::ActivateDoor) != 0
                && e.site(0x0057_3673, &[me, activator, door]).is_some()
            {
                return true;
            }
            if door != 0 && activator == player(e) {
                let current = player(e);
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, current));
                if e.vcall(process, 0x610, &args![]).u32() != 4 {
                    let cell = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_a2b0,
                        crate::cell_refs::methods::door_teleport_data_get_teleport_cell(
                            e,
                            crate::word_as(door)
                        )
                    )
                    .into_ret()
                    .u32();
                    if cell != 0
                        && typed_call!(
                            crate::game_update::FAMILY,
                            0x0042_5fd0,
                            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
                        )
                        .into_ret()
                        .bool()
                    {
                        typed_call!(crate::cell_refs::FAMILY, 0x0054_af80, crate::cell_refs::components::tesobjectcell_invoke_cell_reference_list_2(e, crate::word_as(cell)));
                    }
                }
            }
        }
        _ => {}
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_a290,
        crate::cell_refs::object_refr_p2::fn_0056a290(
            e,
            crate::word_as(me),
            crate::word_as(activator)
        )
    );
    // TESObjectREFR::data.pObjectReference (Xbox PDB) +0x20: the base object
    let base_object = e.mem.u32(me + 0x20);
    let activated = e
        .vcall(
            base_object,
            0x124,
            &args![me, activator, u32::from(flag), arg_10, arg_14],
        )
        .bool();
    if !activated {
        return false;
    }
    if activator != 0 && is_actor(e, activator) {
        typed_call!(
            crate::ai::FAMILY,
            0x008b_c980,
            crate::ai::actor_p6b::start_speech(
                e,
                crate::word_as(activator),
                crate::word_as(me),
                crate::word_as(arg_10),
                crate::word_as(arg_14),
                crate::word_as(0u32)
            )
        );
        if activator != player(e) {
            let current = player(e);
            typed_call!(
                crate::ai::FAMILY,
                0x0095_2c30,
                crate::ai::player_character_p2::player_character_check_for_quest_target_update(
                    e,
                    crate::word_as(current),
                    crate::word_as(activator)
                )
            );
        }
    }
    e.set_global::<u8>(0x011c_a428, 1);
    true
}

// Typed from 00573800
/// `TESObjectREFR::MoveRefToNewSpace` (Xbox PDB, cdecl): moves `refr` into
/// the cell `cell` (ignored when it is not a valid cell for `00425fd0`) or,
/// without a cell, into the world space `world` at the cell its position
/// falls in (`TESWorldSpace::GetCellFromCellCoord`, `005875a0`, on the
/// position divided by 4096 through `00406d90`). Nothing moves when `refr`
/// is null or both are null. In outline:
///
/// * a mobile object with a character controller (`009306d0`) first gives
///   the controller the height `Location.z` (`00573f20`); a node with a
///   flag set (`006838b0`, `00573eb0`) has it cleared for the duration of
///   the move (`00573ed0`) and restored at the end;
/// * the extra data of saved Havok data is dropped (`00422c20`) when the
///   virtual `+0x22c` says so; the reference is taken out of its old cell
///   (`0054ca90`) or persistent list (`00588030`) and put in the new one
///   (`00548230`, `00587ff0`), recording the starting cell or world
///   (`0041b320`, `0041b2a0`) of a non-actor that has none;
/// * the reference is updated in place, or loaded or unloaded, depending on
///   whether the old and new cells are loaded (`004511e0` on the object
///   `011dea10`), through the virtuals `+0x1c0`, `+0x1c4`, `+0x1fc` and
///   `+0x1cc` or, when `008c7aa0` says so, through the `0087b2xx` helpers;
/// * an actor moved out of every loaded cell is added to the temporary
///   change list (`0096e870` on `011e0e80`) and, at process level 3
///   (`009334b0`), unloaded (`00849730`);
/// * a reference that ends in another cell, is not persistent and is not
///   the player gets the changed flag 8 (virtual `+0x48`).
///
/// The C++ exception frames of the original are not translated.
pub fn tes_object_refr_move_ref_to_new_space(
    e: &mut Engine,
    refr: Ptr<TESObjectREFR>,
    cell: u32,
    world: u32,
) {
    let me = refr.addr();
    let mut cell = cell;
    let mut restore = false;
    let node = e.vcall(me, 0x1d0, &args![]).u32();
    let mut controller = 0u32;
    let mut actor = 0u32;
    let mut flagged = 0u32;
    if e.vcall(me, 0xfc, &args![]).bool() {
        actor = me;
        controller = typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
    }
    if controller != 0 {
        let position = e.vcall(actor, 0x1f4, &args![]).u32();
        let height = e.mem.f32(position + 8);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_3f20,
            crate::cell_refs::fields::tesobjectrefr_write_f32_at_544(
                e,
                crate::word_as(controller),
                crate::word_as(height)
            )
        );
    }
    if node != 0 {
        flagged = typed_call!(
            crate::dispatch::FAMILY,
            0x0068_38b0,
            crate::dispatch::scene::collision_word(e, crate::word_as(node))
        )
        .into_ret()
        .u32();
        if flagged != 0
            && typed_call!(
                crate::dispatch::FAMILY,
                0x0057_3eb0,
                crate::dispatch::forward::tesobjectrefr_forward_2(
                    e,
                    crate::word_as(Ptr::<()>::new(flagged))
                )
            )
            .into_ret()
            .bool()
        {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_3ed0,
                crate::cell_refs::methods::tesobjectrefr_invoke_argument(
                    e,
                    crate::word_as(Ptr::<()>::new(flagged)),
                    crate::word_as(0u8)
                )
            );
            restore = true;
        }
    }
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
    if me != 0 && (cell != 0 || world != 0) {
        let mut loaded = false;
        let mut moved = false;
        let old_space = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(me)
            )
        )
        .into_ret()
        .u32();
        let old_cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(me))
        )
        .into_ret()
        .u32();
        let new_cell;
        if e.vcall(me, 0x22c, &args![0u32]).bool() {
            let extra = extra_list(e, me);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_2c20,
                crate::extra_data::followers::remove_saved_havok_data(e, crate::word_as(extra))
            );
            e.vcall(me, 0xd4, &args![0u32]);
        }
        if cell != 0 {
            if old_cell != cell {
                moved = true;
                if !is_actor(e, me) {
                    let extra = extra_list(e, me);
                    if typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_b320,
                        crate::extra_data::setters::starting_world_or_cell(
                            e,
                            crate::word_as(extra)
                        )
                    )
                    .into_ret()
                    .u32()
                        == 0
                    {
                        let extra = extra_list(e, me);
                        typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_b2a0,
                            crate::extra_data::setters::set_starting_world_or_cell_for_ref(
                                e,
                                crate::word_as(extra),
                                crate::word_as(me)
                            )
                        );
                    }
                }
                if old_space != 0
                    && typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_53d0,
                        crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(me))
                    )
                    .into_ret()
                    .bool()
                {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0058_8030,
                        crate::cell_refs::methods::tes_world_space_remove_persistent_ref(
                            e,
                            crate::word_as(old_space),
                            crate::word_as(me)
                        )
                    );
                }
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_8230,
                    crate::cell_refs::scene_effects::tes_object_cell_add_reference(
                        e,
                        crate::word_as(cell),
                        crate::word_as(me),
                        crate::word_as(0u32)
                    )
                );
            } else {
                update_in_place(e, me);
                if actor != 0 && controller != 0 {
                    let position = e.vcall(actor, 0x1f4, &args![]).u32();
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_20e0,
                        crate::cell_refs::object_refr::bhk_character_controller_set_position(
                            e,
                            crate::word_as(controller),
                            crate::word_as(position)
                        )
                    );
                }
            }
            let tes = e.global::<u32>(GLOBAL_TES);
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
                loaded = true;
            }
            new_cell = cell;
        } else {
            if old_cell != 0
                && typed_call!(
                    crate::game_update::FAMILY,
                    0x0042_5fd0,
                    crate::game_update::frame::cell_is_interior(e, crate::word_as(old_cell))
                )
                .into_ret()
                .bool()
            {
                moved = true;
            }
            if old_space != world && !is_actor(e, me) {
                let extra = extra_list(e, me);
                if typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_b320,
                    crate::extra_data::setters::starting_world_or_cell(e, crate::word_as(extra))
                )
                .into_ret()
                .u32()
                    == 0
                {
                    let extra = extra_list(e, me);
                    typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_b2a0,
                        crate::extra_data::setters::set_starting_world_or_cell_for_ref(
                            e,
                            crate::word_as(extra),
                            crate::word_as(me)
                        )
                    );
                }
            }
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_53d0,
                crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(me))
            )
            .into_ret()
            .bool()
                && old_space != world
            {
                if old_space != 0 {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0058_8030,
                        crate::cell_refs::methods::tes_world_space_remove_persistent_ref(
                            e,
                            crate::word_as(old_space),
                            crate::word_as(me)
                        )
                    );
                }
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0058_7ff0,
                    crate::cell_refs::operations::tes_world_space_add_persistent_ref(
                        e,
                        crate::word_as(world),
                        crate::word_as(me)
                    )
                );
            }
            let position = e.vcall(me, 0x1f4, &args![]).u32();
            let x = e.mem.u32(position);
            let cell_x = typed_call!(
                crate::crt::FAMILY,
                0x0040_6d90,
                crate::crt::game_wrappers::round_to_int(e, crate::word_as(x))
            )
            .into_ret()
            .i32()
                >> 12;
            let position = e.vcall(me, 0x1f4, &args![]).u32();
            let y = e.mem.u32(position + 4);
            let cell_y = typed_call!(
                crate::crt::FAMILY,
                0x0040_6d90,
                crate::crt::game_wrappers::round_to_int(e, crate::word_as(y))
            )
            .into_ret()
            .i32()
                >> 12;
            new_cell = typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_75a0,
                crate::cell_refs::world_terrain::get_cell_from_cell_coord(
                    e,
                    crate::word_as(world),
                    crate::word_as(cell_x as u32),
                    crate::word_as(cell_y as u32)
                )
            )
            .addr();
            if new_cell != 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_8230,
                    crate::cell_refs::scene_effects::tes_object_cell_add_reference(
                        e,
                        crate::word_as(new_cell),
                        crate::word_as(me),
                        crate::word_as(0u32)
                    )
                );
                let tes = e.global::<u32>(GLOBAL_TES);
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_11e0,
                    crate::cell_refs::attach::is_cell_loaded(
                        e,
                        crate::word_as(tes),
                        crate::word_as(new_cell),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .bool()
                {
                    if old_space != world {
                        loaded = true;
                        moved = true;
                        if is_actor(e, me) {
                            let current =
                                typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, me));
                            if current != 0 {
                                let current =
                                    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, me));
                                e.vcall(current, 0x28, &args![]);
                            }
                        }
                    } else if moved && old_cell != 0 {
                        let tes = e.global::<u32>(GLOBAL_TES);
                        if typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0045_11e0,
                            crate::cell_refs::attach::is_cell_loaded(
                                e,
                                crate::word_as(tes),
                                crate::word_as(old_cell),
                                crate::word_as(1u32)
                            )
                        )
                        .into_ret()
                        .bool()
                        {
                            update_in_place(e, me);
                        }
                    }
                }
            } else {
                if old_cell != 0 {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0054_ca90,
                        crate::cell_refs::scene_effects::tes_object_cell_remove_reference(
                            e,
                            crate::word_as(old_cell),
                            crate::word_as(me)
                        )
                    );
                }
                let sleeping = is_actor(e, me) && {
                    let current = player(e);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0094_df60,
                        crate::ai::movement::is_sleeping_or_resting(e, crate::word_as(current))
                    )
                    .into_ret()
                    .bool()
                };
                if !sleeping {
                    let save_load = e.global::<u32>(GLOBAL_SAVE_LOAD);
                    if !typed_call!(
                        crate::draw::FAMILY,
                        0x0047_c850,
                        crate::draw::shapes::answers_false(e, crate::word_as(save_load))
                    )
                    .into_ret()
                    .bool()
                    {
                        e.vcall(me, 0x1cc, &args![0u32, 0u32]);
                    }
                }
            }
        }
        if actor != 0 && !loaded {
            typed_call!(
                crate::ai::FAMILY,
                0x0096_e870,
                crate::ai::process_lists::add_to_temp_change_list(
                    e,
                    crate::word_as(OBJECT_PROCESS_LISTS),
                    crate::word_as(actor)
                )
            );
            if old_cell != 0
                && new_cell == 0
                && e.call(0x0093_34b0, &args![actor]).u32() == 3
                && !typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_53d0,
                    crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(actor))
                )
                .into_ret()
                .bool()
            {
                e.vcall(actor, 0x228, &args![old_cell]);
                e.vcall(actor, 0x48, &args![8u32]);
                let save_load = e.global::<u32>(GLOBAL_SAVE_LOAD);
                typed_call!(
                    crate::ai::FAMILY,
                    0x008d_0370,
                    crate::ai::base_process::false_1(
                        e,
                        crate::word_as(save_load),
                        crate::word_as(actor)
                    )
                );
                let unloader = e.global::<u32>(GLOBAL_LOADING_OBJECT);
                typed_call!(
                    crate::save::FAMILY,
                    0x0084_9730,
                    crate::save::game::bgssaveloadgame_unload_form(
                        e,
                        crate::word_as(unloader),
                        crate::word_as(actor),
                        crate::word_as(0u32)
                    )
                );
                e.vcall(actor, 0x228, &args![0u32]);
            }
        }
        if moved {
            if typed_call!(
                crate::ai::FAMILY,
                0x008c_7aa0,
                crate::ai::actor_update::thread_is_special(e)
            )
            .into_ret()
            .bool()
            {
                // 00573d30: `004537b0` takes no word (plain RET, a global); the pushed
                // reference is the word of `0087b2b0` (RET 4).
                let handle = typed_call!(
                    crate::ai::FAMILY,
                    0x0045_37b0,
                    crate::ai::actor_update::current_object(e)
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::task_queue::FAMILY,
                    0x0087_b2b0,
                    crate::task_queue::interface::fn_0087b2b0(
                        e,
                        crate::word_as(handle),
                        crate::word_as(me)
                    )
                );
            } else {
                e.vcall(me, 0x1c0, &args![]);
            }
        }
        if loaded {
            let mut resume = false;
            if e.vcall(me, 0xfc, &args![]).bool()
                && e.vcall(me, 0x1d0, &args![]).u32() != 0
                && typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_0ff0,
                    crate::game_update::cells::cell_is_loaded(e, crate::word_as(new_cell))
                )
                .into_ret()
                .bool()
            {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                if process != 0
                    && (typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 1
                        || typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process))
                            == 0)
                    && e.vcall(process, 0x28c, &args![]).u32() == 0
                {
                    resume = true;
                }
            }
            if resume {
                if typed_call!(
                    crate::ai::FAMILY,
                    0x008c_7aa0,
                    crate::ai::actor_update::thread_is_special(e)
                )
                .into_ret()
                .bool()
                {
                    // 00573df8: as above, the reference is the word of `0087b230`.
                    let handle = typed_call!(
                        crate::ai::FAMILY,
                        0x0045_37b0,
                        crate::ai::actor_update::current_object(e)
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::task_queue::FAMILY,
                        0x0087_b230,
                        crate::task_queue::interface::fn_0087b230(
                            e,
                            crate::word_as(handle),
                            crate::word_as(me)
                        )
                    );
                } else {
                    e.vcall(me, 0x1c4, &args![]);
                }
            } else {
                update_in_place(e, me);
            }
        }
        if typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(me))
        )
        .into_ret()
        .u32()
            != old_cell
            && !typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_53d0,
                crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(me))
            )
            .into_ret()
            .bool()
            && me != player(e)
        {
            e.vcall(me, 0x48, &args![8u32]);
        }
    }
    if restore && e.vcall(me, 0x1d0, &args![]).u32() != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_3ed0,
            crate::cell_refs::methods::tesobjectrefr_invoke_argument(
                e,
                crate::word_as(Ptr::<()>::new(flagged)),
                crate::word_as(1u8)
            )
        );
    }
}

/// What `MoveRefToNewSpace` does in four places: when `008c7aa0` says so,
/// `0087b270(004537b0(refr))`, else the virtual at `+0x1fc` with 0.
fn update_in_place(e: &mut Engine, me: u32) {
    if typed_call!(
        crate::ai::FAMILY,
        0x008c_7aa0,
        crate::ai::actor_update::thread_is_special(e)
    )
    .into_ret()
    .bool()
    {
        // 005739dc / 00573bf4: as above, the reference is the word of `0087b270`.
        let handle = typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::task_queue::FAMILY,
            0x0087_b270,
            crate::task_queue::interface::fn_0087b270(
                e,
                crate::word_as(handle),
                crate::word_as(me)
            )
        );
    } else {
        e.vcall(me, 0x1fc, &args![0u32]);
    }
}

/// Base object (`007af430`) compared by [`is_skipped_base`]: the form the
/// exe keeps in the global at `011ca27c` (the exe does not name it).
const SKIPPED_BASE_FORM_A: u32 = 0x011c_a27c;
/// The second base object compared by [`is_skipped_base`] (`011ca280`).
const SKIPPED_BASE_FORM_B: u32 = 0x011c_a280;

// Typed from 00573f40
/// Enables a disabled reference (the counterpart of
/// [`tes_object_refr_disable`]). Nothing happens unless the reference is
/// disabled (`00440da0`). Otherwise: the virtual at `+0xc8` with 1 and
/// `TESForm::SetDisabled` (`00484af0`) with 0; an actor in a cell is put
/// back in the cell's list (`00545590`); the ash pile reference of its extra
/// data (`ExtraDataList::GetAshPileRef`, `0041e310`) is enabled the same
/// way unless the base object is one of the two forms in
/// [`SKIPPED_BASE_FORM_A`] / [`SKIPPED_BASE_FORM_B`]; an actor is
/// reinitialised (virtual `+0x208` with 1); a mobile object without a
/// process gets a new one (`00906dc0` on a `0xb4`-byte block, stored with
/// `00407800`) and is added to the process lists (`0096d450` with level 3).
/// A reference whose parent cell is loaded (`TES::IsCellLoaded`, `004511e0`)
/// and which has no 3D and is not known to the model loader (`00445750`) is
/// queued for loading (`ModelLoader::QueueReference`, `00444850`, with the
/// cell priority of `00458be0`) unless `00444ed0` excepts it, a base form of
/// type `0x1e` or `0x15` always being queued. A mobile object that was not
/// queued runs the virtual `+0x260`; an actor with a process is told to
/// evaluate its package again. Finally the player refreshes its quest
/// targets (`00952c30`) and every child linked to the reference
/// (`0056ac90`) is enabled or disabled depending on `0056aa70`.
/// C++ exception unwinding is not translated.
pub fn fn_00573f40(e: &mut Engine, this: Ptr<TESObjectREFR>) {
    let me = this.addr();
    if !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, me)) {
        return;
    }
    e.vcall(me, 0xc8, &args![1u32]);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4af0,
        crate::forms::tesform::set_disabled(e, crate::word_as(me), crate::word_as(0u32))
    );
    let cell = parent_cell(e, me);
    if cell != 0 && is_actor(e, me) {
        let cell = parent_cell(e, me);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_5590,
            crate::cell_refs::cell_object::fn_00545590(e, crate::word_as(cell), crate::word_as(me))
        );
    }
    let list = extra_list(e, me);
    let ash_pile = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_e310,
        crate::extra_data::links::ash_pile_ref(e, crate::word_as(list))
    )
    .into_ret()
    .u32();
    if ash_pile != 0 && !is_skipped_base(e, me, 0x0057_3fe8) {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_3f40,
            crate::cell_refs::object_refr_p4::fn_00573f40(
                e,
                crate::word_as(Ptr::<()>::new(ash_pile))
            )
        );
    }
    if is_actor(e, me) {
        e.vcall(me, 0x208, &args![1u32]);
    }
    let mut mobile = 0;
    if e.vcall(me, 0xfc, &args![]).bool() {
        mobile = me;
    }
    if mobile != 0 && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, mobile)) == 0 {
        let memory = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0xb4u32))
        )
        .into_ret()
        .u32();
        let process = if memory != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x0090_6dc0,
                crate::ai::process_tasks::construct(e, crate::word_as(memory))
            )
            .addr()
        } else {
            0
        };
        typed_call!(
            crate::ai::FAMILY,
            0x0040_7800,
            crate::ai::fields::middle_high_process_set_saved_acquire_object(
                e,
                crate::word_as(mobile),
                crate::word_as(process)
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0096_d450,
            crate::ai::process_lists::add_reference(
                e,
                crate::word_as(OBJECT_PROCESS_LISTS),
                crate::word_as(mobile),
                crate::word_as(3u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    }
    let mut queued = false;
    if parent_cell(e, me) != 0 {
        let tes = e.global::<u32>(GLOBAL_TES);
        let cell = parent_cell(e, me);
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
            && node_of(e, me) == 0
        {
            let loader = model_loader(e);
            if !typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_5750,
                crate::cell_refs::reference_queries::model_loader_has_queued_reference(
                    e,
                    crate::word_as(loader),
                    crate::word_as(me)
                )
            )
            .into_ret()
            .bool()
            {
                queued = true;
                if mobile != 0 && is_actor(e, mobile) {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0096_e870,
                        crate::ai::process_lists::add_to_temp_change_list(
                            e,
                            crate::word_as(OBJECT_PROCESS_LISTS),
                            crate::word_as(mobile)
                        )
                    );
                }
                let cell = parent_cell(e, me);
                if typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_0ff0,
                    crate::game_update::cells::cell_is_loaded(e, crate::word_as(cell))
                )
                .into_ret()
                .bool()
                {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_9ac0,
                        crate::cell_refs::scene_effects::play_door_sound(
                            e,
                            crate::word_as(me),
                            crate::word_as(1u32)
                        )
                    );
                }
                if !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, me))
                    && base_form(e, me) != 0
                    && (base_form_type(e, me) == 0x1e
                        || base_form_type(e, me) == 0x15
                        || !typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0044_4ed0,
                            crate::cell_refs::methods::modelloader_query_reference_process_slot(
                                e,
                                crate::word_as(me)
                            )
                        )
                        .into_ret()
                        .bool())
                {
                    let cell = parent_cell(e, me);
                    let priority = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_8be0,
                        crate::cell_refs::tes_p2::tes_get_cell_priority(
                            e,
                            crate::word_as(tes),
                            crate::word_as(cell),
                            crate::word_as(0u32)
                        )
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_4850,
                        crate::cell_refs::queue::queue_reference(
                            e,
                            crate::word_as(loader),
                            crate::word_as(me),
                            crate::word_as(priority),
                            crate::word_as(0u32)
                        )
                    );
                }
                let cell = parent_cell(e, me);
                if typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_0ff0,
                    crate::game_update::cells::cell_is_loaded(e, crate::word_as(cell))
                )
                .into_ret()
                .bool()
                    && node_of(e, me) != 0
                    && base_form(e, me) != 0
                    && base_form_type(e, me) == 0x1e
                {
                    let package = typed_call!(
                        crate::game_update::FAMILY,
                        0x0057_25f0,
                        crate::game_update::cell_frame::reference_light(e, crate::word_as(this))
                    )
                    .into_ret()
                    .u32();
                    if package != 0
                        && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, package)) != 0
                    {
                        let first =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, package));
                        let table_entry = typed_call!(
                            crate::multibound::FAMILY,
                            0x0045_0b80,
                            crate::multibound::getters::shadow_scene_node(e, crate::word_as(0u32))
                        )
                        .into_ret()
                        .u32();
                        typed_call!(
                            crate::scene_node::FAMILY,
                            0x00b5_f080,
                            crate::scene_node::lists::queue_update_of(
                                e,
                                crate::word_as(table_entry),
                                crate::word_as(first)
                            )
                        );
                    }
                }
            }
        }
    }
    if mobile != 0 {
        if !queued {
            e.vcall(mobile, 0x260, &args![]);
        }
        let mut actor = 0;
        if is_actor(e, mobile) {
            actor = mobile;
        }
        if actor != 0 && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            e.vcall(process, 0x14, &args![actor, 1u32]);
            typed_call!(
                crate::ai::FAMILY,
                0x008a_6ce0,
                crate::ai::actor_packages::evaluate_package(
                    e,
                    crate::word_as(actor),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            );
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) != 0 {
                e.vcall(actor, 0x25c, &args![0.0f32]);
            }
        }
    }
    let current_player = player(e);
    typed_call!(
        crate::ai::FAMILY,
        0x0095_2c30,
        crate::ai::player_character_p2::player_character_check_for_quest_target_update(
            e,
            crate::word_as(current_player),
            crate::word_as(me)
        )
    );
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_b190,
        crate::cell_refs::refr_members::radio_data_0(e, crate::word_as(me))
    )
    .into_ret()
    .f64()
        > e.global::<f64>(0x0101_2060)
    {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_43f0,
            crate::cell_refs::fields::tesobjectrefr_write_global_u8_1(e)
        );
    }
    let mut node = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_ac90,
        crate::cell_refs::refr_members::enable_children(e, crate::word_as(me))
    )
    .into_ret()
    .u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let child = e.mem.u32(slot);
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_aa70,
            crate::cell_refs::refr_members::parent_flag_0(e, crate::word_as(child))
        )
        .into_ret()
        .bool()
        {
            let list = extra_list(e, child);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_dc20,
                crate::extra_data::links::parent_flag_2(e, crate::word_as(list))
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_4400,
                crate::cell_refs::object_refr_p4::tes_object_refr_disable(
                    e,
                    crate::word_as(Ptr::<()>::new(child))
                )
            );
        } else {
            let list = extra_list(e, child);
            if typed_call!(
                crate::extra_data::FAMILY,
                0x0041_dbd0,
                crate::extra_data::links::should_pop_in_when_enabled_by_parent(
                    e,
                    crate::word_as(list)
                )
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_c780,
                    crate::cell_refs::refr_members::set_form_flag_8000000(
                        e,
                        crate::word_as(child),
                        crate::word_as(1u32)
                    )
                );
            }
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_3f40,
                crate::cell_refs::object_refr_p4::fn_00573f40(
                    e,
                    crate::word_as(Ptr::<()>::new(child))
                )
            );
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

/// True when the base object of `refr` is one of the two forms in
/// [`SKIPPED_BASE_FORM_A`] and [`SKIPPED_BASE_FORM_B`] (the ash pile of such
/// a reference is left alone). With JIP installed, JIP's ash pile test at
/// `site` (`0x573FE8` in [`fn_00573f40`], `0x57445B` in
/// [`tes_object_refr_disable`]; step 3.9 G06) answers instead.
fn is_skipped_base(e: &mut Engine, refr: u32, site: u32) -> bool {
    if let Some(ash_pile) = jip_ash_pile_test(e, site, refr) {
        return ash_pile;
    }
    let first = base_form(e, refr);
    if first == e.global::<u32>(SKIPPED_BASE_FORM_A) {
        return true;
    }
    let second = base_form(e, refr);
    second == e.global::<u32>(SKIPPED_BASE_FORM_B)
}

/// The form type (`cFormType`) of the base object of `refr`.
fn base_form_type(e: &mut Engine, refr: u32) -> u32 {
    let base = base_form(e, refr);
    form_type(e, base)
}

// Typed from 00574400
/// `TESObjectREFR::Disable` (Xbox PDB): does nothing when the reference is
/// already disabled (`00440da0`) or is the player. Otherwise it runs the
/// virtual at `+0x1cc` with `(0, 0)`, disables the ash pile reference of its
/// extra data (`0041e310`, unless the base object is one of
/// [`SKIPPED_BASE_FORM_A`] / [`SKIPPED_BASE_FORM_B`]), cleans up its traps
/// ([`tes_object_refr_clean_up_traps`]), runs the virtual at `+0xc8` with 1
/// and `TESForm::SetDisabled` (`00484af0`) with 1. A mobile object with a
/// process leaves the player's lists, the process lists, the cell (an actor
/// also gets `DoDeathStuff` when its virtual `+0x2e8` says so) and the
/// package or furniture it was using; its process is then deleted (virtual 0
/// with 1) and cleared (`00407800`). The terrain tree of its base form is
/// hidden (`BGSTerrainManager::HideTree`), the children linked to it are
/// enabled or disabled depending on `0056aa70`, the dropped items of its
/// extra data are removed and marked deleted, and an actor's radio is
/// switched off (`00835980`).
/// C++ exception unwinding is not translated.
pub fn tes_object_refr_disable(e: &mut Engine, this: Ptr<TESObjectREFR>) {
    let me = this.addr();
    if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, me)) || me == player(e) {
        return;
    }
    e.vcall(me, 0x1cc, &args![0u32, 0u32]);
    let list = extra_list(e, me);
    let ash_pile = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_e310,
        crate::extra_data::links::ash_pile_ref(e, crate::word_as(list))
    )
    .into_ret()
    .u32();
    if ash_pile != 0 && !is_skipped_base(e, me, 0x0057_445b) {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_4400,
            crate::cell_refs::object_refr_p4::tes_object_refr_disable(
                e,
                crate::word_as(Ptr::<()>::new(ash_pile))
            )
        );
    }
    e.inline_helper()
        .call(0x0057_6760, &engine_core::args![this]);
    e.vcall(me, 0xc8, &args![1u32]);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4af0,
        crate::forms::tesform::set_disabled(e, crate::word_as(me), crate::word_as(1u32))
    );
    let mut mobile = 0;
    if e.vcall(me, 0xfc, &args![]).bool() {
        mobile = me;
    }
    if mobile != 0 && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, mobile)) != 0 {
        if is_actor(e, mobile) {
            let actor = mobile;
            typed_call!(
                crate::ai::FAMILY,
                0x008c_2b60,
                crate::ai::actor_magic::dispel_permanent_magic(e, crate::word_as(actor))
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0082_4970,
                crate::magic::magic_target::dispel_all(e, crate::word_as(actor + 0x94))
            );
            if engine_core::typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_0f60,
                crate::refr_3d::set_3d::fn_00570f60(e)
            ) as i32
                > 0
            {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x008c_ddd0,
                    crate::ai::attached_arrows::delete_attached(
                        e,
                        crate::word_as(me),
                        crate::word_as(1u32)
                    )
                );
            }
            let current_player = player(e);
            typed_call!(
                crate::ai::FAMILY,
                0x0093_a660,
                crate::ai::methods::player_character_remove_actor_from_playercombat_list(
                    e,
                    crate::word_as(current_player),
                    crate::word_as(actor)
                )
            );
            e.call(0x0096_7350, &args![current_player, actor]);
            typed_call!(
                crate::ai::FAMILY,
                0x0096_e6f0,
                crate::ai::process_lists::remove_actor_close_to_player(
                    e,
                    crate::word_as(OBJECT_PROCESS_LISTS),
                    crate::word_as(actor)
                )
            );
            if parent_cell(e, me) != 0
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_56d0,
                    crate::cell_refs::refr_animation::has_script_or_inventory(
                        e,
                        crate::word_as(me)
                    )
                )
                .into_ret()
                .bool()
            {
                let cell = parent_cell(e, me);
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_5560,
                    crate::cell_refs::cell_object::fn_00545560(
                        e,
                        crate::word_as(cell),
                        crate::word_as(me)
                    )
                );
            }
            if e.vcall(actor, 0x2e8, &args![]).bool() {
                typed_call!(
                    crate::ai::FAMILY,
                    0x008b_01c0,
                    crate::ai::actor_reactions::do_death_stuff(e, crate::word_as(actor))
                );
            }
        }
        e.vcall(mobile, 0x2fc, &args![]);
        let level = typed_call!(
            crate::ai::FAMILY,
            0x0093_1850,
            crate::ai::mobile_object::current_process_type(e, crate::word_as(mobile))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::ai::FAMILY,
            0x0096_d470,
            crate::ai::process_lists::remove_reference(
                e,
                crate::word_as(OBJECT_PROCESS_LISTS),
                crate::word_as(mobile),
                crate::word_as(level)
            )
        );
        if is_actor(e, me)
            || typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_4d80,
                crate::cell_refs::refr_lifecycle::targeted(e, crate::word_as(me))
            )
            .into_ret()
            .bool()
        {
            typed_call!(
                crate::process::FAMILY,
                0x0096_f600,
                crate::process::forget::null_out_target_ref(
                    e,
                    crate::word_as(OBJECT_PROCESS_LISTS),
                    crate::word_as(me),
                    crate::word_as(0u32)
                )
            );
        }
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, mobile)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, mobile));
            if e.vcall(process, 0x22c, &args![]).u32() != 0 {
                let mut actor = 0;
                if mobile != 0 && is_actor(e, mobile) {
                    actor = mobile;
                }
                if actor != 0 {
                    e.vcall(actor, 0x288, &args![]);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0088_1680,
                        crate::ai::actor_core_packages::end_interrupt_package(
                            e,
                            crate::word_as(actor),
                            crate::word_as(0u32)
                        )
                    );
                } else if typed_call!(
                    crate::forms::FAMILY,
                    0x0057_4900,
                    crate::forms::unplaced_a_005::inventory::ref_byte_at_81(
                        e,
                        crate::word_as(mobile)
                    )
                )
                .into_ret()
                .bool()
                {
                    e.vcall(mobile, 0x288, &args![]);
                }
            }
        }
        if is_actor(e, me) {
            e.vcall(me, 0x4c, &args![0x0010_0000u32]);
            e.vcall(me, 0x4c, &args![0x0020_0000u32]);
        }
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, mobile)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, mobile));
            if e.vcall(process, 0x4c8, &args![]).u32() != 0 {
                if is_actor(e, mobile) {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0088_d640,
                        crate::ai::actor_p2_equip::get_out_of_furniture_quick(
                            e,
                            crate::word_as(mobile)
                        )
                    );
                } else {
                    let first = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, mobile));
                    let second =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, mobile));
                    let marker = e.vcall(first, 0x4d0, &args![]).u32();
                    let owner = e.vcall(second, 0x4c8, &args![]).u32();
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_8020,
                        crate::cell_refs::object_refr_p2::tes_object_refr_set_marker_used(
                            e,
                            crate::word_as(owner),
                            crate::word_as(marker),
                            crate::word_as(0u32)
                        )
                    );
                }
            }
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, mobile));
            if process != 0 {
                e.vcall(process, 0, &args![1u32]);
            }
            typed_call!(
                crate::ai::FAMILY,
                0x0040_7800,
                crate::ai::fields::middle_high_process_set_saved_acquire_object(
                    e,
                    crate::word_as(mobile),
                    crate::word_as(0u32)
                )
            );
        }
    }
    let base = base_form(e, me);
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_9580,
        crate::cell_refs::fields::tesobjectcell_test_bit_6_at_8(e, crate::word_as(base))
    )
    .into_ret()
    .bool()
    {
        let tes = e.global::<u32>(GLOBAL_TES);
        let world = typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(tes))
        )
        .into_ret()
        .u32();
        let manager = typed_call!(
            crate::game_update::FAMILY,
            0x0058_6170,
            crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_cfa0,
            crate::distant_terrain::terrain_manager::hide_tree(
                e,
                crate::word_as(manager),
                crate::word_as(me),
                crate::word_as(1u32)
            )
        );
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_c880,
        crate::cell_refs::refr_members::set_loaded_flags(
            e,
            crate::word_as(me),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    );
    let current_player = player(e);
    typed_call!(
        crate::ai::FAMILY,
        0x0095_2c30,
        crate::ai::player_character_p2::player_character_check_for_quest_target_update(
            e,
            crate::word_as(current_player),
            crate::word_as(me)
        )
    );
    let mut node = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_ac90,
        crate::cell_refs::refr_members::enable_children(e, crate::word_as(me))
    )
    .into_ret()
    .u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let child = e.mem.u32(slot);
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_aa70,
            crate::cell_refs::refr_members::parent_flag_0(e, crate::word_as(child))
        )
        .into_ret()
        .bool()
        {
            let list = extra_list(e, child);
            if typed_call!(
                crate::extra_data::FAMILY,
                0x0041_dbd0,
                crate::extra_data::links::should_pop_in_when_enabled_by_parent(
                    e,
                    crate::word_as(list)
                )
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_c780,
                    crate::cell_refs::refr_members::set_form_flag_8000000(
                        e,
                        crate::word_as(child),
                        crate::word_as(1u32)
                    )
                );
            }
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_3f40,
                crate::cell_refs::object_refr_p4::fn_00573f40(
                    e,
                    crate::word_as(Ptr::<()>::new(child))
                )
            );
        } else {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_4400,
                crate::cell_refs::object_refr_p4::tes_object_refr_disable(
                    e,
                    crate::word_as(Ptr::<()>::new(child))
                )
            );
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let list = extra_list(e, me);
    let dropped = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_df90,
        crate::extra_data::links::dropped_item_list(e, crate::word_as(list))
    )
    .into_ret()
    .u32();
    while dropped != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, dropped))
    {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, dropped));
        let item = e.mem.u32(slot);
        let list = extra_list(e, item);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_de40,
            crate::extra_data::links::add_dropped_item(
                e,
                crate::word_as(list),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_2270,
            crate::refr_3d::queries::tes_object_refr_mark_as_deleted(e, crate::word_as(item))
        );
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(dropped))
        );
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_9ac0,
        crate::cell_refs::scene_effects::play_door_sound(
            e,
            crate::word_as(me),
            crate::word_as(0u32)
        )
    );
    if is_actor(e, me) {
        typed_call!(
            crate::audio::FAMILY,
            0x0083_5980,
            crate::audio::radio::fallout_radio_disable_npc_radio(e, crate::word_as(me))
        );
    }
}

/// Bytes of the locals of [`tes_object_refr_set_location_on_reference`] and
/// the offset of its `ebp` in them.
const LOCATION_FRAME: u32 = 0x50;
const LOCATION_EBP: i32 = 0x44;

// Typed from 00575830
/// `TESObjectREFR::SetLocationOnReference` (Xbox PDB): moves the reference
/// to the `NiPoint3` at `location`. A position outside the range the exe
/// accepts is replaced: while the object `011ddf38` is loading
/// (`0042ce10`) a component equal to `+-FLT_MAX` or outside
/// `+-4096000` (limits at `01030ed0` / `01030ec8`), otherwise `X` or `Y`
/// outside `+-4096000`, makes the virtual at `+0x138` write a valid position
/// to a local (starting from the zero vector `011f426c`) and `Z` is raised
/// by 10.0 (`01020758`). A persistent reference of a fixed-reference world
/// space is removed from that space's persistent data during the move
/// (`00587e40`) and added again afterwards (`00587d10`). The position is
/// stored at `+0x30` (`OBJ_REFR::Location`); when it was replaced and the
/// reference has a 3D, the node's translation is set (`00440460`), its
/// collision simulation reset (`00c6bd00`), its properties updated
/// (`00a5a040`) and the node updated with a fresh `NiUpdateData`
/// (`0043d410`, `00a59c60`). Ends with the virtual at `+0x48` with 2.
pub fn tes_object_refr_set_location_on_reference(
    e: &mut Engine,
    this: Ptr<TESObjectREFR>,
    location: Ptr,
) {
    let me = this.addr();
    let loc = location.addr();
    e.with_stack(LOCATION_FRAME, |e, block| {
        let at = |offset: i32| (block.addr() as i32 + LOCATION_EBP + offset) as u32;
        let corrected = at(-0x10);
        let mut replaced = false;
        copy_words(e, corrected, ZERO_VECTOR, 3);
        copy_words(e, at(-0x1c), ZERO_VECTOR, 3);
        let x = f64::from(e.mem.f32(loc));
        let y = f64::from(e.mem.f32(loc + 4));
        let z = f64::from(e.mem.f32(loc + 8));
        let limit = e.global::<f64>(0x0103_0ed0);
        let negative_limit = e.global::<f64>(0x0103_0ec8);
        let loading_object = e.global::<u32>(GLOBAL_LOADING_OBJECT);
        if loading_object != 0
            && typed_call!(
                crate::extra_data::FAMILY,
                0x0042_ce10,
                crate::extra_data::classes::flag_2_of_244(e, crate::word_as(loading_object))
            )
            .into_ret()
            .bool()
        {
            let largest = e.global::<f64>(0x0102_31b0);
            let smallest = e.global::<f64>(0x0102_41b0);
            if x == largest
                || x == smallest
                || y == largest
                || y == smallest
                || z == largest
                || z == smallest
                || x.is_nan()
                || y.is_nan()
                || x >= limit
                || x <= negative_limit
                || y >= limit
                || y <= negative_limit
            {
                e.mem.set_u32(at(-0x24), 0);
                e.vcall(me, 0x138, &args![corrected, at(-0x1c), at(-0x24), 0u32]);
                raise_height(e, corrected);
                replaced = true;
            }
        } else if x > limit || x < negative_limit || y > limit || y < negative_limit {
            copy_words(e, at(-0x30), ZERO_VECTOR, 3);
            e.mem.set_u32(at(-0x34), 0);
            e.vcall(me, 0x138, &args![corrected, at(-0x30), at(-0x34), 0u32]);
            raise_height(e, corrected);
            replaced = true;
        }
        let mut world = 0;
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_53d0,
            crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(me))
        )
        .into_ret()
        .bool()
            && typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_7c80,
                crate::cell_refs::world_terrain::is_fixed_ref(e, crate::word_as(me))
            )
            .into_ret()
            .bool()
        {
            world = e
                .inline_helper()
                .call(0x0057_5d70, &engine_core::args![this])
                .u32();
            if world != 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0058_7e40,
                    crate::cell_refs::world_terrain::remove_from_persistent_ref_data(
                        e,
                        crate::word_as(world),
                        crate::word_as(me)
                    )
                );
            }
        }
        // OBJ_REFR::Location (Xbox PDB) +0x30
        if !replaced {
            // Seam (JIP's H13, `SetRefrPositionHook` at `0x575A7F`): words: the reference, the
            // location; an answer means the position is written already (the player kept at the
            // synchronized node, or the location).
            if e.site(0x0057_5a7f, &[me, loc]).is_none() {
                copy_words(e, me + 0x30, loc, 3);
            }
        } else {
            copy_words(e, me + 0x30, corrected, 3);
            let node = node_of(e, me);
            if node != 0 {
                let node = node_of(e, me);
                typed_call!(
                    crate::animation::FAMILY,
                    0x0044_0460,
                    crate::animation::bone::set_translate(
                        e,
                        crate::word_as(node),
                        crate::word_as(corrected)
                    )
                );
                // TESObjectREFR::pLoadedData (Xbox PDB) +0x64, 3D slot at +0x14
                let slot = e.mem.u32(me + 0x64) + 0x14;
                let collision = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_bd00,
                    crate::havok::shape_resources::bhk_ni_collision_object_reset_sim(
                        e,
                        crate::word_as(collision),
                        crate::word_as(1u32)
                    )
                );
                let slot = e.mem.u32(me + 0x64) + 0x14;
                let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_a040,
                    crate::scene::properties::update_properties(e, crate::word_as(object))
                );
                let update = at(-0x40);
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0043_d410,
                    crate::game_update::frame::update_data_new(
                        e,
                        crate::word_as(update),
                        crate::word_as(0.0f32),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
                let slot = e.mem.u32(me + 0x64) + 0x14;
                let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_9c60,
                    crate::scene::walk::update(e, crate::word_as(object), crate::word_as(update))
                );
            }
        }
        if world != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_7d10,
                crate::cell_refs::world_terrain::add_to_persistent_ref_data(
                    e,
                    crate::word_as(world),
                    crate::word_as(me)
                )
            );
        }
        e.vcall(me, 0x48, &args![2u32]);
    });
}

/// Raises the `Z` of the `NiPoint3` at `vector` by 10.0 (`01020758`),
/// rounding to `float`.
fn raise_height(e: &mut Engine, vector: u32) {
    let height =
        (x87_step(f64::from(e.mem.f32(vector + 8))) + e.global::<f64>(0x0102_0758)).value();
    e.mem.set_f32(vector + 8, height as f32);
}

// Typed from 00575b70
/// `TESObjectREFR::SetLocationOnReferenceZ` (Xbox PDB): calls
/// [`tes_object_refr_set_location_on_reference`] with the current position
/// whose `Z` is replaced by `z`.
pub fn tes_object_refr_set_location_on_reference_z(
    e: &mut Engine,
    this: Ptr<TESObjectREFR>,
    z: f32,
) {
    let me = this.addr();
    e.with_stack(0xc, |e, local| {
        // OBJ_REFR::Location (Xbox PDB) +0x30
        copy_words(e, local.addr(), me + 0x30, 3);
        e.mem.set_f32(local.addr() + 8, z);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5830,
            crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                e,
                crate::word_as(this),
                crate::word_as(local)
            )
        );
    });
}

// Typed from 00576130
/// `TESObjectREFR::AddObjecttoContainer` (Xbox PDB). With an extra data list
/// (`extra_data`): an ownership that is the reference's own owner
/// (`ExtraDataList::GetOwner` `00418660` against `TESObjectREFR::GetOwner`
/// `00567790`) is removed (`0041aed0`); for the reference the list points to
/// (`GetReferencePointer`, `0041c8d0`) the process lists give the actors
/// that have it as target (`0096f450` on its form id and this reference):
/// each one is given a new current target (`Actor::SetCurrentTarget`,
/// `00881620`) of this reference when `Actor::GetCurrentPackageTarget`
/// (`00881650`) says it has one, 0 otherwise, and the list is released
/// (`00470470`, `004702f0` with 1). In every case it ends with
/// `00574fa0(first, extra_data, third)` on this reference.
pub fn tes_object_refr_add_objectto_container(
    e: &mut Engine,
    this: Ptr<TESObjectREFR>,
    first: u32,
    extra_data: u32,
    third: u32,
) {
    let me = this.addr();
    if extra_data != 0 {
        if typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8660,
            crate::extra_data::access::ownership(e, crate::word_as(extra_data))
        )
        .into_ret()
        .u32()
            != 0
        {
            let owner = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8660,
                crate::extra_data::access::ownership(e, crate::word_as(extra_data))
            )
            .into_ret()
            .u32();
            let own = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_7790,
                crate::cell_refs::refr_ownership::owner(e, crate::word_as(me))
            )
            .into_ret()
            .u32();
            if owner == own {
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_aed0,
                    crate::extra_data::setters::remove_ownership(e, crate::word_as(extra_data))
                );
            }
        }
        let target = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_c8d0,
            crate::extra_data::cell_data::reference_pointer(e, crate::word_as(extra_data))
        )
        .into_ret()
        .u32();
        if target != 0 {
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, target));
            let head = typed_call!(
                crate::ai::FAMILY,
                0x0096_f450,
                crate::ai::process_lists::collect_actors_for(
                    e,
                    crate::word_as(OBJECT_PROCESS_LISTS),
                    crate::word_as(form_id),
                    crate::word_as(me)
                )
            )
            .into_ret()
            .u32();
            let mut node = head;
            while node != 0 {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                if e.mem.u32(slot) == 0 {
                    break;
                }
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let actor = e.mem.u32(slot);
                if actor != 0
                    && typed_call!(
                        crate::ai::FAMILY,
                        0x0088_1650,
                        crate::ai::actor_core_packages::current_package_target(
                            e,
                            crate::word_as(actor)
                        )
                    )
                    .into_ret()
                    .u32()
                        != 0
                {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0088_1620,
                        crate::ai::actor_core_packages::set_current_target(
                            e,
                            crate::word_as(actor),
                            crate::word_as(me)
                        )
                    );
                } else {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0088_1620,
                        crate::ai::actor_core_packages::set_current_target(
                            e,
                            crate::word_as(actor),
                            crate::word_as(0u32)
                        )
                    );
                }
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
            if head != 0 {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0047_0470,
                    crate::scene::containers::list_clear(e, crate::word_as(head))
                );
                typed_call!(
                    crate::scene::FAMILY,
                    0x0047_02f0,
                    crate::scene::containers::list_delete(
                        e,
                        crate::word_as(head),
                        crate::word_as(1u32)
                    )
                );
            }
        }
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0057_4fa0,
        crate::forms::unplaced_a_005::inventory::ref_add_item(
            e,
            crate::word_as(me),
            crate::word_as(first),
            crate::word_as(extra_data),
            crate::word_as(third)
        )
    );
}

// Typed from 00576470
/// `TESObjectREFR::ClampToGround` (Xbox PDB): with a parent cell, takes the
/// position (virtual `+0x1f4`), asks the cell for the land height at it
/// (`TESObjectCELL::GetLandHeight`, `005547c0`) and, when there is one,
/// moves the reference there with
/// [`tes_object_refr_set_location_on_reference`]. Returns whether it did.
pub fn tes_object_refr_clamp_to_ground(e: &mut Engine, this: Ptr<TESObjectREFR>) -> bool {
    let me = this.addr();
    let mut clamped = false;
    let cell = parent_cell(e, me);
    if cell != 0 {
        let position = e.vcall(me, 0x1f4, &args![]).u32();
        e.with_stack(0x10, |e, block| {
            let (point, height) = (block.addr(), block.addr() + 0xc);
            copy_words(e, point, position, 3);
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_47c0,
                crate::cell_refs::methods::tes_object_cell_get_land_height(
                    e,
                    crate::word_as(cell),
                    crate::word_as(point),
                    crate::word_as(height)
                )
            )
            .into_ret()
            .bool()
            {
                let ground = e.mem.f32(height);
                e.mem.set_f32(point + 8, ground);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5830,
                    crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                        e,
                        crate::word_as(this),
                        crate::word_as(Ptr::<()>::new(point))
                    )
                );
                clamped = true;
            }
        });
    }
    clamped
}

// Typed from 005764f0
/// cdecl function of two pointers, `first` and `second` (the byte at `second + 4`
/// is cleared). When the setting object `011ca394` has its byte set
/// the 3D owner of `first` (`0044ddc0`) gets `004902f0(0)`,
/// [`fn_00576640`] with 0 and [`fn_00576660`] with 1, and `second[4] = 0`.
/// Otherwise, with the setting `011ca3ec` set and a `first`, the reference
/// found for the owner's 3D (`0056f930`) decides: the owner is changed that
/// way only when the base object is of a type `TESContainer::
/// ContainerCanHoldType` (`00481f30`) accepts, not a form of type `0x1e`
/// that `0046f070` rejects; in every other case `00c66ff0(first, second)`
/// runs.
pub fn fn_005764f0(e: &mut Engine, first: u32, second: u32) {
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(0x011c_a394u32))
    )
    .into_ret()
    .u32();
    if e.mem.u8(setting) != 0 {
        let owner = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, first));
        change_owner(e, owner, second);
        return;
    }
    let mut fallback = true;
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(0x011c_a3ecu32))
    )
    .into_ret()
    .u32();
    if e.mem.u8(setting) != 0 && first != 0 {
        let owner = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, first));
        let found = typed_call!(
            crate::scene::FAMILY,
            0x0056_f930,
            crate::scene::helpers::reference_for_3d(e, crate::word_as(owner))
        )
        .into_ret()
        .u32();
        if found != 0 {
            if base_form(e, found) != 0 {
                let kind = base_form_type(e, found);
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0048_1f30,
                    crate::forms::actor_inventory::can_hold_type(e, crate::word_as(kind))
                )
                .into_ret()
                .bool()
                {
                    fallback = false;
                }
            }
            if !fallback && base_form_type(e, found) == 0x1e {
                let base = base_form(e, found);
                if base != 0
                    && !typed_call!(
                        crate::forms::FAMILY,
                        0x0046_f070,
                        crate::forms::fields::tesdatahandler_test_bit_1_at_a8(
                            e,
                            crate::word_as(base)
                        )
                    )
                    .into_ret()
                    .bool()
                {
                    fallback = true;
                }
            }
            if !fallback {
                change_owner(e, owner, second);
            }
        }
    }
    if fallback {
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_6ff0,
            crate::havok::world_queries::bhk_collision_agent_update(
                e,
                crate::word_as(first),
                crate::word_as(second)
            )
        );
    }
}

/// The body [`fn_005764f0`] runs in two places: `004902f0(owner, 0)`,
/// [`fn_00576640`] and [`fn_00576660`] on it, and `second[4] = 0`.
fn change_owner(e: &mut Engine, owner: u32, second: u32) {
    typed_call!(
        crate::animation::FAMILY,
        0x0049_02f0,
        crate::animation::anim_object::node_set_flag(
            e,
            crate::word_as(owner),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0057_6640,
        crate::dispatch::forward::tesobjectrefr_forward_4(
            e,
            crate::word_as(Ptr::<()>::new(owner)),
            crate::word_as(0u8)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0057_6660,
        crate::dispatch::forward::tesobjectrefr_forward_5(
            e,
            crate::word_as(Ptr::<()>::new(owner)),
            crate::word_as(1u8)
        )
    );
    e.mem.set_u8(second + 4, 0);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0057_2d50, fn_00572d50(Ptr<TESObjectREFR>, u32)),
        entry!(
            0x0057_3170,
            tes_object_refr_activate(Ptr<TESObjectREFR>, u32, u8, u32, u32) -> bool
        ),
        entry!(
            0x0057_3800,
            tes_object_refr_move_ref_to_new_space(Ptr<TESObjectREFR>, u32, u32)
        ),
        entry!(0x0057_3f40, fn_00573f40(Ptr<TESObjectREFR>)),
        entry!(0x0057_4400, tes_object_refr_disable(Ptr<TESObjectREFR>)),
        entry!(
            0x0057_5830,
            tes_object_refr_set_location_on_reference(Ptr<TESObjectREFR>, Ptr)
        ),
        entry!(
            0x0057_5b70,
            tes_object_refr_set_location_on_reference_z(Ptr<TESObjectREFR>, f32)
        ),
        entry!(
            0x0057_6130,
            tes_object_refr_add_objectto_container(Ptr<TESObjectREFR>, u32, u32, u32)
        ),
        entry!(
            0x0057_6470,
            tes_object_refr_clamp_to_ground(Ptr<TESObjectREFR>) -> bool
        ),
        entry!(0x0057_64f0, fn_005764f0(u32, u32)),
    ]
}
