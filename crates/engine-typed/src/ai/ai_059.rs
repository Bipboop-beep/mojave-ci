//! Draft typed conversions for batch ai-059 (13 addresses).
//!
//! Source units (engine-fallout-ai/src/units/fallout_ai/):
//! - muzzleflash.rs:    `009bb8a0` MuzzleFlash::UpdateLight
//! - patrolpackage.rs:  `009f2c30` HandleDeletedReference, `009f2ea0` SetNextReferenceForPatrol,
//!                      `009f33d0` SaveGame, `009f34e0` LoadGame
//! - playermover.rs:    `009e9e50` PlayerMover::Update
//! - run_006f23d0.rs:   `006f2510`, `006f2630`, `006f2750` BSScrapArray constructors
//! - run_008443f0.rs:   `00844590`, `00844690` NiTMapBase constructors
//! - run_008c1d20.rs:   `008c1d20` item cast-spell on an actor
//!
//! Callee conversion status (checked against typed_full_map.json and engine-typed/src on
//! 2026-12-15):
//! - Leaf functions (typed_call!(leaf::FAMILY, ...)): 00559450 (word_at_0), 00726070 (word_at_4),
//!   0044ddc0 (word_at_8), 00877a30 (array_element), 008d8520 (word_at_68) — all in
//!   engine-core/src/typed/leaf.rs, not in the family map.
//! - Already converted (typed_call! with family::module::func): see each function body.
//! - NOT converted (e.call): 00ec43fb (__RTDynamicCast), 0094c950 (player notify).
//! - X87 signature mismatches kept as e.call: 00567400 (scale: typed returns f32, original reads
//!   f64 from ST0), 004e4470 (teswater_query_2: typed takes f32, original passes u32 bits and
//!   reads f64), 00408840 (abs: same mismatch). Using the typed forms would change behaviour
//!   between direct and address mode.
//! - Same-batch self-recursion (typed_call!(FAMILY, own_addr, ...)): 009f2ea0.
//! - Mod seams kept: JIP LN's `e.site` row at 009bb906 in muzzle_flash_update_light.
//!
//! DRAFT — research only. Not built. Field offsets are from the translations' layout! images
//! (Xbox PDB names) and need verification against the PC code before this is committed.

use super::FAMILY;
use crate::word_as;

use engine_core::typed::leaf;
use engine_core::x87::{x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_sub};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

// ===========================================================================
// muzzleflash.rs — MuzzleFlash::UpdateLight
// ===========================================================================

/// `MuzzleFlash` field `bEnabled` (+0x00).
const MUZZLE_FLASH_B_ENABLED: u32 = 0x00;
/// `MuzzleFlash` field `spLight` (+0x10), an `NiPointer<NiLight>`.
const MUZZLE_FLASH_SP_LIGHT: u32 = 0x10;
/// JIP LN NVSE's fix hook site in `UpdateLight` (the `SetMuzzleFlashFadeHook` jump).
const JIP_MUZZLE_FLASH_FADE_HOOK: u32 = 0x009b_b906;

/// The flash's light (`spLight` smart-pointer read, `00559450`).
fn flash_light(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.byte_add(MUZZLE_FLASH_SP_LIGHT))
    )
}

// Typed from 009bb8a0
/// `MuzzleFlash::UpdateLight` (Xbox PDB): with a light, adds it to the
/// shadow scene node while the flash is enabled (if not there yet) and
/// gives it 1.0 when enabled, 0.0 otherwise.
pub fn muzzle_flash_update_light(e: &mut Engine, this: Ptr) {
    if flash_light(e, this) == 0 {
        return;
    }
    if e.mem.u8(this.addr() + MUZZLE_FLASH_B_ENABLED) != 0 {
        let light = flash_light(e, this);
        let scene = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, 0u32)
        );
        if typed_call!(
            crate::scene_node::FAMILY,
            0x00b5_b4a0,
            crate::scene_node::lists::get_light(e, word_as(scene), light)
        ) == 0
        {
            let light = flash_light(e, this);
            let scene = typed_call!(
                crate::multibound::FAMILY,
                0x0045_0b80,
                crate::multibound::getters::shadow_scene_node(e, 0u32)
            );
            typed_call!(
                crate::scene_node::FAMILY,
                0x00b5_c940,
                crate::scene_node::lists::add_light(e, word_as(scene), light, 1u8)
            );
        }
    }
    // JIP LN NVSE's G96 (group GK's row and handler, a fix row: `SetMuzzleFlashFadeHook`, a jump
    // here) gives the light its form's fade itself when it answers (words: the flash, its light).
    // One load while JIP's fixes are not in.
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        let light = flash_light(e, this);
        if e.site(JIP_MUZZLE_FLASH_FADE_HOOK, &[this.addr(), light])
            .is_some()
        {
            return;
        }
    }
    let value = if e.mem.u8(this.addr() + MUZZLE_FLASH_B_ENABLED) != 0 {
        1.0f32
    } else {
        0.0
    };
    let light = flash_light(e, this);
    typed_call!(
        crate::forms::FAMILY,
        0x0050_dd20,
        crate::forms::methods::update_after_change(e, word_as(light), value)
    );
}

// ===========================================================================
// patrolpackage.rs — PatrolActorPackageData
// ===========================================================================

/// `PatrolActorPackageData` field `eState` (+0x04).
const PATROL_E_STATE: u32 = 0x04;
/// `PatrolActorPackageData` field `fCurrentTimeAtReference` (+0x08).
const PATROL_F_CURRENT_TIME_AT_REFERENCE: u32 = 0x08;
/// `PatrolActorPackageData` field `bPatrolDirection` (+0x0c).
const PATROL_B_PATROL_DIRECTION: u32 = 0x0c;
/// `PatrolActorPackageData` field `pActor` (+0x10).
const PATROL_P_ACTOR: u32 = 0x10;
/// `PatrolActorPackageData` field `pPackage` (+0x14).
const PATROL_P_PACKAGE: u32 = 0x14;
/// `PatrolActorPackageData` field `pPackageData` (+0x18).
const PATROL_P_PACKAGE_DATA: u32 = 0x18;
/// `PatrolActorPackageData` field `References`, the embedded `BSSimpleArray` (+0x1c).
const PATROL_REFERENCES: u32 = 0x1c;
/// `PatrolActorPackageData` field `bCircularArray` (+0x2c).
const PATROL_B_CIRCULAR_ARRAY: u32 = 0x2c;
/// `PatrolActorPackageData` field `iLoopAroundIndex` (+0x30).
const PATROL_I_LOOP_AROUND_INDEX: u32 = 0x30;
/// `PatrolActorPackageData` field `iCurrentReference` (+0x34).
const PATROL_I_CURRENT_REFERENCE: u32 = 0x34;
/// The actor's position getter: vtable slot `0x1f4` (no stack words).
const ACTOR_GET_POSITION_SLOT: u32 = 0x1f4;
/// The global object `0042ce10` is called on (`011ddf38`).
const PATROL_GLOBAL_OBJECT: u32 = 0x011d_df38;
/// `__RTDynamicCast` (`00ec43fb`, `cdecl`, five words) — not converted.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The type descriptors of `TESForm` (`01183028`), `TESPackage` (`011846a0`) and
/// `TESObjectREFR` (`011841cc`).
const FORM_TYPE_DESCRIPTOR: u32 = 0x0118_3028;
const PACKAGE_TYPE_DESCRIPTOR: u32 = 0x0118_46a0;

/// The address of the embedded `References` array.
fn patrol_references(this: Ptr) -> u32 {
    this.addr().wrapping_add(PATROL_REFERENCES)
}

/// The reference at `index` of `References`.
fn patrol_reference_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let slot = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, patrol_references(this), index)
    );
    e.mem.u32(slot)
}

/// The `ExtraDataList` of `reference` (`005d43c0`), or 0 for a null reference.
fn patrol_extra_data(e: &mut Engine, reference: u32) -> u32 {
    if reference != 0 {
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, reference)
        )
    } else {
        0
    }
}

/// The size of `References` (`0044ddc0` on the array, its word at +8).
fn patrol_array_size(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, patrol_references(this))
    )
}

// Typed from 009f2c30
/// `PatrolActorPackageData::HandleDeletedReference` (Xbox PDB), `RET 4`. The patrolling actor
/// itself: the current reference is released, `eState` becomes 3 and the actor, package and
/// patrol data are cleared. Any other reference is removed from `References` wherever it occurs,
/// `iCurrentReference` stepping back (wrapping) when it was at or past the removed index; then,
/// with an actor, outside `0042ce10` of the object at `011ddf38`, and when
/// `SetCurrentReference(iCurrentReference)` fails, the patrol resumes from the actor's position
/// (vtable slot `0x1f4`).
pub fn patrol_actor_package_data_handle_deleted_reference(
    e: &mut Engine,
    this: Ptr,
    reference: u32,
) {
    if reference == e.mem.u32(this.addr() + PATROL_P_ACTOR) {
        typed_call!(
            crate::ai::FAMILY,
            0x009f_2b30,
            crate::ai::components::patrolpackage_release(e, this)
        );
        e.mem.set_u32(this.addr() + PATROL_E_STATE, 3);
        e.mem.set_u32(this.addr() + PATROL_P_ACTOR, 0);
        e.mem.set_u32(this.addr() + PATROL_P_PACKAGE, 0);
        e.mem.set_u32(this.addr() + PATROL_P_PACKAGE_DATA, 0);
        return;
    }
    let mut index = 0u32;
    while index < patrol_array_size(e, this) {
        if patrol_reference_at(e, this, index) == reference {
            typed_call!(
                crate::ai::FAMILY,
                0x006b_f8f0,
                crate::ai::methods::bs_simple_array_item_change_remove(
                    e,
                    word_as(patrol_references(this)),
                    index,
                    true
                )
            );
            let current = e.mem.u32(this.addr() + PATROL_I_CURRENT_REFERENCE);
            if current >= index {
                e.mem.set_u32(
                    this.addr() + PATROL_I_CURRENT_REFERENCE,
                    current.wrapping_sub(1),
                );
            }
            index = index.wrapping_sub(1);
        }
        index = index.wrapping_add(1);
    }
    if e.mem.u32(this.addr() + PATROL_P_ACTOR) == 0 {
        return;
    }
    let object = e.mem.u32(PATROL_GLOBAL_OBJECT);
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, object)
    ) {
        return;
    }
    let current = e.mem.u32(this.addr() + PATROL_I_CURRENT_REFERENCE);
    if typed_call!(
        FAMILY,
        0x009f_30d0,
        super::combat_groups::patrol_actor_package_data_set_current_reference(e, this, current);
        inline
    ) != 0
    {
        return;
    }
    let actor = e.mem.u32(this.addr() + PATROL_P_ACTOR);
    let position = e.vcall(actor, ACTOR_GET_POSITION_SLOT, &args![]).u32();
    typed_call!(
        FAMILY,
        0x009f_31c0,
        super::combat_behavior::patrol_actor_package_data_resume_repeatable_patrol(
            e, this, position
        );
        inline
    );
}

// Typed from 009f2ea0
/// Advances the patrol index in the current direction, handling wrap-around and direction flips.
/// reaching -1: a circular repeating patrol ends (0, result 0), another repeating one turns
/// forward again (0 for a one-element array, else 1, direction flipped), a one-way one ends.
/// With `apply` (its low byte) the new index is only taken through `SetCurrentReference`; when
/// that refuses it and no other reference (the current one excepted) can be used by the actor
/// (`ExtraDataList::GetPatrolRefCanBeUsedBy`, a reference without a list counting as unusable),
/// the result is that of `SetNextReferenceForPatrol(0)`. Without `apply` the index is stored.
pub fn patrol_actor_package_data_set_next_reference_for_patrol(
    e: &mut Engine,
    this: Ptr,
    apply: u32,
) -> u8 {
    let mut next = e.mem.u32(this.addr() + PATROL_I_CURRENT_REFERENCE);
    let mut result = 1u8;
    let data = e.mem.u32(this.addr() + PATROL_P_PACKAGE_DATA);
    let repeats = data != 0
        && typed_call!(
            crate::dispatch::FAMILY,
            0x004f_1540,
            crate::dispatch::refs::extra_kind(e, word_as(data))
        ) != 0;
    let flip = |e: &mut Engine| {
        let direction = e.mem.u8(this.addr() + PATROL_B_PATROL_DIRECTION);
        e.mem.set_u8(
            this.addr() + PATROL_B_PATROL_DIRECTION,
            u8::from(direction == 0),
        );
    };
    if e.mem.u8(this.addr() + PATROL_B_PATROL_DIRECTION) != 0 {
        next = next.wrapping_add(1);
        if next == patrol_array_size(e, this) {
            if repeats {
                if e.mem.u8(this.addr() + PATROL_B_CIRCULAR_ARRAY) != 0 {
                    next = e.mem.u32(this.addr() + PATROL_I_LOOP_AROUND_INDEX);
                } else {
                    next = if patrol_array_size(e, this) == 1 {
                        0
                    } else {
                        next.wrapping_sub(2)
                    };
                    flip(e);
                }
            } else {
                next = 0;
                result = 0;
            }
        }
    } else {
        next = next.wrapping_sub(1);
        if next == u32::MAX {
            if repeats {
                if e.mem.u8(this.addr() + PATROL_B_CIRCULAR_ARRAY) != 0 {
                    next = 0;
                    result = 0;
                } else {
                    next = u32::from(patrol_array_size(e, this) != 1);
                    flip(e);
                }
            } else {
                next = 0;
                result = 0;
            }
        }
    }
    if apply as u8 == 0 {
        e.mem
            .set_u32(this.addr() + PATROL_I_CURRENT_REFERENCE, next);
        return result;
    }
    if next == e.mem.u32(this.addr() + PATROL_I_CURRENT_REFERENCE) {
        return result;
    }
    if typed_call!(
        FAMILY,
        0x009f_30d0,
        super::combat_groups::patrol_actor_package_data_set_current_reference(e, this, next);
        inline
    ) != 0
    {
        return result;
    }
    let size = patrol_array_size(e, this);
    let mut usable = size.wrapping_sub(1);
    let mut index = 0u32;
    while index < size {
        let reference = patrol_reference_at(e, this, index);
        let extra = patrol_extra_data(e, reference);
        if index != e.mem.u32(this.addr() + PATROL_I_CURRENT_REFERENCE) {
            let actor = e.mem.u32(this.addr() + PATROL_P_ACTOR);
            if extra == 0
                || !typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_f3d0,
                    crate::extra_data::more_setters::patrol_ref_can_be_used_by(e, extra, actor)
                )
            {
                usable = usable.wrapping_sub(1);
            }
        }
        index = index.wrapping_add(1);
    }
    if usable == 0 {
        return typed_call!(
            FAMILY,
            0x009f_2ea0,
            patrol_actor_package_data_set_next_reference_for_patrol(e, this, 0u32)
        );
    }
    result
}

// Typed from 009f33d0
/// `PatrolActorPackageData::SaveGame` (Xbox PDB), `RET 4`: writes `eState`,
/// `fCurrentTimeAtReference`, `iCurrentReference` (4 bytes each), `bPatrolDirection`,
/// `bCircularArray` (1 byte each), `iLoopAroundIndex`, the package's form id, the array's
/// size (`SaveVariableSizedValue`; 0 when the array's address is null, which the exe tests) and
/// each reference's form id (`006a7ad0` gives the element's address).
pub fn patrol_actor_package_data_save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    let base = this.addr();
    for (offset, size) in [
        (PATROL_E_STATE, 4u32),
        (PATROL_F_CURRENT_TIME_AT_REFERENCE, 4),
        (PATROL_I_CURRENT_REFERENCE, 4),
        (PATROL_B_PATROL_DIRECTION, 1),
        (PATROL_B_CIRCULAR_ARRAY, 1),
        (PATROL_I_LOOP_AROUND_INDEX, 4),
    ] {
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                word_as(buffer),
                word_as(base.wrapping_add(offset)),
                size,
                0u32
            )
        );
    }
    let package = e.mem.u32(this.addr() + PATROL_P_PACKAGE);
    typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, word_as(buffer), word_as(package), 0u32)
    );
    let count = if patrol_references(this) != 0 {
        patrol_array_size(e, this)
    } else {
        0
    };
    typed_call!(
        crate::save::FAMILY,
        0x0086_5f60,
        crate::save::savegame_buffer::save_variable_sized_value(e, word_as(buffer), count)
    );
    for index in 0..count {
        let slot = typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(e, word_as(patrol_references(this)), index)
        );
        let reference = e.mem.u32(slot);
        typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(e, word_as(buffer), word_as(reference), 0u32)
        );
    }
}

// Typed from 009f34e0
/// Loads patrol state from a save buffer: flags, timers, index and the reference array.
/// the size of `References` (`SetSize(size, 1)`) and each element's form id is read into it.
pub fn patrol_actor_package_data_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    let base = this.addr();
    typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            word_as(buffer),
            word_as(base.wrapping_add(PATROL_E_STATE)),
            4u32
        )
    );
    let state = e.mem.u32(this.addr() + PATROL_E_STATE) as i32;
    let state = if (0..=2).contains(&state) { state } else { 0 };
    e.mem.set_u32(this.addr() + PATROL_E_STATE, state as u32);
    for (offset, size) in [
        (PATROL_F_CURRENT_TIME_AT_REFERENCE, 4u32),
        (PATROL_I_CURRENT_REFERENCE, 4),
        (PATROL_B_PATROL_DIRECTION, 1),
        (PATROL_B_CIRCULAR_ARRAY, 1),
        (PATROL_I_LOOP_AROUND_INDEX, 4),
    ] {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                word_as(buffer),
                word_as(base.wrapping_add(offset)),
                size
            )
        );
    }
    let id = typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, word_as(buffer))
    );
    let form = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, id)
    );
    // __RTDynamicCast (00ec43fb) — not converted.
    let package = e
        .call(
            DYNAMIC_CAST,
            &args![
                form,
                0u32,
                FORM_TYPE_DESCRIPTOR,
                PACKAGE_TYPE_DESCRIPTOR,
                0u32
            ],
        )
        .u32();
    e.mem.set_u32(this.addr() + PATROL_P_PACKAGE, package);
    let count = typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, word_as(buffer))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x006f_2290,
        crate::ai::process_tasks::bs_simple_array_tes_object_weap_set_size(
            e,
            word_as(patrol_references(this)),
            count,
            1u8
        )
    );
    for index in 0..count {
        let slot = typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(e, word_as(patrol_references(this)), index)
        );
        typed_call!(
            crate::save::FAMILY,
            0x0086_48e0,
            crate::save::load_game_buffer::load_form_id_into(e, word_as(buffer), word_as(slot))
        );
    }
}

// ===========================================================================
// playermover.rs — PlayerMover::Update
// ===========================================================================

/// `PlayerMover` field `SideVec` (+0x88), an inline `NiPoint3`.
const PLAYER_MOVER_SIDE_VEC: u32 = 0x88;
/// `PlayerMover` field `MoveMode` (+0x94).
const PLAYER_MOVER_MOVE_MODE: u32 = 0x94;
/// The player character pointer global.
const PLAYER_CHARACTER_GLOBAL: u32 = 0x011d_ea3c;
/// A global `NiPoint3` the code copies (three plain words) to clear a point.
const UNSET_POINT_GLOBAL: u32 = 0x011f_426c;
/// `0.0` (`double`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// `pi / 4` (`double`).
const QUARTER_PI_DOUBLE: u32 = 0x0103_b100;
/// `pi / 2` (`double`).
const HALF_PI_DOUBLE: u32 = 0x0103_0f38;
/// `32.0` (`double`).
const THIRTY_TWO_DOUBLE: u32 = 0x0102_f070;
/// `NiPoint3` field offsets.
const NI_POINT3_X: u32 = 0x0;
const NI_POINT3_Y: u32 = 0x4;
/// The player's slot `0x2e8` (a bool vcall).
const PLAYER_SLOT_2E8: u32 = 0x2e8;
/// The process's slot `0x3e4` (the animation action kind).
const PROCESS_SLOT_3E4: u32 = 0x3e4;
/// The player's slot `0x2a8` (set the move vector, transformed).
const PLAYER_SLOT_2A8: u32 = 0x2a8;
/// The player's slot `0x250` (set the move vector with seconds).
const PLAYER_SLOT_250: u32 = 0x250;
/// The player's position getter slot `0x1f4`.
const PLAYER_SLOT_1F4: u32 = 0x1f4;
/// `TESObjectREFR::GetScale` (`00567400`) — kept as e.call: the typed form returns f32 but the
/// original reads the full f64 from ST0.
const GET_SCALE_X87: u32 = 0x0056_7400;
/// `004e4470` (cosine) — kept as e.call: the typed form takes f32 but the original passes the
/// float's bits as a word and reads f64 from ST0.
const COSINE_X87: u32 = 0x004e_4470;
/// `00408840` (float abs) — kept as e.call: same x87 word/f64 mismatch.
const FLOAT_ABS_X87: u32 = 0x0040_8840;

/// Copies three words (an `NiPoint3` copied through integer registers).
fn copy_point_words(e: &mut Engine, from: u32, to: u32) {
    for i in 0..3 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

/// `Update`'s sideways term: `00408840(004e4470(pi/2 - angle) * forward)`,
/// each `float` argument stored before it is pushed. The x87 callees stay `e.call`: their typed
/// forms take `f32` and return `f32`, but the exe passes the float's bits as a word and leaves
/// the result in ST0 as a double.
fn sideways_part(e: &mut Engine, half_pi: f64, angle: f32, forward: f32) -> f64 {
    // `FSUBR qword` (`009ea12c`/`009ea174`), `FMUL dword` (`009ea144`/`009ea18c`).
    let complement = x87_sub(half_pi, x87_load32(angle.to_bits())) as f32;
    let sine = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_4470,
        crate::cell_refs::operations::teswater_query_2(e, crate::word_as(complement.to_bits()))
    ))
    .f64();
    let product = x87_mul(sine, x87_m32(forward.to_bits())) as f32;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0040_8840,
        crate::pathing::point::abs(e, crate::word_as(product.to_bits()))
    ))
    .f64()
}

// Typed from 009e9e50
/// Builds the player move vector each frame from input or animation data.
/// The vector starts cleared. Unless `00886b30` (on the player, with the
/// vector) fills it, it comes from the animation: the first-person
/// animation (`GetAnimation(0)`), or the third-person one (`(1)`) when
/// `004eaf60` (the player's byte +0x64A) is clear and the two differ in
/// `004301b0(1)` or there is no first-person one; `00494390` writes the
/// animation's movement into it. A character controller (`MobileObject::
/// GetCharController` + 0x410) for which `008b7320` is true clears it
/// again. With any of the move bits `0xF` set (and the player's slot 0x2E8
/// and `0050d4a0` both false, bit 0x40 clear, both lengths positive) the
/// vector is rescaled to `SideVec`'s direction. With a sideways bit (`0x3`)
/// and a forward/back bit (`0xC`) (slot 0x2E8 false, the process's slot
/// 0x3E4 not 13 or 14, y not 0) it is turned by an angle
/// `(SideVec.x * seconds * scale / y) * pi/4`. Then, when `0050d4a0` (flag
/// 0x10 of the player's dword +8) is set, the vector goes through
/// `00436aa0`/`00439e90` to the player's slot 0x2A8; otherwise it goes to
/// the player's slot 0x250 with `seconds`, and if the player stands more
/// than 32 units below the land height of its cell (`008d6f30`, the word
/// at +0x40), it is put 32 above it (slot 0x2A8).
pub fn player_mover_update(e: &mut Engine, this: Ptr, seconds: f32) {
    let player = e.global::<u32>(PLAYER_CHARACTER_GLOBAL);
    e.with_stack(0x28, |e, frame| {
        let vector = frame.addr();
        let transformed = frame.addr() + 0x0c;
        let position = frame.addr() + 0x18;
        let land_height = frame.addr() + 0x24;
        copy_point_words(e, UNSET_POINT_GLOBAL, vector);

        let mut animation = typed_call!(
            crate::game_update::FAMILY,
            0x0095_0a60,
            crate::game_update::player_steps::animation(e, player, 0u8)
        );
        if typed_call!(
            crate::game_update::FAMILY,
            0x004e_af60,
            crate::game_update::readers::third_person(e, player)
        ) == 0
        {
            let third_person = typed_call!(
                crate::game_update::FAMILY,
                0x0095_0a60,
                crate::game_update::player_steps::animation(e, player, 1u8)
            );
            let keep_first = animation != 0 && {
                let third_group = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0043_01b0,
                    crate::extra_data::objects::sequence_word(e, third_person, 1i32)
                );
                let first_group = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0043_01b0,
                    crate::extra_data::objects::sequence_word(e, animation, 1i32)
                );
                third_group != first_group
            };
            if !keep_first {
                animation = third_person;
            }
        }

        if !typed_call!(
            crate::ai::FAMILY,
            0x0088_6b30,
            crate::ai::movement_step::bip_step(e, word_as(player), vector)
        ) {
            if animation != 0 {
                if typed_call!(
                    crate::game_update::FAMILY,
                    0x0050_d4a0,
                    crate::game_update::readers::flag_10(e, player)
                ) {
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0049_4390,
                        crate::animation::anim_object::movement(
                            e,
                            word_as(animation),
                            word_as(vector),
                            word_as(player),
                            1u8,
                            0u8
                        )
                    );
                } else {
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0049_4390,
                        crate::animation::anim_object::movement(
                            e,
                            word_as(animation),
                            word_as(vector),
                            word_as(player),
                            0u8,
                            1u8
                        )
                    );
                }
            }
            // `MobileObject::GetCharController` (Xbox PDB).
            let controller = typed_call!(
                crate::ai::FAMILY,
                0x0093_06d0,
                crate::ai::mobile_object::char_controller(e, word_as(player))
            );
            let listener = if controller == 0 {
                0
            } else {
                controller.wrapping_add(0x410)
            };
            if listener != 0
                && typed_call!(
                    crate::ai::FAMILY,
                    0x008b_7320,
                    crate::ai::actor_locomotion::controller_state_ready(e, word_as(listener))
                )
            {
                copy_point_words(e, UNSET_POINT_GLOBAL, vector);
            }

            let zero: f64 = e.global(ZERO_DOUBLE);
            if e.mem.u32(this.addr() + PLAYER_MOVER_MOVE_MODE) & 0xf != 0
                && !e.vcall(player, PLAYER_SLOT_2E8, &args![]).bool()
                && !typed_call!(
                    crate::game_update::FAMILY,
                    0x0050_d4a0,
                    crate::game_update::readers::flag_10(e, player)
                )
            {
                // `Actor::GetAnimAction` (Xbox PDB); its result is unused.
                typed_call!(
                    crate::ai::FAMILY,
                    0x008a_7570,
                    crate::ai::actor_steps::anim_action(e, word_as(player))
                );
                let side = this.addr() + PLAYER_MOVER_SIDE_VEC;
                let side_length = typed_call!(
                    crate::pathing::FAMILY,
                    0x0045_7990,
                    crate::pathing::point::length(e, word_as(side))
                );
                let vector_length = typed_call!(
                    crate::pathing::FAMILY,
                    0x0045_7990,
                    crate::pathing::point::length(e, word_as(vector))
                );
                if side_length as f64 > zero
                    && vector_length as f64 > zero
                    && e.mem.u32(this.addr() + PLAYER_MOVER_MOVE_MODE) & 0x40 == 0
                {
                    let side_x = e.mem.f32(side + NI_POINT3_X);
                    // `FLD`, `FDIV dword`, `FSTP dword` (`009ea035`..`009ea04d`).
                    let unit_x =
                        x87_div(x87_load32(side_x.to_bits()), x87_m32(side_length.to_bits()))
                            as f32;
                    let side_y = e.mem.f32(side + NI_POINT3_Y);
                    let unit_y =
                        x87_div(x87_load32(side_y.to_bits()), x87_m32(side_length.to_bits()))
                            as f32;
                    e.mem.set_f32(
                        vector + NI_POINT3_X,
                        x87_mul(
                            x87_load32(unit_x.to_bits()),
                            x87_m32(vector_length.to_bits()),
                        ) as f32,
                    );
                    e.mem.set_f32(
                        vector + NI_POINT3_Y,
                        x87_mul(
                            x87_load32(unit_y.to_bits()),
                            x87_m32(vector_length.to_bits()),
                        ) as f32,
                    );
                }
            }

            let mode = e.mem.u32(this.addr() + PLAYER_MOVER_MOVE_MODE);
            if mode & 3 != 0
                && mode & 0xc != 0
                && !e.vcall(player, PLAYER_SLOT_2E8, &args![]).bool()
            {
                // `008d8520`: the dword at +0x68 of the player.
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
                let kind = e.vcall(process, PROCESS_SLOT_3E4, &args![]).i32();
                let forward = e.mem.f32(vector + NI_POINT3_Y);
                if !(13..=14).contains(&kind) && forward as f64 != zero {
                    let side_x = e.mem.f32(this.addr() + PLAYER_MOVER_SIDE_VEC + NI_POINT3_X);
                    // `FMUL dword` (`009ea0f5`), kept as a double (`FSTP qword`).
                    let distance =
                        x87_mul(x87_load32(side_x.to_bits()), x87_m32(seconds.to_bits()));
                    // `TESObjectREFR::GetScale` (Xbox PDB). Kept as e.call: the typed form
                    // returns f32 but the exe leaves the full double in ST0.
                    let scale = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_7400,
                        crate::cell_refs::refr_ownership::scale(e, crate::word_as(player))
                    ))
                    .f64();
                    // `FMUL qword` (`009ea106`) on the scale `GetScale` left in ST0.
                    let scaled = x87_mul(scale, distance) as f32;
                    let quarter_pi: f64 = e.global(QUARTER_PI_DOUBLE);
                    // `FDIV dword`, `FMUL qword` (`009ea10f`, `009ea112`): one chain.
                    let angle = x87_mul(
                        x87_div(x87_load32(scaled.to_bits()), x87_m32(forward.to_bits())),
                        quarter_pi,
                    ) as f32;
                    let half_pi: f64 = e.global(HALF_PI_DOUBLE);
                    let mode = e.mem.u32(this.addr() + PLAYER_MOVER_MOVE_MODE);
                    if mode & 4 != 0 {
                        let sideways = sideways_part(e, half_pi, angle, forward);
                        let x = e.mem.f32(vector + NI_POINT3_X);
                        // `FCHS`, `FADD dword` (`009ea159`).
                        e.mem.set_f32(
                            vector + NI_POINT3_X,
                            x87_add(-sideways, x87_m32(x.to_bits())) as f32,
                        );
                    } else if mode & 8 != 0 {
                        let sideways = sideways_part(e, half_pi, angle, forward);
                        let x = e.mem.f32(vector + NI_POINT3_X);
                        // `FADD dword` (`009ea1a1`).
                        e.mem.set_f32(
                            vector + NI_POINT3_X,
                            x87_add(sideways, x87_m32(x.to_bits())) as f32,
                        );
                    }
                    // Kept as e.call: x87 word-in/f64-out mismatch with the typed form.
                    let cosine = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004e_4470,
                        crate::cell_refs::operations::teswater_query_2(
                            e,
                            crate::word_as(angle.to_bits())
                        )
                    ))
                    .f64();
                    let forward = e.mem.f32(vector + NI_POINT3_Y);
                    // `FMUL dword` (`009ea1b6`).
                    e.mem.set_f32(
                        vector + NI_POINT3_Y,
                        x87_mul(cosine, x87_m32(forward.to_bits())) as f32,
                    );
                }
            }
        }

        if typed_call!(
            crate::game_update::FAMILY,
            0x0050_d4a0,
            crate::game_update::readers::flag_10(e, player)
        ) {
            let source = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_6aa0,
                crate::dispatch::refs::position(e, word_as(player))
            )
            .addr();
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9e90,
                crate::pathing::point::add(
                    e,
                    word_as(source),
                    word_as(transformed),
                    word_as(vector)
                )
            );
            e.vcall(player, PLAYER_SLOT_2A8, &args![transformed]);
        } else {
            let extra = typed_call!(
                crate::ai::FAMILY,
                0x0088_46e0,
                crate::ai::actor_frame::mover_flags(e, word_as(player))
            );
            e.vcall(
                player,
                PLAYER_SLOT_250,
                &args![x87_quiet_bits(seconds.to_bits()), vector, extra],
            );
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, player)
            );
            if cell != 0
                && !typed_call!(
                    crate::game_update::FAMILY,
                    0x0042_5fd0,
                    crate::game_update::frame::cell_is_interior(e, cell)
                )
            {
                e.mem.set_f32(land_height, 0.0);
                let current = e.vcall(player, PLAYER_SLOT_1F4, &args![]).u32();
                copy_point_words(e, current, position);
                // `TESObjectCELL::GetLand`, `TESObjectLAND::GetLandHeight` (Xbox PDB).
                let land = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_6fb0,
                    crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                        e,
                        word_as(cell)
                    )
                )
                .addr();
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0053_f180,
                    crate::cell_refs::world_terrain::get_land_height(
                        e,
                        word_as(land),
                        word_as(position),
                        word_as(land_height)
                    )
                ) {
                    let height = e.mem.f32(land_height);
                    let z = e.mem.f32(position + 8);
                    let thirty_two: f64 = e.global(THIRTY_TWO_DOUBLE);
                    // `FSUB dword`, `FCOMP qword` (`009ea2ac`).
                    if x87_sub(x87_load32(height.to_bits()), x87_m32(z.to_bits())) > thirty_two {
                        e.mem
                            // `FADD qword` (`009ea2bf`).
                            .set_f32(
                                position + 8,
                                x87_add(x87_load32(height.to_bits()), thirty_two) as f32,
                            );
                        e.vcall(player, PLAYER_SLOT_2A8, &args![position]);
                    }
                }
            }
        }
    });
}

// ===========================================================================
// run_006f23d0.rs — BSScrapArray constructors
// ===========================================================================

/// The `BSScrapArray` vtables (RTTI names read through their complete object locators):
/// `.?AV?$BSScrapArray@PAUPathEdge@PathSmoother@@$0EAA@@`,
/// `.?AV?$BSScrapArray@PAUUniqueVert@PathSmoother@@$0EAA@@` and
/// `.?AV?$BSScrapArray@PAUBoundsEdge@PathSmoother@@$0EAA@@`.
const SCRAP_ARRAY_PATH_EDGE_VTABLE: u32 = 0x0106_d7ec;
const SCRAP_ARRAY_UNIQUE_VERT_VTABLE: u32 = 0x0106_d814;
const SCRAP_ARRAY_BOUNDS_EDGE_VTABLE: u32 = 0x0106_d83c;
/// The scrap heap word of a `BSScrapArray`, `+0x10`.
const SCRAP_ARRAY_HEAP_OFFSET: u32 = 0x10;

/// The part of the three `BSScrapArray` constructors after the base constructor: the
/// instance's vtable, the heap word (`heap`, or the thread's scrap heap of the memory manager
/// when `heap` is zero) and `006b3eb0(first, second)`. Returns `this`.
fn finish_scrap_array(
    e: &mut Engine,
    this: Ptr,
    vtable: u32,
    first: u32,
    second: u32,
    heap: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), vtable);
    let heap = if heap != 0 {
        heap
    } else {
        let manager = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1020,
            crate::draw_f::memory::memory_manager(e)
        );
        e.call(0x00aa_42e0, &args![manager.addr()]).u32()
    };
    e.mem.set_u32(this.addr() + SCRAP_ARRAY_HEAP_OFFSET, heap);
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, word_as(this), first, second)
    );
    this
}

// Typed from 006f2510
/// Constructs a scrap-array of path edges with the given heap and initial pair.
pub fn fn_006f2510(e: &mut Engine, this: Ptr, first: u32, second: u32, heap: u32) -> Ptr {
    typed_call!(
        crate::pathing::FAMILY,
        0x006f_30e0,
        crate::pathing::search::smoother_path_edge_array(e, word_as(this))
    );
    finish_scrap_array(e, this, SCRAP_ARRAY_PATH_EDGE_VTABLE, first, second, heap)
}

// Typed from 006f2630
/// Constructs a scrap-array of unique vertices, same shape as the path-edge array.
// The C++ exception frame (FS:[0] chain, one unwind state for the base) is not translated.
pub fn fn_006f2630(e: &mut Engine, this: Ptr, first: u32, second: u32, heap: u32) -> Ptr {
    typed_call!(
        crate::pathing::FAMILY,
        0x006f_3110,
        crate::pathing::search::smoother_unique_vertex_array(e, word_as(this))
    );
    finish_scrap_array(e, this, SCRAP_ARRAY_UNIQUE_VERT_VTABLE, first, second, heap)
}

// Typed from 006f2750
/// Constructs a scrap-array of bounds edges, same shape as the path-edge array.
// The C++ exception frame (FS:[0] chain, one unwind state for the base) is not translated.
pub fn fn_006f2750(e: &mut Engine, this: Ptr, first: u32, second: u32, heap: u32) -> Ptr {
    typed_call!(
        crate::pathing::FAMILY,
        0x006f_3140,
        crate::pathing::search::smoother_bounds_edge_array(e, word_as(this))
    );
    finish_scrap_array(e, this, SCRAP_ARRAY_BOUNDS_EDGE_VTABLE, first, second, heap)
}

// ===========================================================================
// run_008443f0.rs — NiTMapBase constructors
// ===========================================================================

/// `NiTMapBase` fields: `m_uiHashSize` +0x04, `m_ppkHashTable` +0x08, `m_uiCount` +0x0c.
const NI_TMAP_HASH_SIZE: u32 = 0x04;
const NI_TMAP_HASH_TABLE: u32 = 0x08;
const NI_TMAP_COUNT: u32 = 0x0c;
/// The vtable of `NiTMapBase<DFALL<..>,unsigned int,BGSReconstructFormsMap *>` (`0107ec88`).
const FORMS_MAP_BASE_VTABLE: u32 = 0x0107_ec88;
/// The vtable of `NiTMapBase<DFALL<..>,unsigned int,BGSReconstructCellsMap *>` (`0107eca8`).
const CELLS_MAP_BASE_VTABLE: u32 = 0x0107_eca8;

/// An `NiTMapBase` constructor: the vtable, `m_uiHashSize`, a zero count, and a bucket array of
/// `buckets` words from the Ni allocator, filled with zero bytes.
fn construct_map_base(e: &mut Engine, this: Ptr, vtable: u32, buckets: u32) -> Ptr {
    e.mem.set_u32(this.addr(), vtable);
    e.mem.set_u32(this.addr() + NI_TMAP_HASH_SIZE, buckets);
    e.mem.set_u32(this.addr() + NI_TMAP_COUNT, 0);
    let bytes = buckets.wrapping_shl(2);
    let table = typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, bytes)
    )
    .addr();
    e.mem.set_u32(this.addr() + NI_TMAP_HASH_TABLE, table);
    let bytes = e.mem.u32(this.addr() + NI_TMAP_HASH_SIZE).wrapping_shl(2);
    let table = e.mem.u32(this.addr() + NI_TMAP_HASH_TABLE);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(e, word_as(table), 0i32, bytes)
    );
    this
}

// Typed from 00844590
/// Constructs the reconstruct-forms map: vtable, bucket count, zeroed bucket array.
pub fn fn_00844590(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    construct_map_base(e, this, FORMS_MAP_BASE_VTABLE, buckets)
}

// Typed from 00844690
/// Constructs the reconstruct-cells map, same layout as the forms map.
pub fn fn_00844690(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    construct_map_base(e, this, CELLS_MAP_BASE_VTABLE, buckets)
}

// ===========================================================================
// run_008c1d20.rs — item cast-spell on an actor
// ===========================================================================

/// The actor's vtable slot `+0x17c` (ten stack words).
const ACTOR_CAST_SLOT: u32 = 0x17c;
/// The player (`PlayerCharacter*` global, `011dea3c`).
const PLAYER_GLOBAL: u32 = 0x011d_ea3c;
/// `0094c950` (unnamed, engine map unit playercharacter, `thiscall`, one stack word) —
/// not converted.
const PLAYER_NOTIFY: u32 = 0x0094_c950;

// Typed from 008c1d20
/// Casts a spell item through the actor's magic caster when the item is valid.
/// player then `0094c950(player, 0)`.
pub fn fn_008c1d20(e: &mut Engine, this: Ptr, item: u32, word: u32) {
    let actor = this.addr();
    if item == 0 {
        return;
    }
    if !typed_call!(
        crate::magic::FAMILY,
        0x0040_9700,
        crate::magic::enchantment_item::book_flag_1(e, item)
    ) {
        return;
    }
    if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item + 0x74)) == 0 {
        return;
    }
    e.vcall(
        actor,
        ACTOR_CAST_SLOT,
        &args![item, 0u32, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
    );
    let first = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item + 0x74));
    let spell = if first != 0 { first + 0x18 } else { 0 };
    typed_call!(
        crate::magic::FAMILY,
        0x0081_5480,
        crate::magic::magic_caster::magic_caster_cast_spell(
            e,
            word_as(actor + 0x88),
            spell,
            word,
            0u8
        )
    );
    if actor == e.mem.u32(PLAYER_GLOBAL) {
        let player = e.mem.u32(PLAYER_GLOBAL);
        // 0094c950 — not converted.
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0094_c950,
            crate::ai::player_character_p2::fn_0094c950(
                e,
                crate::word_as(player),
                crate::word_as(0u32)
            )
        );
    }
}

// ===========================================================================
// Registration
// ===========================================================================

/// This batch's converted functions, by exe address.
/// NOTE: In the real crate these would be distributed across the appropriate
/// target modules (muzzleflash, patrolpackage, playermover, processarray,
/// pathfinding scrap arrays, NiTMap constructors, actor item cast). They are
/// collected here for review.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        // muzzleflash.rs — MuzzleFlash::UpdateLight
        entry!(0x009b_b8a0, muzzle_flash_update_light(Ptr)),
        // patrolpackage.rs — PatrolActorPackageData
        entry!(
            0x009f_2c30,
            patrol_actor_package_data_handle_deleted_reference(Ptr, u32)
        ),
        entry!(
            0x009f_2ea0,
            patrol_actor_package_data_set_next_reference_for_patrol(Ptr, u32) -> u8
        ),
        entry!(0x009f_33d0, patrol_actor_package_data_save_game(Ptr, u32)),
        entry!(0x009f_34e0, patrol_actor_package_data_load_game(Ptr, u32)),
        // playermover.rs — PlayerMover::Update
        entry!(0x009e_9e50, player_mover_update(Ptr, f32)),
        // processarray.rs — ProcessArray::AddActor
        // run_006f23d0.rs — BSScrapArray constructors
        entry!(0x006f_2510, fn_006f2510(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x006f_2630, fn_006f2630(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x006f_2750, fn_006f2750(Ptr, u32, u32, u32) -> Ptr),
        // run_008443f0.rs — NiTMapBase constructors
        entry!(0x0084_4590, fn_00844590(Ptr, u32) -> Ptr),
        entry!(0x0084_4690, fn_00844690(Ptr, u32) -> Ptr),
        // run_008c1d20.rs — item cast-spell on an actor
        entry!(0x008c_1d20, fn_008c1d20(Ptr, u32, u32)),
    ]
}
