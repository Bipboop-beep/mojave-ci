//! Native implementations for `engine-fallout-unplaced-b` batches `unplaced-b-009` and
//! `unplaced-b-010` (group B2, 62 functions; overridable addresses `00a239e0`, `00a30540`,
//! `00a5b460`, `00a5b630`, `00a5b690` remain translated and are called by address).

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::types::{NiTArray, NiTListItem, NiTPointerList};
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ret};

use crate::ai::combat_decisions::CombatController;
use crate::anim_keys::NiQuaternion;
use crate::culling::layout::NiTransform;
use crate::dispatch::layout::LightLock;
use crate::dispatch::FAMILY;
use crate::nimain::layout::{NiObject, NiPoint3};
use crate::render::texture_palette::{BSEntryMap, BSTexMap};

const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_FREE: u32 = 0x00aa_4060;

const IMPORT_REG_CLOSE_KEY: u32 = 0x00fd_f004;
const IMPORT_REG_QUERY_VALUE_EX: u32 = 0x00fd_f008;
const IMPORT_REG_OPEN_KEY_EX: u32 = 0x00fd_f00c;
const IMPORT_INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
const IMPORT_DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const IMPORT_ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const IMPORT_QUERY_PERFORMANCE_COUNTER: u32 = 0x00fd_f0a0;
const IMPORT_QUERY_PERFORMANCE_FREQUENCY: u32 = 0x00fd_f0a4;
const IMPORT_WRITE_PRIVATE_PROFILE_STRING: u32 = 0x00fd_f0bc;
const IMPORT_LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const IMPORT_GLOBAL_MEMORY_STATUS: u32 = 0x00fd_f144;
const IMPORT_GLOBAL_MEMORY_STATUS_EX: u32 = 0x00fd_f14c;
const IMPORT_GET_PRIVATE_PROFILE_STRING: u32 = 0x00fd_f164;
const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const IMPORT_GET_DOUBLE_CLICK_TIME: u32 = 0x00fd_f2c0;
const IMPORT_SWAP_MOUSE_BUTTON: u32 = 0x00fd_f2c4;
const IMPORT_MESSAGE_BOX_A: u32 = 0x00fd_f2f4;
const IMPORT_GET_ACTIVE_WINDOW: u32 = 0x00fd_f2fc;

#[allow(clippy::cast_possible_truncation)]
#[inline]
fn low_u8(v: u32) -> u8 {
    v as u8
}

#[allow(clippy::cast_possible_truncation)]
#[inline]
fn low_u16(v: u32) -> u16 {
    v as u16
}

#[allow(clippy::cast_possible_truncation)]
#[inline]
fn saturate_counted_size(count: u32, item_size: u32) -> u32 {
    let product = u64::from(count) * u64::from(item_size);
    let total = if product > u64::from(u32::MAX) {
        u32::MAX
    } else {
        product as u32
    };
    total.saturating_add(4)
}

// ---------------------------------------------------------------------------
// Batch unplaced-b-009 (31 functions)
// ---------------------------------------------------------------------------

/// Save/load copy completion callback: marks completion on the singleton, deletes its owned object,
/// and invokes its callback if present.
// Typed from 00852740
pub fn save_load_copy_done(e: &mut Engine, first: u32, second: u32) {
    const SAVE_LOAD_GLOBAL: u32 = 0x011d_e134;
    if e.mem.u32(SAVE_LOAD_GLOBAL) != 0 {
        let object = e.mem.u32(SAVE_LOAD_GLOBAL);
        e.mem.set_u8(object.wrapping_add(0x24), 1);
    }
    let object = e.mem.u32(SAVE_LOAD_GLOBAL);
    if e.mem.u32(object.wrapping_add(0x20)) != 0 {
        let owned = e.mem.u32(object.wrapping_add(0x20));
        if owned != 0 {
            typed_call!(
                crate::save::FAMILY,
                0x0085_0330,
                crate::save::manager_ops::fn_00850330(e, Ptr::new(owned), 1u32)
            );
        }
        let object = e.mem.u32(SAVE_LOAD_GLOBAL);
        e.mem.set_u32(object.wrapping_add(0x20), 0);
    }
    if e.mem.u32(SAVE_LOAD_GLOBAL) != 0 {
        let object = e.mem.u32(SAVE_LOAD_GLOBAL);
        let callback = e.mem.u32(object.wrapping_add(0x28));
        if callback != 0 {
            e.call(callback, &args![first, second]);
        }
    }
}

/// Iterates every entry of an `NiTMap`-shaped map, virtually deletes each non-null value, and
/// empties the map.
// Typed from 008528d0
pub fn map_delete_values_and_empty(e: &mut Engine, this: Ptr) {
    const EMPTY_MAP: u32 = 0x0043_8af0;
    let first = typed_call!(
        crate::scene::FAMILY,
        0x004b_9ba0,
        crate::scene::maths::map_first(e, this)
    );
    e.with_stack(0xc, |e, locals| {
        let position = locals.addr();
        let key = position.wrapping_add(4);
        let value = position.wrapping_add(8);
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            e.mem.set_u32(key, 0);
            e.mem.set_u32(value, 0);
            typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(
                    e,
                    this,
                    Ptr::new(position),
                    Ptr::new(key),
                    Ptr::new(value),
                )
            );
            let object = e.mem.u32(value);
            if object != 0 {
                e.vcall(object, 0, &args![1u32]);
            }
        }
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
}

/// Resizes an `NiTLargeArray` of plain 32-bit elements, trimming excess slots when shrinking and
/// reallocating storage when changing capacity.
// Typed from 00864280
pub fn large_array_set_size(e: &mut Engine, this: Ptr, new_max: u32) {
    let at = this.addr();
    if new_max == e.mem.u32(at.wrapping_add(0x8)) {
        return;
    }
    if new_max < e.mem.u32(at.wrapping_add(0xc)) {
        let mut index = new_max;
        while index < e.mem.u32(at.wrapping_add(0xc)) {
            let base = e.mem.u32(at.wrapping_add(0x4));
            let slot = base.wrapping_add(index.wrapping_mul(4));
            if e.mem.u32(slot) != 0 {
                e.mem.set_u32(slot, 0);
                let present = e.mem.u32(at.wrapping_add(0x10));
                e.mem
                    .set_u32(at.wrapping_add(0x10), present.wrapping_sub(1));
            }
            index = index.wrapping_add(1);
        }
        e.mem.set_u32(at.wrapping_add(0xc), new_max);
    }
    let old = e.mem.u32(at.wrapping_add(0x4));
    e.mem.set_u32(at.wrapping_add(0x8), new_max);
    if new_max == 0 {
        e.mem.set_u32(at.wrapping_add(0x4), 0);
    } else {
        let max = e.mem.u32(at.wrapping_add(0x8));
        let storage = typed_call!(
            crate::forms::FAMILY,
            0x0096_afc0,
            crate::forms::methods::allocate_words(e, max)
        )
        .addr();
        e.mem.set_u32(at.wrapping_add(0x4), storage);
        let mut index = 0u32;
        while index < e.mem.u32(at.wrapping_add(0xc)) {
            let base = e.mem.u32(at.wrapping_add(0x4));
            let value = e.mem.u32(old.wrapping_add(index.wrapping_mul(4)));
            e.mem
                .set_u32(base.wrapping_add(index.wrapping_mul(4)), value);
            index = index.wrapping_add(1);
        }
        let mut index = e.mem.u32(at.wrapping_add(0xc));
        while index < e.mem.u32(at.wrapping_add(0x8)) {
            let base = e.mem.u32(at.wrapping_add(0x4));
            e.mem.set_u32(base.wrapping_add(index.wrapping_mul(4)), 0);
            index = index.wrapping_add(1);
        }
    }
    typed_call!(
        FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, old)
    );
}

/// Forwards directly to vtable slot `+0x218` on `this`, preserving the full register return.
// Typed from 008eea60
pub fn vcall_slot_218(e: &mut Engine, this: Ptr) -> Ret {
    e.vcall(this.addr(), 0x218, &[])
}

fn combat_alloc_object(
    e: &mut Engine,
    size: u32,
    build_procedure: impl FnOnce(&mut Engine, u32) -> u32,
) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, size)
    )
    .addr();
    if block != 0 {
        build_procedure(e, block)
    } else {
        0
    }
}

fn combat_setting_squared(e: &mut Engine) -> f64 {
    const COMBAT_DISTANCE_SETTING: u32 = 0x011c_e820;
    let first = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, COMBAT_DISTANCE_SETTING)
    );
    let second = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, COMBAT_DISTANCE_SETTING)
    );
    x87_mul(x87_load32(e.mem.u32(first)), x87_m32(e.mem.u32(second)))
}

fn combat_finish_update(e: &mut Engine, at: u32) {
    const PATHING_X_ANGLE: u32 = 0x0101_6970;
    for field in [0x88u32, 0x84] {
        if e.mem.u32(at.wrapping_add(field)) != 0 {
            let procedure = e.mem.u32(at.wrapping_add(field));
            e.vcall(procedure, 0x4, &[]);
        }
    }
    let actor = e.mem.u32(at.wrapping_add(0xbc));
    if typed_call!(
        crate::ai::FAMILY,
        0x008b_3bd0,
        crate::ai::actor_update::is_pathing(e, Ptr::new(actor))
    ) {
        let value = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5e00,
            crate::cell_refs::reference_updates::extradataobjects_query(
                e,
                Ptr::new(at.wrapping_add(0xb4)),
            )
        );
        e.mem
            .set_u32(at.wrapping_add(0x148), x87_store32(f64::from(value)));
        let actor = e.mem.u32(at.wrapping_add(0xbc));
        let limit = f32::from_bits(x87_quiet_bits(e.mem.u32(PATHING_X_ANGLE)));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5770,
            crate::cell_refs::methods::x_angle(e, Ptr::new(actor), limit)
        );
    }
    typed_call!(
        crate::ai::FAMILY,
        0x008d_7f40,
        crate::ai::methods::highprocess_update_clock(e, Ptr::new(at.wrapping_add(0xb4)), 1.0f32)
    );
}

/// Periodic combat controller update: initializes once, validates target and timer, picks movement
/// or action procedures for the current combat state, and runs active procedures.
// Typed from 0097e4b0
pub fn combat_controller_update(e: &mut Engine, this: Ptr) {
    const ENCOUNTER_ZONE_SWITCH: u32 = 0x011f_1840;
    const GROUP_TARGET_FOR_ACTOR: u32 = 0x0098_6c60;
    const USE_DISTANCE_FOR_MOVEMENT: u32 = 0x0097_ee90;
    const CHECK_GROUP_MOVEMENT_STATE: u32 = 0x0097_eee0;
    const GET_DISTANCE_SQUARED: u32 = 0x0052_7a40;
    const BUILD_LOCATION_PROCEDURE: u32 = 0x009d_69f0;
    const SET_ACTION_PROCEDURE: u32 = 0x0098_0110;
    const SET_MOVEMENT_PROCEDURE: u32 = 0x0098_01b0;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
    const MOVEMENT_PROCEDURE_DISTANCE: u32 = 0x011a_5654;
    const FLEE_PROCEDURE_DISTANCE: u32 = 0x011a_56b4;

    let at = this.addr();
    if e.mem.u8(at.wrapping_add(0xe4)) == 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0097_d990,
            crate::ai::operations::combatcontroller_invoke_p_combat_state(e, this)
        );
        e.mem.set_u8(at.wrapping_add(0xe4), 1);
    }
    if x87_load32(e.mem.u32(at.wrapping_add(0x148))) < e.mem.f64(ZERO_DOUBLE) {
        typed_call!(
            crate::ai::FAMILY,
            0x008d_7f40,
            crate::ai::methods::highprocess_update_clock(
                e,
                Ptr::new(at.wrapping_add(0xb4)),
                1.0f32,
            )
        );
        e.mem.set_u32(at.wrapping_add(0x148), 0.0f32.to_bits());
        if e.mem.u32(at.wrapping_add(0xc0)) != 0 {
            let setting = typed_call!(
                crate::game_update::FAMILY,
                0x0040_8d60,
                crate::game_update::readers::setting_byte(e, ENCOUNTER_ZONE_SWITCH)
            );
            if e.mem.u8(setting) != 0 {
                let target = e.mem.u32(at.wrapping_add(0xc0));
                let target_zone = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7d90,
                    crate::cell_refs::refr_ownership::cell_encounter_zone(e, target)
                );
                let actor = e.mem.u32(at.wrapping_add(0xbc));
                let actor_zone = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7d90,
                    crate::cell_refs::refr_ownership::cell_encounter_zone(e, actor)
                );
                if target_zone != actor_zone {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0098_0830,
                        crate::ai::combat_decisions::set_combat_target(
                            e,
                            Ptr::<CombatController>::new(at),
                            Ptr::NULL,
                        )
                    );
                }
            }
        }
    }
    if !typed_call!(
        crate::ai::FAMILY,
        0x008d_7f80,
        crate::ai::process_actions::highprocess_test_clock(e, Ptr::new(at.wrapping_add(0xb4)))
    ) {
        return;
    }
    let finish = e.with_stack(0x120, |e, frame| {
        let ebp = frame.addr().wrapping_add(0x120);
        let mut cleared = false;
        if typed_call!(
            crate::ai::FAMILY,
            0x0098_0470,
            crate::ai::operations::combatcontroller_test_p_action_procedure(e, this)
        ) {
            for field in [0x84u32, 0x88] {
                let procedure = e.mem.u32(at.wrapping_add(field));
                if procedure != 0
                    && typed_call!(
                        crate::ai::FAMILY,
                        0x0097_e310,
                        crate::ai::methods::combatcontroller_get_step(e, Ptr::new(procedure))
                    )
                {
                    let procedure = e.mem.u32(at.wrapping_add(field));
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0097_f270,
                        crate::ai::process_actions::update_clock_value(e, this, procedure)
                    );
                }
            }
            typed_call!(
                crate::ai::FAMILY,
                0x0098_0830,
                crate::ai::combat_decisions::set_combat_target(
                    e,
                    Ptr::<CombatController>::new(at),
                    Ptr::NULL,
                )
            );
        } else if typed_call!(
            crate::ai::FAMILY,
            0x0098_04d0,
            crate::ai::methods::combatcontroller_test_p_action_procedure(e, this)
        ) {
            typed_call!(
                crate::ai::FAMILY,
                0x0098_0250,
                crate::ai::operations::combatcontroller_invoke_in_order(e, this)
            );
            e.mem.set_u32(at.wrapping_add(0x144), 0);
            cleared = true;
        }
        if e.mem.u32(at.wrapping_add(0xc0)) == 0 {
            let actor = e.mem.u32(at.wrapping_add(0xbc));
            let group = e.mem.u32(at.wrapping_add(0x80));
            let target = e.call(GROUP_TARGET_FOR_ACTOR, &args![group, actor]).u32();
            typed_call!(
                crate::ai::FAMILY,
                0x0098_0830,
                crate::ai::combat_decisions::set_combat_target(
                    e,
                    Ptr::<CombatController>::new(at),
                    Ptr::new(target),
                )
            );
            typed_call!(
                crate::ai::FAMILY,
                0x0098_0250,
                crate::ai::operations::combatcontroller_invoke_in_order(e, this)
            );
            e.mem.set_u32(at.wrapping_add(0x144), 0);
        }
        if e.mem.u32(at.wrapping_add(0xc0)) == 0 {
            return false;
        }
        let state_object = e.mem.u32(at.wrapping_add(0x9c));
        typed_call!(
            crate::ai::FAMILY,
            0x0099_7cb0,
            crate::ai::components::combatstate_invoke_in_order(e, Ptr::new(state_object))
        );
        let actor_location = ebp.wrapping_sub(0x34);
        let target_location = ebp.wrapping_sub(0x20);
        let actor = e.mem.u32(at.wrapping_add(0xbc));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5650,
            crate::cell_refs::operations::tes_object_refr_get_world_location(
                e,
                Ptr::new(actor),
                Ptr::new(actor_location),
            )
        );
        let target = e.mem.u32(at.wrapping_add(0xc0));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5650,
            crate::cell_refs::operations::tes_object_refr_get_world_location(
                e,
                Ptr::new(target),
                Ptr::new(target_location),
            )
        );
        let state_object = e.mem.u32(at.wrapping_add(0x9c));
        let mut state = if typed_call!(
            crate::ai::FAMILY,
            0x009a_1380,
            crate::ai::combat_behavior::combatstate_test_c_current_confidence(
                e,
                Ptr::new(state_object),
            )
        ) {
            5u32
        } else if e
            .call(USE_DISTANCE_FOR_MOVEMENT, &args![state_object])
            .bool()
        {
            let distance = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0052_7a40,
                crate::forms::forms_016::bgs_world_location_get_distance_squared(
                    e,
                    crate::word_as(actor_location),
                    crate::word_as(target_location)
                )
            ))
            .f64();
            if combat_setting_squared(e) > distance {
                1
            } else {
                2
            }
        } else if !e
            .call(CHECK_GROUP_MOVEMENT_STATE, &args![state_object])
            .bool()
        {
            3
        } else {
            let group = e.mem.u32(at.wrapping_add(0x80));
            if low_u8(typed_call!(
                crate::ai::FAMILY,
                0x0097_ef30,
                crate::ai::methods::get_offset_3(e, Ptr::new(group))
            )) != 0
            {
                4
            } else {
                0
            }
        };
        if state == e.mem.u32(at.wrapping_add(0x144)) {
            return true;
        }
        typed_call!(
            crate::ai::FAMILY,
            0x0098_0250,
            crate::ai::operations::combatcontroller_invoke_in_order(e, this)
        );
        let state_object = e.mem.u32(at.wrapping_add(0x9c));
        let flag_was_set = typed_call!(
            crate::facegen::FAMILY,
            0x0066_2a80,
            crate::facegen::ninode::get_apply_rot_to_parent(e, Ptr::new(state_object))
        ) != 0;
        typed_call!(
            crate::facegen::FAMILY,
            0x0097_ce70,
            crate::facegen::ninode::set_apply_rot_to_parent(e, Ptr::new(state_object), 0u8)
        );
        match state {
            1 => {
                let procedure = combat_alloc_object(e, 0x20, |e, block| {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x009c_bad0,
                        crate::ai::run_009cbad0::construct(e, Ptr::new(block))
                    )
                    .addr()
                });
                e.call(SET_ACTION_PROCEDURE, &args![at, procedure]);
            }
            2 => {
                let location = ebp.wrapping_sub(0x7c);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0097_ee20,
                    crate::ai::methods::bgs_world_location_initialize(e, Ptr::new(location))
                );
                let target = e.mem.u32(at.wrapping_add(0xc0));
                typed_call!(
                    crate::ai::FAMILY,
                    0x0099_7400,
                    crate::ai::combat_behavior::combat_location_set_ref(
                        e,
                        Ptr::new(location),
                        target,
                    )
                );
                let address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, location));
                let state_object = e.mem.u32(at.wrapping_add(0x9c));
                if typed_call!(
                    crate::ai::FAMILY,
                    0x009a_02a0,
                    crate::ai::combat_behavior::combat_state_check_movement(
                        e,
                        Ptr::new(state_object),
                        address,
                        1u8,
                        1u8,
                    )
                ) {
                    let procedure = combat_alloc_object(e, 0x7c, |e, block| {
                        let value = x87_quiet_bits(e.mem.u32(MOVEMENT_PROCEDURE_DISTANCE));
                        engine_core::typed_call!(
                            crate::ai::FAMILY,
                            0x009d_69f0,
                            crate::ai::run_009d69f0::fn_009d69f0(
                                e,
                                crate::word_as(block),
                                crate::word_as(location),
                                crate::word_as(value),
                                crate::word_as(0u32)
                            )
                        )
                        .addr()
                    });
                    e.call(SET_MOVEMENT_PROCEDURE, &args![at, procedure]);
                }
            }
            3 => {
                state = 0;
                let destination = ebp.wrapping_sub(0x9c);
                let candidate = ebp.wrapping_sub(0xac);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0097_ee20,
                    crate::ai::methods::bgs_world_location_initialize(e, Ptr::new(destination))
                );
                typed_call!(
                    crate::forms::FAMILY,
                    0x0097_ede0,
                    crate::forms::actor_forms::bgsworldlocation_initialize_count(
                        e,
                        Ptr::new(candidate),
                    )
                );
                let group = e.mem.u32(at.wrapping_add(0x80));
                let target = e.mem.u32(at.wrapping_add(0xc0));
                if typed_call!(
                    crate::ai::FAMILY,
                    0x0098_90e0,
                    crate::ai::combat_roster::last_detected_location(
                        e,
                        Ptr::new(group),
                        Ptr::new(target),
                        Ptr::new(candidate)
                    )
                ) && {
                    let state_object = e.mem.u32(at.wrapping_add(0x9c));
                    typed_call!(
                        crate::ai::FAMILY,
                        0x009a_02a0,
                        crate::ai::combat_behavior::combat_state_check_movement(
                            e,
                            Ptr::new(state_object),
                            candidate,
                            1u8,
                            1u8,
                        )
                    )
                } {
                    let here = ebp.wrapping_sub(0xbc);
                    let actor = e.mem.u32(at.wrapping_add(0xbc));
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_5650,
                        crate::cell_refs::operations::tes_object_refr_get_world_location(
                            e,
                            Ptr::new(actor),
                            Ptr::new(here),
                        )
                    );
                    let distance = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0052_7a40,
                        crate::forms::forms_016::bgs_world_location_get_distance_squared(
                            e,
                            crate::word_as(here),
                            crate::word_as(candidate)
                        )
                    ))
                    .f64();
                    if distance > e.mem.f64(HUNDRED_DOUBLE) {
                        typed_call!(
                            crate::ai::FAMILY,
                            0x0097_ee60,
                            crate::ai::process_tasks::get_count(
                                e,
                                Ptr::new(destination),
                                Ptr::new(candidate),
                            )
                        );
                        let procedure = combat_alloc_object(e, 0x7c, |e, block| {
                            let value = x87_quiet_bits(e.mem.u32(MOVEMENT_PROCEDURE_DISTANCE));
                            engine_core::typed_call!(
                                crate::ai::FAMILY,
                                0x009d_69f0,
                                crate::ai::run_009d69f0::fn_009d69f0(
                                    e,
                                    crate::word_as(block),
                                    crate::word_as(destination),
                                    crate::word_as(value),
                                    crate::word_as(0xfu32)
                                )
                            )
                            .addr()
                        });
                        e.call(SET_MOVEMENT_PROCEDURE, &args![at, procedure]);
                        state = 3;
                    }
                }
            }
            4 => {
                let procedure = combat_alloc_object(e, 0x40, |e, block| {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x009d_8b60,
                        crate::ai::lifecycle::combat_procedure_search_construct(e, Ptr::new(block))
                    )
                    .addr()
                });
                e.call(SET_MOVEMENT_PROCEDURE, &args![at, procedure]);
            }
            5 => {
                let state_object = e.mem.u32(at.wrapping_add(0x9c));
                if cleared && flag_was_set {
                    typed_call!(
                        crate::facegen::FAMILY,
                        0x0097_ce70,
                        crate::facegen::ninode::set_apply_rot_to_parent(
                            e,
                            Ptr::new(state_object),
                            2u8,
                        )
                    );
                } else {
                    let distance = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0052_7a40,
                        crate::forms::forms_016::bgs_world_location_get_distance_squared(
                            e,
                            crate::word_as(actor_location),
                            crate::word_as(target_location)
                        )
                    ))
                    .f64();
                    if combat_setting_squared(e) > distance {
                        let state_object = e.mem.u32(at.wrapping_add(0x9c));
                        typed_call!(
                            crate::facegen::FAMILY,
                            0x0097_ce70,
                            crate::facegen::ninode::set_apply_rot_to_parent(
                                e,
                                Ptr::new(state_object),
                                1u8,
                            )
                        );
                        let location = ebp.wrapping_sub(0x58);
                        typed_call!(
                            crate::ai::FAMILY,
                            0x0097_ee20,
                            crate::ai::methods::bgs_world_location_initialize(
                                e,
                                Ptr::new(location),
                            )
                        );
                        let state_object = e.mem.u32(at.wrapping_add(0x9c));
                        if typed_call!(
                            crate::ai::FAMILY,
                            0x0099_ebe0,
                            crate::ai::combat_coordination::combat_state_find_best_flee_location(
                                e,
                                Ptr::new(state_object),
                                0u32,
                                Ptr::new(location),
                                0xcu32
                            )
                        ) {
                            let procedure = if typed_call!(
                                crate::ai::FAMILY,
                                0x0097_be60,
                                crate::ai::methods::combatactions_get_offset(
                                    e,
                                    Ptr::new(location),
                                    1u32,
                                )
                            ) {
                                combat_alloc_object(e, 0x18, |e, block| {
                                    typed_call!(
                                        crate::ai::FAMILY,
                                        0x009d_5ad0,
                                        crate::ai::lifecycle::construct_6(
                                            e,
                                            Ptr::new(block),
                                            0xcu32,
                                        )
                                    )
                                    .addr()
                                })
                            } else {
                                combat_alloc_object(e, 0x7c, |e, block| {
                                    let value = x87_quiet_bits(e.mem.u32(FLEE_PROCEDURE_DISTANCE));
                                    engine_core::typed_call!(
                                        crate::ai::FAMILY,
                                        0x009d_69f0,
                                        crate::ai::run_009d69f0::fn_009d69f0(
                                            e,
                                            crate::word_as(block),
                                            crate::word_as(location),
                                            crate::word_as(value),
                                            crate::word_as(0xcu32)
                                        )
                                    )
                                    .addr()
                                })
                            };
                            e.call(SET_MOVEMENT_PROCEDURE, &args![at, procedure]);
                        }
                    } else {
                        let state_object = e.mem.u32(at.wrapping_add(0x9c));
                        typed_call!(
                            crate::facegen::FAMILY,
                            0x0097_ce70,
                            crate::facegen::ninode::set_apply_rot_to_parent(
                                e,
                                Ptr::new(state_object),
                                2u8,
                            )
                        );
                    }
                }
            }
            _ => {}
        }
        e.mem.set_u32(at.wrapping_add(0x144), state);
        true
    });
    if finish {
        combat_finish_update(e, at);
    }
}

/// Constructs a stack `BGSWorldLocation` from `(point, space)` and runs
/// `CombatState::CheckMovement` on it.
// Typed from 009a0260
pub fn combat_state_check_movement_point(
    e: &mut Engine,
    this: Ptr,
    point: Ptr,
    space: u32,
    first: u8,
    second: u8,
) -> Ret {
    e.with_stack(0x10, |e, location| {
        let made = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_a3c0,
            crate::cell_refs::reference_updates::bgs_world_location_bgs_world_location(
                e, location, point, space,
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x009a_02a0,
            crate::ai::combat_behavior::combat_state_check_movement(
                e,
                this,
                crate::word_as(made),
                first,
                second,
            ); registers this, made, first, second
        )
    })
}

/// Assigns `value` to the smart pointer field at `this + 0xb0`.
// Typed from 009d9ec0
pub fn assign_pointer_b0(e: &mut Engine, this: Ptr, value: Ptr) -> Ret {
    let field = Ptr::new(this.addr().wrapping_add(0xb0));
    typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(e, field, value); registers field, value
    )
}

/// Removes the `NiTPointerList` node at `*position`, advancing `*position` and returning the
/// removed element.
// Typed from 00a11e10
pub fn pointer_list_remove_pos(e: &mut Engine, this: Ptr<NiTPointerList>, position: Ptr) -> u32 {
    let node = e.mem.u32(position.addr());
    if node == e.get(this, NiTPointerList::m_pkHead) {
        let next = e.get(Ptr::<NiTListItem>::new(node), NiTListItem::m_pkNext);
        e.mem.set_u32(position.addr(), next);
        return typed_call!(
            FAMILY,
            0x00a1_c080,
            crate::dispatch::templates::pop_text_head(e, Ptr::new(this.addr()))
        );
    }
    if node == e.get(this, NiTPointerList::m_pkTail) {
        e.mem.set_u32(position.addr(), 0);
        return typed_call!(FAMILY, 0x00a1_1fa0, pointer_list_remove_tail(e, this));
    }
    let node_ptr = Ptr::<NiTListItem>::new(node);
    let previous = e.get(node_ptr, NiTListItem::m_pkPrev);
    let next = e.get(node_ptr, NiTListItem::m_pkNext);
    e.mem.set_u32(position.addr(), next);
    if previous != 0 {
        e.set(
            Ptr::<NiTListItem>::new(previous),
            NiTListItem::m_pkNext,
            next,
        );
    }
    if next != 0 {
        e.set(
            Ptr::<NiTListItem>::new(next),
            NiTListItem::m_pkPrev,
            previous,
        );
    }
    let element = e.get(node_ptr, NiTListItem::m_element);
    e.set(node_ptr, NiTListItem::m_element, 0);
    e.call(MEMORY_FREE, &args![MEMORY_MANAGER, node]);
    let count = e.get(this, NiTPointerList::m_uiCount).wrapping_sub(1);
    e.set(this, NiTPointerList::m_uiCount, count);
    element
}

/// Removes the tail node of an `NiTPointerList`, freeing it and returning its element.
// Typed from 00a11fa0
pub fn pointer_list_remove_tail(e: &mut Engine, this: Ptr<NiTPointerList>) -> u32 {
    let tail = e.get(this, NiTPointerList::m_pkTail);
    let tail_ptr = Ptr::<NiTListItem>::new(tail);
    let previous = e.get(tail_ptr, NiTListItem::m_pkPrev);
    e.set(this, NiTPointerList::m_pkTail, previous);
    let new_tail = e.get(this, NiTPointerList::m_pkTail);
    if new_tail != 0 {
        e.set(Ptr::<NiTListItem>::new(new_tail), NiTListItem::m_pkNext, 0);
    } else {
        e.set(this, NiTPointerList::m_pkHead, 0);
    }
    let element = e.get(tail_ptr, NiTListItem::m_element);
    e.set(tail_ptr, NiTListItem::m_element, 0);
    e.call(MEMORY_FREE, &args![MEMORY_MANAGER, tail]);
    let count = e.get(this, NiTPointerList::m_uiCount).wrapping_sub(1);
    e.set(this, NiTPointerList::m_uiCount, count);
    element
}

fn controls_build_preferences_path(e: &mut Engine, path: u32) {
    const PREFERENCES_FOLDER: u32 = 0x0120_2fa0;
    const PREFERENCES_FILE_NAME: u32 = 0x011a_2ff8;
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_65a6,
        crate::crt::string_b::strcpy_s(e, Ptr::new(path), 0x104u32, Ptr::new(PREFERENCES_FOLDER))
    );
    let file_name = e.mem.u32(PREFERENCES_FILE_NAME);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_6bd2,
        crate::crt::string::strcat_s(e, path, 0x104u32, file_name)
    );
}

/// Initializes the DirectInput controls manager: creates devices, queries mouse registry settings,
/// allocates helper sub-objects, and applies default control bindings.
// Typed from 00a22660
pub fn controls_construct(e: &mut Engine, this: u32, instance: u32) -> u32 {
    const DIRECT_INPUT_INTERFACE_ID: u32 = 0x0110_0ed4;
    const FIRST_DEVICE_GUID: u32 = 0x0110_0f84;
    const FIRST_DEVICE_FORMAT: u32 = 0x0110_0cb4;
    const SECOND_DEVICE_GUID: u32 = 0x0110_0f74;
    const SECOND_DEVICE_FORMAT: u32 = 0x0110_0aac;
    const USE_JOYSTICK: u32 = 0x011f_35d0;
    const BACKGROUND_KEYBOARD: u32 = 0x011f_35dc;
    const BACKGROUND_MOUSE: u32 = 0x011f_35e8;
    const HKEY_CURRENT_USER: u32 = 0x8000_0001;
    const KEY_ALL_ACCESS: u32 = 0x000f_003f;
    const MOUSE_KEY_NAME: u32 = 0x0109_5880;
    const MOUSE_SENSITIVITY_NAME: u32 = 0x0109_586c;

    e.with_stack(0x44, |e, frame| {
        let local = |k: u32| frame.addr().wrapping_add(0x44).wrapping_sub(k);
        e.mem.set_u32(this.wrapping_add(0x18f4), 0);
        e.mem.set_u32(this.wrapping_add(4), 0);
        e.mem.set_u16(this.wrapping_add(0x1b92), 0);
        typed_call!(
            FAMILY,
            0x00ee_7f10,
            crate::dispatch::forward::forward_75(
                e,
                instance,
                0x800u32,
                DIRECT_INPUT_INTERFACE_ID,
                Ptr::new(this.wrapping_add(8)),
                0u32,
            )
        );
        if e.mem.u8(USE_JOYSTICK + 4) == 1 {
            typed_call!(
                FAMILY,
                0x00a2_52d0,
                controls_set_joysticks_enabled(e, Ptr::new(this), 1u8)
            );
        }
        e.mem.set_u32(this.wrapping_add(0x2c), 0);
        let direct_input = e.mem.u32(this.wrapping_add(8));
        let result = e
            .vcall(direct_input, 0xc, &[FIRST_DEVICE_GUID, local(0x14), 0])
            .u32();
        e.mem.set_u32(local(0x18), result);
        if e.mem.u32(local(0x18)) == 0 {
            let flags = e.mem.u32(this.wrapping_add(4));
            e.mem.set_u32(this.wrapping_add(4), flags | 4);
            let device = e.mem.u32(local(0x14));
            e.mem.set_u32(this.wrapping_add(0x2c), device);
            let level = if e.mem.u8(BACKGROUND_KEYBOARD + 4) == 1 {
                0x16u32
            } else {
                0x15u32
            };
            let window = e.call(IMPORT_GET_ACTIVE_WINDOW, &[]).u32();
            let device = e.mem.u32(this.wrapping_add(0x2c));
            e.vcall(device, 0x34, &[window, level]);
            let device = e.mem.u32(this.wrapping_add(0x2c));
            e.vcall(device, 0x2c, &[FIRST_DEVICE_FORMAT]);
            e.mem.set_u32(local(0x2c), 0x14);
            e.mem.set_u32(local(0x28), 0x10);
            e.mem.set_u32(local(0x20), 0);
            e.mem.set_u32(local(0x24), 0);
            e.mem.set_u32(local(0x1c), 0x20);
            let device = e.mem.u32(this.wrapping_add(0x2c));
            e.vcall(device, 0x18, &[1, local(0x2c)]);
        }
        e.mem.set_u32(this.wrapping_add(0x30), 0);
        e.mem.set_u8(this.wrapping_add(0x1b50), 6);
        e.mem.set_u32(local(0x10), 0);
        let opened = e
            .call(
                IMPORT_REG_OPEN_KEY_EX,
                &[
                    HKEY_CURRENT_USER,
                    MOUSE_KEY_NAME,
                    0,
                    KEY_ALL_ACCESS,
                    local(0x10),
                ],
            )
            .u32();
        if opened == 0 {
            e.mem.set_u32(local(0x30), 10);
            let key = e.mem.u32(local(0x10));
            let queried = e
                .call(
                    IMPORT_REG_QUERY_VALUE_EX,
                    &[
                        key,
                        MOUSE_SENSITIVITY_NAME,
                        0,
                        local(0x34),
                        local(0x44),
                        local(0x30),
                    ],
                )
                .u32();
            if queried == 0 {
                let value = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_a6d3,
                    crate::crt::str2::atol(e, Ptr::new(local(0x44)))
                );
                e.mem
                    .set_u8(this.wrapping_add(0x1b50), low_u8(value as u32));
            }
            let key = e.mem.u32(local(0x10));
            e.call(IMPORT_REG_CLOSE_KEY, &[key]);
        }
        let swapped = e.call(IMPORT_SWAP_MOUSE_BUTTON, &[0]).u32();
        e.mem.set_u32(this.wrapping_add(0x1b4c), swapped);
        let swapped = e.mem.u32(this.wrapping_add(0x1b4c));
        e.call(IMPORT_SWAP_MOUSE_BUTTON, &[swapped]);
        let double_click = e.call(IMPORT_GET_DOUBLE_CLICK_TIME, &[]).u32();
        e.mem.set_u32(this.wrapping_add(0x1b54), double_click);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, this.wrapping_add(0x1b60), 0u32, 0x20u32)
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, this.wrapping_add(0x1af8), 0u32, 0x2cu32)
        );
        e.mem.set_u32(this.wrapping_add(0x1af8), 0x2c);
        if e.mem.u8(BACKGROUND_MOUSE + 4) == 1 {
            let flags = e.mem.u32(this.wrapping_add(4));
            e.mem.set_u32(this.wrapping_add(4), flags | 8);
        }
        let direct_input = e.mem.u32(this.wrapping_add(8));
        let result = e
            .vcall(direct_input, 0xc, &[SECOND_DEVICE_GUID, local(0x14), 0])
            .u32();
        e.mem.set_u32(local(0x18), result);
        if e.mem.u32(local(0x18)) == 0 {
            let flags = e.mem.u32(this.wrapping_add(4));
            e.mem.set_u32(this.wrapping_add(4), flags | 2);
            let device = e.mem.u32(local(0x14));
            e.mem.set_u32(this.wrapping_add(0x30), device);
            let device = e.mem.u32(this.wrapping_add(0x30));
            e.vcall(device, 0xc, &[this.wrapping_add(0x1af8)]);
            let level = if e.mem.u32(this.wrapping_add(4)) & 8 != 0 {
                6u32
            } else {
                5u32
            };
            let window = e.call(IMPORT_GET_ACTIVE_WINDOW, &[]).u32();
            let device = e.mem.u32(this.wrapping_add(0x30));
            let result = e.vcall(device, 0x34, &[window, level]).u32();
            e.mem.set_u32(local(0x18), result);
            if matches!(
                e.mem.u32(local(0x18)),
                0x8007_0006 | 0x8007_0015 | 0x8007_0057
            ) {
                e.mem.set_u32(local(0x18), 1);
            }
            let device = e.mem.u32(this.wrapping_add(0x30));
            e.vcall(device, 0x2c, &[SECOND_DEVICE_FORMAT]);
        }
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, this.wrapping_add(0x34), 0u32, 0x500u32)
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, this.wrapping_add(0x18f8), 0u32, 0x200u32)
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, this.wrapping_add(0x1b24), 0u32, 0x28u32)
        );
        e.mem.set_u8(this.wrapping_add(0x1b90), 0);
        e.mem.set_u8(this.wrapping_add(0x1b91), 0);
        let block = e.call(MEMORY_ALLOCATE, &[MEMORY_MANAGER, 0x40]).u32();
        let object = if block != 0 {
            typed_call!(
                FAMILY,
                0x00a2_62d0,
                crate::dispatch::lifecycle::construct_6(e, block, 0u32)
            )
        } else {
            0
        };
        e.mem.set_u32(this.wrapping_add(0x1b80), object);
        let block = e.call(MEMORY_ALLOCATE, &[MEMORY_MANAGER, 0x24]).u32();
        let cleared = if block != 0 {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_61c0,
                crate::crt::mem::memset(e, block, 0u32, 0x24u32)
            );
            block
        } else {
            0
        };
        e.mem.set_u32(this.wrapping_add(0x1b84), cleared);
        let block = e.mem.u32(this.wrapping_add(0x1b84));
        e.mem.set_u32(block.wrapping_add(8), 0);
        let block = e.mem.u32(this.wrapping_add(0x1b84));
        e.mem.set_u32(block, 0);
        let block = e.mem.u32(this.wrapping_add(0x1b84));
        e.mem.set_u32(block.wrapping_add(4), 2);
        let block = e.mem.u32(this.wrapping_add(0x1b84));
        e.mem.set_u32(block.wrapping_add(0x14), 0);
        let block = e.mem.u32(this.wrapping_add(0x1b84));
        e.mem.set_u32(block.wrapping_add(0x1c), 0);
        let block = e.mem.u32(this.wrapping_add(0x1b84));
        let object = e.mem.u32(this.wrapping_add(0x1b80));
        typed_call!(
            FAMILY,
            0x00a2_6310,
            super::unplaced_b_g1::input_rumble::rumble_attach_channel(e, object, 1u32, block)
        );
        let block = e.mem.u32(this.wrapping_add(0x1b84));
        let object = e.mem.u32(this.wrapping_add(0x1b80));
        typed_call!(
            FAMILY,
            0x00a2_6310,
            super::unplaced_b_g1::input_rumble::rumble_attach_channel(e, object, 0u32, block)
        );
        e.mem.set_u8(this.wrapping_add(0x1b88), 1);
        typed_call!(
            FAMILY,
            0x00a2_4b70,
            controls_reset_bindings(e, Ptr::new(this), 4i32)
        );
        e.mem.set_u8(this, 0);
        this
    })
}

/// Resolves and caches the interface language index (0..=4, or -1 if unmatched) from the language
/// INI setting.
// Typed from 00a22cb0
pub fn interface_language_index(e: &mut Engine) -> i32 {
    const LANGUAGE_INDEX: u32 = 0x011a_7ed0;
    const LANGUAGE_SETTING: u32 = 0x011c_3cb4;
    const LANGUAGES: [(u32, u32, u32); 5] = [
        (0x0101_8348, 7, 0),
        (0x0101_fd00, 6, 2),
        (0x0101_fcf0, 7, 4),
        (0x0101_fd08, 6, 1),
        (0x0101_fcf8, 7, 3),
    ];
    if e.mem.u32(LANGUAGE_INDEX) == u32::MAX {
        for (name, length, index) in LANGUAGES {
            let value = e.mem.u32(LANGUAGE_SETTING + 4);
            if typed_call!(
                crate::crt::FAMILY,
                0x00ec_7ec0,
                crate::crt::string::strnicmp(e, value, name, length)
            ) == 0
            {
                e.mem.set_u32(LANGUAGE_INDEX, index);
                break;
            }
        }
    }
    e.mem.u32(LANGUAGE_INDEX) as i32
}

/// Writes all 28 packed control bindings as `%08X` entries into the `Controls` INI section.
// Typed from 00a22e10
pub fn controls_save_bindings(e: &mut Engine, this: u32) {
    const CONTROLS_SECTION: u32 = 0x0105_e724;
    const CONTROL_NAMES: u32 = 0x011a_7e60;
    const BINDING_FORMAT: u32 = 0x0109_5894;
    e.with_stack(0x160, |e, frame| {
        let local = |k: u32| frame.addr().wrapping_add(0x160).wrapping_sub(k);
        let path = local(0x110);
        let text = local(0x158);
        controls_build_preferences_path(e, path);
        for index in 0..0x1cu32 {
            let binding = typed_call!(
                FAMILY,
                0x00a2_4f10,
                crate::dispatch::components::get_gamepad_bindings(e, Ptr::new(this), index as i32)
            );
            typed_call!(
                crate::crt::FAMILY, 0x0040_6d00,
                crate::crt::game_wrappers::sprintf_s(e, &args![text, 0x40u32, BINDING_FORMAT, binding]);
                words text, 0x40u32, BINDING_FORMAT, binding
            );
            let name = e.mem.u32(CONTROL_NAMES.wrapping_add(index.wrapping_mul(4)));
            e.call(
                IMPORT_WRITE_PRIVATE_PROFILE_STRING,
                &[CONTROLS_SECTION, name, text, path],
            );
        }
    });
}

/// Reads all 28 hex control bindings from the `Controls` INI section and unpacks each present
/// entry.
// Typed from 00a22ef0
pub fn controls_load_bindings(e: &mut Engine, this: u32) {
    const CONTROLS_SECTION: u32 = 0x0105_e724;
    const CONTROL_NAMES: u32 = 0x011a_7e60;
    e.with_stack(0x168, |e, frame| {
        let local = |k: u32| frame.addr().wrapping_add(0x168).wrapping_sub(k);
        let path = local(0x110);
        let value = local(0x158);
        let end = local(0x160);
        controls_build_preferences_path(e, path);
        for index in 0..0x1cu32 {
            let name = e.mem.u32(CONTROL_NAMES.wrapping_add(index.wrapping_mul(4)));
            let read = e
                .call(
                    IMPORT_GET_PRIVATE_PROFILE_STRING,
                    &[CONTROLS_SECTION, name, 0, value, 0x40, path],
                )
                .u32();
            if read != 0 {
                e.mem.set_u32(end, 0);
                let binding = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_8d08,
                    crate::crt::text::strtol(e, value, end, 0x10i32)
                ) as u32;
                typed_call!(
                    FAMILY,
                    0x00a2_4f60,
                    crate::dispatch::components::initialize_shift(
                        e,
                        Ptr::new(this),
                        index as i32,
                        binding,
                    )
                );
            }
        }
    });
}

/// Returns bit `selector - 1` (for selectors 1..=6) of joystick `index`'s object mask word.
// Typed from 00a232d0
pub fn joystick_object_mask_bit(e: &mut Engine, this: Ptr, index: i32, selector: u32) -> u32 {
    let word = this
        .addr()
        .wrapping_add((index as u32).wrapping_mul(8))
        .wrapping_add(0x18b4);
    match selector.wrapping_sub(1) {
        case @ 0..=5 => e.mem.u32(word) & (1u32 << case),
        _ => 0,
    }
}

/// Returns bit `bit & 0x1f` of joystick `index`'s secondary object mask word.
// Typed from 00a23490
pub fn joystick_axis_mask_bit(e: &mut Engine, this: Ptr, index: i32, bit: u32) -> u32 {
    let word = this
        .addr()
        .wrapping_add((index as u32).wrapping_mul(8))
        .wrapping_add(0x18b8);
    (1u32 << (bit & 0x1f)) & e.mem.u32(word)
}

/// Converts a joystick POV word into a hat key code (`-1` when centred / `0xffff` low half).
// Typed from 00a235f0
pub fn joystick_bound_hat_key(e: &mut Engine, this: Ptr, joystick: i32, slot: i32) -> i32 {
    let entry = this
        .addr()
        .wrapping_add((joystick as u32).wrapping_mul(0xa0))
        .wrapping_add(0x34);
    let value = e.mem.u32(
        entry
            .wrapping_add((slot as u32).wrapping_mul(4))
            .wrapping_add(0x20),
    );
    if value & 0xffff == 0xffff {
        return -1;
    }
    (value as i32).wrapping_div(0x1194).wrapping_add(0x20)
}

/// Sets DirectInput axis range property `4` (`DIPROPRANGE`) on the specified joystick device.
// Typed from 00a236f0
pub fn joystick_set_range(
    e: &mut Engine,
    this: Ptr,
    joystick: i32,
    minimum: u32,
    maximum: u32,
) -> u32 {
    let device = e.mem.u32(
        this.addr()
            .wrapping_add((joystick as u32).wrapping_mul(4))
            .wrapping_add(0xc),
    );
    e.with_stack(0x18, |e, block| {
        let b = block.addr();
        e.mem.set_u32(b, 0x18);
        e.mem.set_u32(b.wrapping_add(4), 0x10);
        e.mem.set_u32(b.wrapping_add(0xc), 0);
        e.mem.set_u32(b.wrapping_add(8), 0);
        e.mem.set_u32(b.wrapping_add(0x10), minimum);
        e.mem.set_u32(b.wrapping_add(0x14), maximum);
        e.vcall(device, 0x18, &args![4u32, block]).u32()
    })
}

/// Polls one buffered keyboard event from DirectInput: writes the key code to `out` and returns 1
/// for key-down, 2 for key-up, or 0 on empty/error.
// Typed from 00a23820
pub fn controls_read_keyboard_event(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    let keyboard = e.mem.u32(this.addr().wrapping_add(0x2c));
    if keyboard == 0 {
        return 0;
    }
    e.with_stack(0x18, |e, block| {
        let count = block.addr().wrapping_add(0x14);
        e.mem.set_u32(count, 1);
        let result = e
            .vcall(keyboard, 0x28, &args![0x14u32, block, count, 0u32])
            .u32();
        if result == 0 && e.mem.u32(count) != 0 {
            let key = e.mem.u32(block.addr());
            let flags = e.mem.u32(block.addr().wrapping_add(4));
            e.mem.set_u32(out.addr(), key);
            2 - u32::from(flags & 0x80 != 0)
        } else {
            0
        }
    })
}

/// Looks up a scan-code byte in the language-specific 256-byte translation tables.
// Typed from 00a238a0
pub fn controls_translate_key_code(e: &mut Engine, _this: u32, index: i32, variant: i32) -> u32 {
    const TABLE_DEFAULT: [u32; 2] = [0x011a_7440, 0x011a_7540];
    const TABLE_LANG_1: [u32; 2] = [0x011a_7640, 0x011a_7740];
    const TABLE_LANG_2: [u32; 2] = [0x011a_7840, 0x011a_7940];
    const TABLE_LANG_3: [u32; 2] = [0x011a_7a40, 0x011a_7b40];
    const TABLE_LANG_4: [u32; 2] = [0x011a_7c40, 0x011a_7d40];
    if !(0..=0xff).contains(&index) {
        return u32::MAX;
    }
    if variant == 0xff {
        return u32::from(e.mem.u8(TABLE_DEFAULT[1].wrapping_add(index as u32)));
    }
    let pair = match typed_call!(FAMILY, 0x00a2_2cb0, interface_language_index(e)) {
        1 => TABLE_LANG_1,
        2 => TABLE_LANG_2,
        3 => TABLE_LANG_3,
        4 => TABLE_LANG_4,
        _ => TABLE_DEFAULT,
    };
    let table = if variant == 0 { pair[0] } else { pair[1] };
    u32::from(e.mem.u8(table.wrapping_add(index as u32)))
}

/// Releases and recreates the DirectInput mouse device with exclusive or non-exclusive cooperative
/// level, updating flag bit 3.
// Typed from 00a23c00
pub fn controls_recreate_mouse(e: &mut Engine, this: Ptr, exclusive: u8) {
    const MOUSE_GUID: u32 = 0x0110_0f74;
    const MOUSE_DATA_FORMAT: u32 = 0x0110_0aac;
    let at = this.addr();
    let old = e.mem.u32(at.wrapping_add(0x30));
    if old == 0 {
        return;
    }
    e.vcall(old, 0x20, &args![]);
    let old = e.mem.u32(at.wrapping_add(0x30));
    e.vcall(old, 0x08, &args![]);
    let interface = e.mem.u32(at.wrapping_add(0x08));
    let (result, created) = e.with_stack(4, |e, out| {
        let result = e.vcall(interface, 0xc, &args![MOUSE_GUID, out, 0u32]).u32();
        (result, e.mem.u32(out.addr()))
    });
    if result != 0 {
        return;
    }
    e.mem.set_u32(at.wrapping_add(0x30), created);
    let window = e.call(IMPORT_GET_ACTIVE_WINDOW, &args![]).u32();
    let device = e.mem.u32(at.wrapping_add(0x30));
    if exclusive != 0 {
        e.vcall(device, 0x34, &args![window, 6u32]);
        let flags = e.mem.u32(at.wrapping_add(0x04));
        e.mem.set_u32(at.wrapping_add(0x04), flags | 8);
    } else {
        e.vcall(device, 0x34, &args![window, 5u32]);
        let flags = e.mem.u32(at.wrapping_add(0x04));
        e.mem.set_u32(at.wrapping_add(0x04), flags & !8);
    }
    let device = e.mem.u32(at.wrapping_add(0x30));
    e.vcall(device, 0x2c, &args![MOUSE_DATA_FORMAT]);
}

/// DirectInput device-enumeration callback for joysticks/gamepads (device types `0x14`/`0x15`).
// Typed from 00a24830
pub fn controls_enum_joystick_callback(e: &mut Engine, info: Ptr, this: Ptr) -> u32 {
    const JOYSTICK_INSTANCES: u32 = 0x534;
    const JOYSTICK_INSTANCE_SIZE: u32 = 0x244;
    const JOYSTICK_DATA_FORMAT: u32 = 0x0110_0ebc;
    const JOYSTICK_CAPABILITIES: u32 = 0x1754;
    const JOYSTICK_OBJECT_MASKS: u32 = 0x18b4;
    const JOYSTICK_DEVICES: u32 = 0x0c;
    const OBJECT_CALLBACK: u32 = 0x00a2_4a30;
    const JOYSTICK_DEAD_ZONE: u32 = 0x0101_e2bc;

    let device_type = e.mem.u32(info.addr().wrapping_add(0x24)) & 0xff;
    if device_type != 0x14 && device_type != 0x15 {
        return 1;
    }
    let at = this.addr();
    let slot = e.mem.u32(at.wrapping_add(0x18f4));
    let instance = at
        .wrapping_add(JOYSTICK_INSTANCES)
        .wrapping_add(slot.wrapping_mul(JOYSTICK_INSTANCE_SIZE));
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, instance, info.addr(), JOYSTICK_INSTANCE_SIZE)
    );
    let interface = e.mem.u32(at.wrapping_add(0x08));
    let device = e.with_stack(4, |e, out| {
        e.vcall(
            interface,
            0xc,
            &args![info.addr().wrapping_add(4), out, 0u32],
        );
        e.mem.u32(out.addr())
    });
    let window = e.call(IMPORT_GET_ACTIVE_WINDOW, &args![]).u32();
    e.vcall(device, 0x34, &args![window, 6u32]);
    e.vcall(device, 0x2c, &args![JOYSTICK_DATA_FORMAT]);
    let slot = e.mem.u32(at.wrapping_add(0x18f4));
    let capabilities = at
        .wrapping_add(JOYSTICK_CAPABILITIES)
        .wrapping_add(slot.wrapping_mul(0x2c));
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, capabilities, 0u32, 0x2cu32)
    );
    let slot = e.mem.u32(at.wrapping_add(0x18f4));
    let capabilities = at
        .wrapping_add(JOYSTICK_CAPABILITIES)
        .wrapping_add(slot.wrapping_mul(0x2c));
    e.mem.set_u32(capabilities, 0x2c);
    let slot = e.mem.u32(at.wrapping_add(0x18f4));
    let capabilities = at
        .wrapping_add(JOYSTICK_CAPABILITIES)
        .wrapping_add(slot.wrapping_mul(0x2c));
    e.vcall(device, 0xc, &args![capabilities]);
    let slot = e.mem.u32(at.wrapping_add(0x18f4));
    let masks = at
        .wrapping_add(JOYSTICK_OBJECT_MASKS)
        .wrapping_add(slot.wrapping_mul(8));
    e.mem.set_u32(masks, 0);
    let slot = e.mem.u32(at.wrapping_add(0x18f4));
    let masks = at
        .wrapping_add(JOYSTICK_OBJECT_MASKS)
        .wrapping_add(slot.wrapping_mul(8));
    e.mem.set_u32(masks.wrapping_add(4), 0);
    let slot = e.mem.u32(at.wrapping_add(0x18f4));
    let masks = at
        .wrapping_add(JOYSTICK_OBJECT_MASKS)
        .wrapping_add(slot.wrapping_mul(8));
    e.vcall(device, 0x10, &args![OBJECT_CALLBACK, masks, 0u32]);
    let slot = e.mem.u32(at.wrapping_add(0x18f4));
    e.mem.set_u32(
        at.wrapping_add(JOYSTICK_DEVICES)
            .wrapping_add(slot.wrapping_mul(4)),
        device,
    );
    let slot = e.mem.u32(at.wrapping_add(0x18f4)) as i32;
    typed_call!(
        FAMILY,
        0x00a2_36f0,
        joystick_set_range(e, this, slot, -100i32 as u32, 100u32)
    );
    let dead_zone = x87_quiet(f32::from_bits(e.mem.u32(JOYSTICK_DEAD_ZONE)));
    let slot = e.mem.u32(at.wrapping_add(0x18f4)) as i32;
    typed_call!(
        FAMILY,
        0x00a2_3750,
        crate::dispatch::runtime_objects::update_ftol(e, this, slot, dead_zone)
    );
    let count = (e.mem.u32(at.wrapping_add(0x18f4)) as i32).wrapping_add(1);
    e.mem.set_u32(at.wrapping_add(0x18f4), count as u32);
    u32::from(e.mem.u32(at.wrapping_add(0x18f4)) != 8)
}

/// DirectInput device-object enumeration callback: records axis/button capability mask bits.
// Typed from 00a24a30
pub fn controls_enum_object_callback(e: &mut Engine, object: Ptr, masks: Ptr) -> u32 {
    const OBJECT_GUIDS: [u32; 6] = [
        0x0110_0ee4,
        0x0110_0ef4,
        0x0110_0f04,
        0x0110_0f14,
        0x0110_0f24,
        0x0110_0f34,
    ];
    for (bit, guid) in OBJECT_GUIDS.iter().enumerate() {
        let same = typed_call!(
            crate::crt::FAMILY,
            0x00ec_4835,
            crate::crt::mem::memcmp(e, object.addr().wrapping_add(4), *guid, 0x10u32)
        ) == 0;
        if same {
            let word = e.mem.u32(masks.addr());
            e.mem.set_u32(masks.addr(), word | (1u32 << bit));
        }
    }
    let type_word = e.mem.u32(object.addr().wrapping_add(0x18));
    if type_word & 0xff & 0xc != 0 {
        let word = e.mem.u32(masks.addr().wrapping_add(4));
        e.mem.set_u32(
            masks.addr().wrapping_add(4),
            (1u32 << ((type_word >> 8) & 0x1f)) | word,
        );
    }
    1
}

#[inline]
fn controls_binding_addr(this: Ptr, device: i32, slot: i32) -> u32 {
    this.addr()
        .wrapping_add(0x1b94)
        .wrapping_add(device.wrapping_mul(0x1c).wrapping_add(slot) as u32)
}

fn controls_set_bytes(e: &mut Engine, this: Ptr, bytes: &[(u32, u8)]) {
    for &(offset, value) in bytes {
        e.mem.set_u8(this.addr().wrapping_add(offset), value);
    }
}

/// Resets control bindings for one device (`0..=3`) or all four devices (`which >= 4`) to their
/// built-in defaults.
// Typed from 00a24b70
pub fn controls_reset_bindings(e: &mut Engine, this: Ptr, which: i32) {
    for slot in 0..0x1ci32 {
        if which < 4 {
            e.mem.set_u8(controls_binding_addr(this, which, slot), 0xff);
        } else {
            for device in 0..4i32 {
                e.mem
                    .set_u8(controls_binding_addr(this, device, slot), 0xff);
            }
        }
    }
    if which == 0 || which == 4 {
        controls_set_bytes(
            e,
            this,
            &[
                (0x1b94, 0x11),
                (0x1b95, 0x1f),
                (0x1b96, 0x1e),
                (0x1b97, 0x20),
                (0x1b99, 0x12),
                (0x1b9a, 0x38),
                (0x1b9b, 0x13),
                (0x1b9c, 0x1d),
                (0x1b9d, 0x2a),
                (0x1b9e, 0x3a),
                (0x1b9f, 0x10),
                (0x1ba0, 0x39),
                (0x1ba1, 0x21),
                (0x1ba3, 0x14),
                (0x1ba2, 0x0f),
                (0x1ba4, 0x2f),
                (0x1ba5, 2),
                (0x1ba6, 3),
                (0x1ba7, 4),
                (0x1ba8, 5),
                (0x1ba9, 6),
                (0x1baa, 7),
                (0x1bab, 8),
                (0x1bac, 9),
                (0x1bad, 0x3f),
                (0x1bae, 0x43),
                (0x1baf, 0x2c),
            ],
        );
    }
    if which == 1 || which == 4 {
        controls_set_bytes(e, this, &[(0x1bb4, 0), (0x1bb6, 1), (0x1bbd, 2)]);
    }
    if (which == 2 || which == 4) && e.mem.u32(this.addr().wrapping_add(4)) & 1 != 0 {
        controls_set_bytes(
            e,
            this,
            &[
                (0x1bd4, 0),
                (0x1bd8, 1),
                (0x1bd3, 2),
                (0x1bd1, 3),
                (0x1bda, 4),
                (0x1bd9, 5),
                (0x1be7, 7),
                (0x1bd2, 8),
                (0x1bd0, 9),
                (0x1bdb, 10),
                (0x1bde, 0x20),
                (0x1bdd, 0x21),
                (0x1bdf, 0x22),
                (0x1be0, 0x23),
                (0x1be1, 0x24),
                (0x1be2, 0x25),
                (0x1be3, 0x26),
                (0x1be4, 0x27),
            ],
        );
    }
    if which == 3 || which == 4 {
        controls_set_bytes(
            e,
            this,
            &[
                (0x1be8, 0x13),
                (0x1be9, 0x14),
                (0x1bea, 0x17),
                (0x1beb, 0x16),
                (0x1bf0, 8),
                (0x1bf4, 0x0d),
                (0x1bef, 0x0c),
                (0x1bed, 0x0a),
                (0x1bf6, 0x0b),
                (0x1bf5, 0x0f),
                (0x1c03, 9),
                (0x1bee, 0x10),
                (0x1bec, 0x11),
                (0x1bf7, 7),
                (0x1bf8, 0x0e),
                (0x1bfa, 1),
            ],
        );
    }
}

/// Clears every control slot of `device` currently bound to `key`.
// Typed from 00a24eb0
pub fn controls_unbind_key(e: &mut Engine, this: Ptr, device: i32, key: u32) {
    for slot in 0..0x1ci32 {
        let addr = controls_binding_addr(this, device, slot);
        if u32::from(e.mem.u8(addr)) == key {
            e.mem.set_u8(addr, 0xff);
        }
    }
}

/// Binds `key` to `slot` on `device`, swapping with any existing owner of `key` and rejecting
/// reserved keyboard or out-of-range gamepad codes.
// Typed from 00a24fc0
pub fn controls_swap_bind_key(e: &mut Engine, this: Ptr, slot: i32, device: i32, key: u8) -> bool {
    if device == 0
        && matches!(
            key,
            1..=9 | 0x29 | 0x2b | 0x3b..=0x3e | 0xb7 | 0xc7
        )
    {
        return false;
    }
    if device == 3 && !matches!(key, 7..=0x11) {
        return false;
    }
    for held in 0..0x1ci32 {
        let held_addr = controls_binding_addr(this, device, held);
        if e.mem.u8(held_addr) == key {
            let previous = e.mem.u8(controls_binding_addr(this, device, slot));
            e.mem.set_u8(held_addr, previous);
            break;
        }
    }
    e.mem.set_u8(controls_binding_addr(this, device, slot), key);
    true
}

/// Unbinds `key` elsewhere on `device` and assigns it to `slot`, ignoring reserved keyboard keys.
// Typed from 00a25180
pub fn controls_assign_key(e: &mut Engine, this: Ptr, slot: i32, device: i32, key: u8) {
    if device == 0 && matches!(key, 0xb7 | 1 | 0x29) {
        return;
    }
    typed_call!(
        FAMILY,
        0x00a2_4eb0,
        controls_unbind_key(e, this, device, u32::from(key))
    );
    e.mem.set_u8(controls_binding_addr(this, device, slot), key);
}

/// Polls for a keyboard or mouse button input to bind to the active rebinding slot.
// Typed from 00a251e0
pub fn controls_poll_rebind(e: &mut Engine, this: Ptr, slot: i32) -> bool {
    let at = this.addr();
    if slot != -1 {
        e.mem.set_u32(at.wrapping_add(0x1b8c), slot as u32);
    }
    let key = e.with_stack(4, |e, out| {
        e.mem.set_u32(out.addr(), 0);
        typed_call!(
            FAMILY,
            0x00a2_37f0,
            crate::dispatch::operations::test_keyboard_device(e, this, out)
        );
        e.mem.u32(out.addr())
    });
    if key != 0 {
        let target_slot = e.mem.u32(at.wrapping_add(0x1b8c)) as i32;
        typed_call!(
            FAMILY,
            0x00a2_5180,
            controls_assign_key(e, this, target_slot, 0i32, low_u8(key))
        );
        e.mem.set_u8(at.wrapping_add(0x1b90), 0);
        e.mem.set_u8(at.wrapping_add(0x1b91), 1);
        return true;
    }
    for button in 1..=3i32 {
        if typed_call!(
            crate::game_update::FAMILY,
            0x00a2_3a50,
            crate::game_update::controls::mouse_state(e, at, button, 1u32)
        ) {
            let target_slot = e.mem.u32(at.wrapping_add(0x1b8c)) as i32;
            typed_call!(
                FAMILY,
                0x00a2_5180,
                controls_assign_key(e, this, target_slot, 1i32, low_u8(button as u32))
            );
            e.mem.set_u8(at.wrapping_add(0x1b90), 0);
            e.mem.set_u8(at.wrapping_add(0x1b91), 1);
            return true;
        }
    }
    e.mem.set_u8(at.wrapping_add(0x1b91), 0);
    e.mem.set_u8(at.wrapping_add(0x1b90), 1);
    false
}

/// Enables joystick enumeration or tears down all active joystick devices and zeroes their states.
// Typed from 00a252d0
pub fn controls_set_joysticks_enabled(e: &mut Engine, this: Ptr, enable: u8) {
    const DEVICE_CALLBACK: u32 = 0x00a2_4830;
    let at = this.addr();
    if enable != 0 {
        let flags = e.mem.u32(at.wrapping_add(4));
        e.mem.set_u32(at.wrapping_add(4), flags | 1);
        let interface = e.mem.u32(at.wrapping_add(8));
        e.vcall(interface, 0x10, &args![0u32, DEVICE_CALLBACK, this, 1u32]);
        if e.mem.u32(at.wrapping_add(0x18f4)) == 0 {
            let flags = e.mem.u32(at.wrapping_add(4));
            e.mem.set_u32(at.wrapping_add(4), flags & !1);
        }
    } else {
        let mut index = 0i32;
        while index < e.mem.u32(at.wrapping_add(0x18f4)) as i32 {
            let slot_addr = at
                .wrapping_add(0x0c)
                .wrapping_add((index as u32).wrapping_mul(4));
            let device = e.mem.u32(slot_addr);
            e.vcall(device, 0x20, &args![]);
            let device = e.mem.u32(slot_addr);
            e.vcall(device, 0x08, &args![]);
            index = index.wrapping_add(1);
        }
        let flags = e.mem.u32(at.wrapping_add(4));
        e.mem.set_u32(at.wrapping_add(4), flags & !1);
        e.mem.set_u32(at.wrapping_add(0x18f4), 0);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, at.wrapping_add(0x34), 0u32, 0x500u32)
        );
    }
}

fn ni_stream_read_raw(e: &mut Engine, stream: u32, buffer: u32, size: u32, count_init: u32) {
    let input = e.mem.u32(stream.wrapping_add(0x24c));
    let read_fn = e.mem.u32(input.wrapping_add(8));
    e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), count_init);
        let n = e
            .call(read_fn, &args![input, buffer, size, count, 1u32])
            .u32();
        let total = e.mem.u32(input.wrapping_add(4)).wrapping_add(n);
        e.mem.set_u32(input.wrapping_add(4), total);
    });
}

/// Loads a 4-byte timestamp and a boolean flag byte for a boolean animation key from an `NiStream`.
// Typed from 00a29580
pub fn bool_key_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    ni_stream_read_raw(e, stream.addr(), this.addr(), 4, 4);
    e.with_stack(4, |e, flag| {
        e.mem.set_u32(flag.addr(), stream.addr());
        ni_stream_read_raw(e, stream.addr(), flag.addr(), 1, 1);
        let set = e.mem.u8(flag.addr()) != 0;
        e.mem.set_u8(this.addr().wrapping_add(4), u8::from(set));
    });
}

/// Saves a boolean animation key's base timestamp and normalized flag byte to an `NiStream`.
// Typed from 00a295f0
pub fn bool_key_save_binary(e: &mut Engine, stream: Ptr, key: Ptr) {
    typed_call!(
        crate::anim_keys::FAMILY,
        0x00a3_da50,
        crate::anim_keys::key_ops::stream_write_u32(e, stream, key)
    );
    let set = e.mem.u8(key.addr().wrapping_add(4)) != 0;
    let output = e.mem.u32(stream.addr().wrapping_add(0x250));
    e.with_stack(8, |e, slots| {
        let flag = slots.addr();
        let count = slots.addr().wrapping_add(4);
        e.mem.set_u32(flag, key.addr());
        e.mem.set_u8(flag, u8::from(set));
        e.mem.set_u32(count, 1);
        let write_fn = e.mem.u32(output.wrapping_add(0xc));
        let n = e.call(write_fn, &[output, flag, 1, count, 1]).u32();
        let total = e.mem.u32(output.wrapping_add(4)).wrapping_add(n);
        e.mem.set_u32(output.wrapping_add(4), total);
    });
}

/// Compares the `NiFixedString` handle stored at `*this` against a C string pointer.
// Typed from 00a305e0
pub fn fixed_string_equals_cstr(e: &mut Engine, this: Ptr, text: Ptr) -> bool {
    let mut own = e.mem.u32(this.addr());
    let mut other = text.addr();
    if own == other {
        return true;
    }
    if other == 0 || own == 0 {
        return false;
    }
    loop {
        let a = e.mem.u8(own);
        if a != e.mem.u8(other) {
            return false;
        }
        if a == 0 {
            return true;
        }
        own = own.wrapping_add(1);
        other = other.wrapping_add(1);
    }
}

// ---------------------------------------------------------------------------
// Batch unplaced-b-010 (31 functions)
// ---------------------------------------------------------------------------

const STRING_TABLE_BUCKETS: u32 = 0x201;
const STRING_TABLE_CS_OFFSET: u32 = 0x2080;

#[inline]
fn string_table_bucket(table: Ptr, index: u32) -> Ptr<NiTArray> {
    Ptr::new(table.addr().wrapping_add(index.wrapping_mul(0x10)))
}

fn cstr_bytes_equal(e: &Engine, a: u32, b: u32) -> bool {
    let mut k = 0u32;
    loop {
        let x = e.mem.u8(a.wrapping_add(k));
        if x != e.mem.u8(b.wrapping_add(k)) {
            return false;
        }
        if x == 0 {
            return true;
        }
        k = k.wrapping_add(1);
    }
}

/// Computes the `NiGlobalStringTable` bucket index (`djb2`-style multiplier 33 over signed bytes,
/// modulo `0x201`).
// Typed from 00a5b270
pub fn global_string_hash(e: &mut Engine, string: Ptr, length: u32) -> u32 {
    let mut p = string.addr();
    let mut hash = 0u32;
    let whole = length & !3;
    if whole != 0 {
        for _ in 0..(whole / 4) {
            for k in 0..4u32 {
                let c = i32::from(e.mem.i8(p.wrapping_add(k))) as u32;
                hash = hash.wrapping_mul(33).wrapping_add(c);
            }
            p = p.wrapping_add(4);
        }
    }
    loop {
        let c = e.mem.i8(p);
        if c == 0 {
            break;
        }
        hash = hash.wrapping_mul(33).wrapping_add(i32::from(c) as u32);
        p = p.wrapping_add(1);
    }
    hash % STRING_TABLE_BUCKETS
}

/// Searches `NiGlobalStringTable` under its critical section for a string matching `(string,
/// length)`.
// Typed from 00a5b300
pub fn global_string_table_find(e: &mut Engine, this: Ptr, string: Ptr, length: u32) -> Ptr {
    let index = typed_call!(FAMILY, 0x00a5_b270, global_string_hash(e, string, length));
    let section = this.addr().wrapping_add(STRING_TABLE_CS_OFFSET);
    e.call(IMPORT_ENTER_CRITICAL_SECTION, &args![section]);
    let slots = string_table_bucket(this, index);
    let size = u32::from(e.get(slots, NiTArray::m_usSize));
    let mut found = 0u32;
    if size != 0 {
        let mut slot = e.get(slots, NiTArray::m_pBase);
        for _ in 0..size {
            let entry = e.mem.u32(slot);
            if entry == string.addr() {
                found = entry;
                break;
            }
            if entry != 0
                && e.mem.u32(entry.wrapping_sub(4)) == length
                && cstr_bytes_equal(e, entry, string.addr())
            {
                found = entry;
                break;
            }
            slot = slot.wrapping_add(4);
        }
    }
    e.call(IMPORT_LEAVE_CRITICAL_SECTION, &args![section]);
    Ptr::new(found)
}

/// Frees every zero-refcount string across all `0x201` buckets of `NiGlobalStringTable` under its
/// critical section.
// Typed from 00a5b3c0
pub fn global_string_table_free_unused(e: &mut Engine, this: Ptr) {
    let section = this.addr().wrapping_add(STRING_TABLE_CS_OFFSET);
    e.call(IMPORT_ENTER_CRITICAL_SECTION, &args![section]);
    for index in 0..STRING_TABLE_BUCKETS {
        let slots = string_table_bucket(this, index);
        let size = u32::from(e.get(slots, NiTArray::m_usSize));
        for i in 0..size {
            let base = e.get(slots, NiTArray::m_pBase);
            let entry = e.mem.u32(base.wrapping_add(i.wrapping_mul(4)));
            if entry == 0 {
                continue;
            }
            let block = entry.wrapping_sub(8);
            if e.mem.u32(block) != 0 {
                continue;
            }
            typed_call!(
                FAMILY,
                0x00aa_10f0,
                crate::dispatch::object_callbacks::release(e, Ptr::new(block))
            );
            if i >= u32::from(e.get(slots, NiTArray::m_usSize)) {
                e.set(slots, NiTArray::m_usSize, low_u16(i.wrapping_add(1)));
            } else {
                let base = e.get(slots, NiTArray::m_pBase);
                if e.mem.u32(base.wrapping_add(i.wrapping_mul(4))) != 0 {
                    let entries = e.get(slots, NiTArray::m_usESize);
                    e.set(slots, NiTArray::m_usESize, entries.wrapping_add(0xffff));
                }
            }
            let base = e.get(slots, NiTArray::m_pBase);
            e.mem.set_u32(base.wrapping_add(i.wrapping_mul(4)), 0);
        }
    }
    e.call(IMPORT_LEAVE_CRITICAL_SECTION, &args![section]);
}

/// Destructs `NiGlobalStringTable`: deletes its critical section and frees each bucket array from
/// last to first.
// Typed from 00a5b470
pub fn global_string_table_destruct(e: &mut Engine, this: Ptr) {
    const MALLOC_ARRAY_VTABLE: u32 = 0x0102_102c;
    let section = this.addr().wrapping_add(STRING_TABLE_CS_OFFSET);
    e.call(IMPORT_DELETE_CRITICAL_SECTION, &args![section]);
    for index in (0..STRING_TABLE_BUCKETS).rev() {
        let slots = string_table_bucket(this, index);
        let base = e.get(slots, NiTArray::m_pBase);
        e.mem.set_u32(slots.addr(), MALLOC_ARRAY_VTABLE);
        typed_call!(
            FAMILY,
            0x00aa_10f0,
            crate::dispatch::object_callbacks::release(e, Ptr::new(base))
        );
    }
}

/// Constructs `NiGlobalStringTable`: initializes all `0x201` bucket arrays, its critical section,
/// and sets every bucket's grow-by to 10.
// Typed from 00a5b530
pub fn global_string_table_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const PRIMITIVE_ARRAY_VTABLE: u32 = 0x0102_1024;
    for index in 0..STRING_TABLE_BUCKETS {
        let slots = string_table_bucket(this, index);
        e.set(slots, NiTArray::m_usMaxSize, 0);
        e.set(slots, NiTArray::m_usGrowBy, 1);
        e.set(slots, NiTArray::m_usSize, 0);
        e.set(slots, NiTArray::m_usESize, 0);
        e.set(slots, NiTArray::m_pBase, 0);
        e.mem.set_u32(slots.addr(), PRIMITIVE_ARRAY_VTABLE);
    }
    let section = this.addr().wrapping_add(STRING_TABLE_CS_OFFSET);
    e.call(IMPORT_INITIALIZE_CRITICAL_SECTION, &args![section]);
    for index in 0..STRING_TABLE_BUCKETS {
        e.set(string_table_bucket(this, index), NiTArray::m_usGrowBy, 10);
    }
    this
}

/// Locks the texture palette, clears the main palette map and all 7 per-slot texture maps, and
/// releases the lock count.
// Typed from 00a62030
pub fn texture_palette_clear_all(e: &mut Engine) {
    const PALETTE_ENTRIES: u32 = 0x011f_4464;
    const PALETTE_OBJECT: u32 = 0x011f_4468;
    const PALETTE_LOCK: u32 = 0x011f_4480;
    const ENTRY_SIZE: u32 = 0xb28;

    if e.mem.u32(PALETTE_OBJECT) == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, Ptr::<LightLock>::new(PALETTE_LOCK), 0u32)
    );
    let object = e.mem.u32(PALETTE_OBJECT);
    typed_call!(
        crate::render::FAMILY,
        0x00a6_15c0,
        crate::render::texture_palette::entry_map_clear(e, Ptr::<BSEntryMap>::new(object))
    );
    let mut offset = 0u32;
    while offset < 0x4e18 {
        let entries = e.mem.u32(PALETTE_ENTRIES);
        typed_call!(
            crate::render::FAMILY,
            0x00a6_1ec0,
            crate::render::texture_palette::tex_map_clear(
                e,
                Ptr::<BSTexMap>::new(offset.wrapping_add(entries)),
            )
        );
        offset = offset.wrapping_add(ENTRY_SIZE);
    }
    let count = e.mem.u32(PALETTE_LOCK + 4).wrapping_sub(1);
    e.mem.set_u32(PALETTE_LOCK + 4, count);
    if count == 0 {
        e.mem.set_u32_release(PALETTE_LOCK, 0);
    }
}

/// Scalar deleting destructor restoring vtable `0109bce4`, freeing the owned block at `+4`, and
/// optionally deallocating `this`.
// Typed from 00a64470
pub fn ni_block_holder_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let block = e.mem.u32(this.addr().wrapping_add(4));
    e.mem.set_u32(this.addr(), 0x0109_bce4);
    typed_call!(
        FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, Ptr::new(block))
    );
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![MEMORY_MANAGER, this]);
    }
    this
}

/// Releases every non-empty `NiFixedString` handle in a vector-new array (from last to first) and
/// deallocates the backing block.
// Typed from 00a644a0
pub fn fixed_string_array_free(e: &mut Engine, elements: Ptr) {
    const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
    if elements.is_null() {
        return;
    }
    let count = e.mem.u32(elements.addr().wrapping_sub(4));
    let mut cursor = elements.addr().wrapping_add(count.wrapping_mul(4));
    let mut remaining = count.wrapping_sub(1) as i32;
    while remaining >= 0 {
        cursor = cursor.wrapping_sub(4);
        let handle = e.mem.u32(cursor);
        if handle != e.mem.u32(EMPTY_FIXED_STRING) {
            e.call(IMPORT_INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
        }
        remaining = remaining.wrapping_sub(1);
    }
    e.call(
        MEMORY_FREE,
        &args![MEMORY_MANAGER, elements.addr().wrapping_sub(4)],
    );
}

/// Appends the byte size of each component of an `NiAGDDataStream` type code into `out[*index..]`.
// Typed from 00a72330
pub fn agd_stream_component_sizes(e: &mut Engine, this: u32, out: u32, index: u32, _ignored: u32) {
    let (count, size) = match e.mem.u32(this.wrapping_add(4)) {
        1 | 5 | 9 => (1u32, 4u32),
        2 | 6 | 10 => (2, 4),
        3 | 7 | 11 => (3, 4),
        4 | 8 | 12 => (4, 4),
        13 | 17 => (1, 2),
        14 | 18 => (2, 2),
        15 | 19 => (3, 2),
        16 | 20 => (4, 2),
        21 | 25 | 29 => (1, 1),
        22 | 26 | 30 => (2, 1),
        23 | 27 | 31 => (3, 1),
        24 | 28 | 32 => (4, 1),
        _ => (0, 0),
    };
    for _ in 0..count {
        let at = e.mem.u32(index);
        e.mem.set_u32(out.wrapping_add(at.wrapping_mul(4)), size);
        e.mem.set_u32(index, at.wrapping_add(1));
    }
}

/// Compares two `NiAGDDataBlock` buffers for equal length and identical contents.
// Typed from 00a72440
pub fn agd_data_block_is_equal(e: &mut Engine, this: u32, other: u32) -> bool {
    let size = e.mem.u32(this.wrapping_add(4));
    if size != e.mem.u32(other.wrapping_add(4)) {
        return false;
    }
    let mut left = e.mem.u32(this.wrapping_add(8));
    let mut right = e.mem.u32(other.wrapping_add(8));
    let mut remaining = size;
    while remaining >= 4 {
        if e.mem.u32(left) != e.mem.u32(right) {
            break;
        }
        remaining -= 4;
        left = left.wrapping_add(4);
        right = right.wrapping_add(4);
    }
    if remaining == 0 {
        return true;
    }
    for offset in 0..3u32 {
        if e.mem.u8(left.wrapping_add(offset)) != e.mem.u8(right.wrapping_add(offset)) {
            return false;
        }
        if remaining <= offset + 1 {
            return true;
        }
    }
    let _fourth = (
        e.mem.u8(left.wrapping_add(3)),
        e.mem.u8(right.wrapping_add(3)),
    );
    false
}

/// Populates the 512-entry global sine and cosine lookup tables using x87 angle stepping and the
/// CRT trig helpers.
// Typed from 00a813c0
pub fn init_sin_cos_tables(e: &mut Engine) {
    const ANGLE_SCALE: u32 = 0x011a_b3fc;
    const ANGLE_FACTOR: u32 = 0x0109_e268;
    const SINE_TABLE: u32 = 0x011f_52e0;
    const COSINE_TABLE: u32 = 0x011f_4ae0;

    let mut angle = 0.0f32.to_bits();
    let step = x87_mul(x87_load32(e.mem.u32(ANGLE_SCALE)), e.mem.f64(ANGLE_FACTOR));
    let mut offset = 0u32;
    loop {
        let sine = typed_call!(
            crate::crt::FAMILY,
            0x00ec_a0a0,
            crate::crt::trig::ci_sin(e, x87_load32(angle))
        );
        let sine_bits = x87_store32(sine);
        e.mem
            .set_u32(SINE_TABLE.wrapping_add(offset), x87_quiet_bits(sine_bits));
        let cosine = typed_call!(
            crate::crt::FAMILY,
            0x00ec_9f70,
            crate::crt::trig::ci_cos(e, x87_load32(angle))
        );
        let cosine_bits = x87_store32(cosine);
        offset = offset.wrapping_add(4);
        e.mem.set_u32(
            COSINE_TABLE.wrapping_add(offset.wrapping_sub(4)),
            x87_quiet_bits(cosine_bits),
        );
        angle = x87_store32(x87_add(x87_load32(angle), step));
        if offset >= 0x800 {
            break;
        }
    }
}

fn free_skin_weight_lists(e: &mut Engine, lists: u32) {
    let made = e.mem.u32(lists.wrapping_sub(4)) as i32;
    let mut at = made.wrapping_sub(1);
    while at >= 0 {
        let data = e.mem.u32(lists.wrapping_add((at as u32).wrapping_mul(12)));
        typed_call!(
            FAMILY,
            0x00aa_10f0,
            crate::dispatch::object_callbacks::release(e, Ptr::new(data))
        );
        at = at.wrapping_sub(1);
    }
    e.call(MEMORY_FREE, &[MEMORY_MANAGER, lists.wrapping_sub(4)]);
}

/// Builds per-vertex bone-weight lists from `NiSkinData` and normalizes each list; frees all
/// temporary storage and returns 0 if any vertex has zero weights.
// Typed from 00a84810
pub fn skin_build_vertex_weights(e: &mut Engine, _this: u32, count: u32, skin: u32) -> u32 {
    const WEIGHT_LIST_CONSTRUCTOR: u32 = 0x00a8_33a0;
    let size = saturate_counted_size(count, 12);
    let block = e.call(MEMORY_ALLOCATE, &[MEMORY_MANAGER, size]).u32();
    let lists = if block != 0 {
        e.mem.set_u32(block, count);
        let lists = block.wrapping_add(4);
        typed_call!(
            FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                lists,
                12u32,
                count as i32,
                WEIGHT_LIST_CONSTRUCTOR,
            )
        );
        lists
    } else {
        0
    };
    let bones = e.mem.u32(skin.wrapping_add(0x44));
    let mut bone = 0u32;
    while bone < bones {
        let record = e
            .mem
            .u32(skin.wrapping_add(0x40))
            .wrapping_add(bone.wrapping_mul(0x4c));
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(record.wrapping_add(0x48))) {
            let weights = e.mem.u32(record.wrapping_add(0x44));
            let entry = weights.wrapping_add(index.wrapping_mul(8));
            let weight = x87_quiet_bits(e.mem.u32(entry.wrapping_add(4)));
            let vertex = u32::from(e.mem.u16(entry));
            let list = lists.wrapping_add(vertex.wrapping_mul(12));
            let capacity = e.mem.u32(list.wrapping_add(4));
            if e.mem.u32(list.wrapping_add(8)) == capacity {
                let grown = if capacity > 0 {
                    capacity.wrapping_add(capacity)
                } else {
                    1
                };
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a8_26b0,
                    crate::nimain::skin_partition::influence_set_realloc(e, Ptr::new(list), grown)
                );
            }
            let data = e.mem.u32(list);
            let len = e.mem.u32(list.wrapping_add(8));
            let dst = data.wrapping_add(len.wrapping_mul(8));
            e.mem.set_u32(dst, bone);
            e.mem.set_u32(dst.wrapping_add(4), weight);
            e.mem.set_u32(list.wrapping_add(8), len.wrapping_add(1));
            index = index.wrapping_add(1);
        }
        bone = bone.wrapping_add(1);
    }
    let mut vertex = 0u32;
    while vertex < count {
        let list = lists.wrapping_add(vertex.wrapping_mul(12));
        if e.mem.u32(list.wrapping_add(8)) == 0 {
            if lists != 0 {
                free_skin_weight_lists(e, lists);
            }
            return 0;
        }
        typed_call!(
            crate::nimain::FAMILY,
            0x00a8_20e0,
            crate::nimain::skin_partition::normalize_weights(e, Ptr::new(list))
        );
        typed_call!(
            crate::nimain::FAMILY,
            0x00a8_20e0,
            crate::nimain::skin_partition::normalize_weights(e, Ptr::new(list))
        );
        vertex = vertex.wrapping_add(1);
    }
    lists
}

/// Partitions a skinned geometry into bone-count-limited `NiSkinPartition` entries and compacts
/// empty partitions.
// Typed from 00a84980
#[allow(clippy::too_many_arguments)]
pub fn skin_partition_make_partitions(
    e: &mut Engine,
    this: u32,
    geometry: u32,
    skin: u32,
    first: u32,
    second: u32,
    fifth: u32,
    entries: u32,
    words: u32,
    flags: u32,
) -> bool {
    const PARTITION_CONSTRUCTOR: u32 = 0x00a8_1ba0;
    const PARTITION_SIZE: u32 = 0x2c;

    e.with_stack(0x28, |e, frame| {
        let item_list = frame.addr().wrapping_add(0x10);
        let word = frame.addr().wrapping_add(0x0c);
        let gather = frame.addr().wrapping_add(0x1c);
        for offset in [0u32, 4, 8] {
            e.mem.set_u32(item_list.wrapping_add(offset), 0);
        }
        let vertices = u32::from(e.mem.u16(geometry.wrapping_add(8)));
        let lists = typed_call!(
            FAMILY,
            0x00a8_4810,
            skin_build_vertex_weights(e, this, vertices, skin)
        );
        if lists == 0 {
            typed_call!(
                FAMILY,
                0x00aa_10f0,
                crate::dispatch::object_callbacks::release(e, Ptr::NULL)
            );
            return false;
        }
        let mut answer = typed_call!(
            crate::nimain::FAMILY,
            0x00a8_33b0,
            crate::nimain::skin_partition::reduce_influences(
                e,
                Ptr::new(this),
                Ptr::new(geometry),
                crate::word_as(first),
                crate::word_as(second),
                Ptr::new(lists),
            );
            words this, geometry, first, second, lists
        );
        if answer {
            answer = typed_call!(
                crate::nimain::FAMILY,
                0x00a8_4310,
                crate::nimain::skin_partition::assign_partitions(
                    e,
                    Ptr::new(this),
                    Ptr::new(geometry),
                    skin,
                    crate::word_as(first),
                    Ptr::new(lists),
                    Ptr::new(item_list),
                    Ptr::new(word),
                    Ptr::new(entries),
                );
                words this, geometry, skin, first, lists, item_list, word, entries
            );
            if entries != 0 && words != 0 && flags != 0 {
                let mut i = 0u32;
                while i < e.mem.u32(item_list.wrapping_add(8)) {
                    let items = e.mem.u32(item_list);
                    let item = e.mem.u32(items.wrapping_add(i.wrapping_mul(4)));
                    let value = e.mem.u16(item.wrapping_add(0xc));
                    e.mem.set_u16(words.wrapping_add(i.wrapping_mul(2)), value);
                    if i == 0 {
                        e.mem.set_u8(flags, 1);
                    } else {
                        let previous = e
                            .mem
                            .u32(items.wrapping_add(i.wrapping_sub(1).wrapping_mul(4)));
                        let same = typed_call!(
                            crate::nimain::FAMILY,
                            0x00a8_2190,
                            crate::nimain::skin_partition::bone_set_is_subset(
                                e,
                                Ptr::new(item),
                                Ptr::new(previous),
                            )
                        );
                        let changed = !same
                            || e.mem.u32(item.wrapping_add(8))
                                != e.mem.u32(previous.wrapping_add(8));
                        e.mem.set_u8(flags.wrapping_add(i), u8::from(changed));
                    }
                    i = i.wrapping_add(1);
                }
            }
            let count = e.mem.u32(this.wrapping_add(8));
            let block = e
                .call(
                    MEMORY_ALLOCATE,
                    &[MEMORY_MANAGER, saturate_counted_size(count, PARTITION_SIZE)],
                )
                .u32();
            let partitions = if block != 0 {
                e.mem.set_u32(block, count);
                typed_call!(
                    FAMILY,
                    0x0040_1050,
                    crate::dispatch::math::construct_array(
                        e,
                        block.wrapping_add(4),
                        PARTITION_SIZE,
                        count as i32,
                        PARTITION_CONSTRUCTOR,
                    )
                );
                block.wrapping_add(4)
            } else {
                0
            };
            let differ = u32::from(low_u8(first) != low_u8(second));
            let first_slot = (first & !0xff) | differ;
            for offset in [0u32, 4, 8] {
                e.mem.set_u32(gather.wrapping_add(offset), 0);
            }
            let mut index = 0u32;
            let mut partition = partitions;
            while index < e.mem.u32(this.wrapping_add(8)) {
                let bones = u32::from(e.mem.u16(geometry.wrapping_add(0x40)));
                let collected = e.mem.u32(word);
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a8_2d30,
                    crate::nimain::skin_partition::add_matching_indices(
                        e,
                        Ptr::new(gather),
                        index,
                        Ptr::new(collected),
                        bones,
                    )
                );
                let skin_word = e.mem.u32(skin.wrapping_add(0x44));
                let item = e
                    .mem
                    .u32(e.mem.u32(item_list).wrapping_add(index.wrapping_mul(4)));
                typed_call!(
                    crate::nimain::FAMILY, 0x00a8_28d0,
                    crate::nimain::skin_partition::partition_fill(
                        e, Ptr::new(partition), Ptr::new(gather), Ptr::new(item),
                        Ptr::new(geometry), Ptr::new(lists), crate::word_as(first_slot),
                        crate::word_as(fifth), crate::word_as(second), skin_word
                    );
                    words partition, gather, item, geometry, lists, first_slot, fifth, second, skin_word
                );
                e.mem.set_u32(gather.wrapping_add(8), 0);
                if item != 0 {
                    let data = e.mem.u32(item);
                    typed_call!(
                        FAMILY,
                        0x00aa_10f0,
                        crate::dispatch::object_callbacks::release(e, Ptr::new(data))
                    );
                    e.call(MEMORY_FREE, &[MEMORY_MANAGER, item]);
                }
                index = index.wrapping_add(1);
                partition = partition.wrapping_add(PARTITION_SIZE);
            }
            let collected = e.mem.u32(word);
            typed_call!(
                FAMILY,
                0x00aa_10f0,
                crate::dispatch::object_callbacks::release(e, Ptr::new(collected))
            );
            let mut count = e.mem.u32(this.wrapping_add(8));
            if count != 0 {
                loop {
                    let mut found = 0u32;
                    if count != 0 {
                        while found < e.mem.u32(this.wrapping_add(8))
                            && e.mem.u16(
                                partitions
                                    .wrapping_add(found.wrapping_mul(PARTITION_SIZE))
                                    .wrapping_add(0x1c),
                            ) != 0
                        {
                            found = found.wrapping_add(1);
                        }
                        if found < e.mem.u32(this.wrapping_add(8)) {
                            let last = count.wrapping_sub(1);
                            let mut at = found;
                            while at < last {
                                let to = partitions.wrapping_add(at.wrapping_mul(PARTITION_SIZE));
                                typed_call!(
                                    crate::crt::FAMILY,
                                    0x00ec_44d0,
                                    crate::crt::mem::memcpy(
                                        e,
                                        to,
                                        to.wrapping_add(PARTITION_SIZE),
                                        PARTITION_SIZE,
                                    )
                                );
                                let next = e
                                    .mem
                                    .u32(entries.wrapping_add(at.wrapping_add(1).wrapping_mul(4)));
                                e.mem
                                    .set_u32(entries.wrapping_add(at.wrapping_mul(4)), next);
                                let next = e
                                    .mem
                                    .u16(words.wrapping_add(at.wrapping_add(1).wrapping_mul(2)));
                                e.mem.set_u16(words.wrapping_add(at.wrapping_mul(2)), next);
                                let next = e.mem.u8(flags.wrapping_add(at).wrapping_add(1));
                                e.mem.set_u8(flags.wrapping_add(at), next);
                                at = at.wrapping_add(1);
                            }
                            let shrunk = e.mem.u32(this.wrapping_add(8)).wrapping_sub(1);
                            e.mem.set_u32(this.wrapping_add(8), shrunk);
                        }
                    }
                    count = e.mem.u32(this.wrapping_add(8));
                    if found == count || count == 0 {
                        break;
                    }
                }
            }
            let gathered = e.mem.u32(gather);
            e.mem.set_u32(this.wrapping_add(0xc), partitions);
            typed_call!(
                FAMILY,
                0x00aa_10f0,
                crate::dispatch::object_callbacks::release(e, Ptr::new(gathered))
            );
        }
        free_skin_weight_lists(e, lists);
        let items = e.mem.u32(item_list);
        typed_call!(
            FAMILY,
            0x00aa_10f0,
            crate::dispatch::object_callbacks::release(e, Ptr::new(items))
        );
        answer
    })
}

/// No-op virtual method discarding eight stack words (`RET 0x20`).
// Typed from 00a85510
#[allow(clippy::too_many_arguments)]
pub fn noop_8_words(
    _e: &mut Engine,
    _this: u32,
    _w1: u32,
    _w2: u32,
    _w3: u32,
    _w4: u32,
    _w5: u32,
    _w6: u32,
    _w7: u32,
    _w8: u32,
) {
}

#[inline]
fn skin_fld(e: &Engine, addr: u32) -> f64 {
    x87_load32(e.mem.u32(addr))
}

#[inline]
fn skin_fmem(e: &Engine, addr: u32) -> f64 {
    x87_m32(e.mem.u32(addr))
}

#[inline]
fn skin_row(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> f64 {
    x87_add(
        x87_add(x87_mul(a.0, a.1), x87_mul(b.0, b.1)),
        x87_mul(c.0, c.1),
    )
}

fn skin_fill_start_point(e: &mut Engine, outputs: &mut [u32], count: u32, stride: u32) {
    const START_POINT: u32 = 0x011f_426c;
    for _ in 0..count {
        for slot in outputs.iter_mut() {
            for word in 0..3u32 {
                let value = e.mem.u32(START_POINT.wrapping_add(word.wrapping_mul(4)));
                e.mem
                    .set_u32(slot.wrapping_add(word.wrapping_mul(4)), value);
            }
            *slot = slot.wrapping_add(stride);
        }
    }
}

fn skin_add_to_output(e: &mut Engine, out: u32, v: [u32; 3]) {
    for (i, value) in (0u32..).zip(v) {
        let at = out.wrapping_add(i.wrapping_mul(4));
        let sum = x87_add(x87_load32(value), skin_fmem(e, at));
        e.mem.set_u32(at, x87_store32(sum));
    }
}

fn skin_weighted(v: [u32; 3], weight: f64) -> [u32; 3] {
    v.map(|value| x87_store32(x87_mul(x87_load32(value), weight)))
}

struct SkinBoneMatrix {
    frame: u32,
    scaled: [u32; 9],
    stack: [f64; 5],
}

impl SkinBoneMatrix {
    #[inline]
    fn entry(&self, e: &Engine, i: u32) -> f64 {
        skin_fld(e, self.frame.wrapping_add(0x5c).wrapping_add(i * 4))
    }
    #[inline]
    fn scaled(&self, i: usize) -> f64 {
        x87_load32(self.scaled[i])
    }
    #[inline]
    fn scaled_operand(&self, i: usize) -> f64 {
        x87_m32(self.scaled[i])
    }
    #[inline]
    fn translate(&self, e: &Engine, i: u32) -> f64 {
        skin_fmem(e, self.frame.wrapping_add(0x80).wrapping_add(i * 4))
    }
}

fn skin_bone_matrix(
    e: &mut Engine,
    frame: u32,
    this: u32,
    bone: u32,
    entry: u32,
    outs: (u32, u32),
    positions_only: bool,
) -> SkinBoneMatrix {
    let bones = e.mem.u32(this.wrapping_add(0x14));
    let node = e.mem.u32(bones.wrapping_add(bone.wrapping_mul(4)));
    let first = typed_call!(
        FAMILY,
        0x0062_c250,
        crate::dispatch::math::compose(
            e,
            Ptr::<NiTransform>::new(frame.wrapping_add(0xf4)),
            Ptr::<NiTransform>::new(outs.0),
            Ptr::<NiTransform>::new(node.wrapping_add(0x68)),
        )
    )
    .addr();
    let second = typed_call!(
        FAMILY,
        0x0062_c250,
        crate::dispatch::math::compose(
            e,
            Ptr::<NiTransform>::new(first),
            Ptr::<NiTransform>::new(outs.1),
            Ptr::<NiTransform>::new(entry),
        )
    )
    .addr();
    for word in 0..13u32 {
        let value = e.mem.u32(second.wrapping_add(word * 4));
        e.mem
            .set_u32(frame.wrapping_add(0x5c).wrapping_add(word * 4), value);
    }
    let mut m = [0.0f64; 9];
    for (i, slot) in m.iter_mut().enumerate() {
        *slot = skin_fld(
            e,
            frame
                .wrapping_add(0x5c)
                .wrapping_add(u32::try_from(i).unwrap() * 4),
        );
    }
    let scale = skin_fld(e, frame.wrapping_add(0x8c));
    let mut scaled = [0u32; 9];
    for i in 0..8 {
        scaled[i] = x87_store32(x87_mul(m[i], scale));
    }
    scaled[8] = if positions_only {
        x87_store32(x87_mul(scale, skin_fmem(e, frame.wrapping_add(0x7c))))
    } else {
        x87_store32(x87_mul(scale, m[8]))
    };
    SkinBoneMatrix {
        frame,
        scaled,
        stack: [m[0], m[1], m[2], m[3], m[4]],
    }
}

fn skin_point(e: &Engine, m: &SkinBoneMatrix, p: u32) -> [u32; 3] {
    let x = (skin_fld(e, p), m.scaled_operand(0));
    let rows = [
        skin_row(
            (m.scaled(1), skin_fmem(e, p.wrapping_add(4))),
            x,
            (m.scaled(2), skin_fmem(e, p.wrapping_add(8))),
        ),
        skin_row(
            (m.scaled(4), skin_fmem(e, p.wrapping_add(4))),
            (m.scaled(3), skin_fmem(e, p)),
            (m.scaled(5), skin_fmem(e, p.wrapping_add(8))),
        ),
        skin_row(
            (m.scaled(7), skin_fmem(e, p.wrapping_add(4))),
            (m.scaled(6), skin_fmem(e, p)),
            (m.scaled(8), skin_fmem(e, p.wrapping_add(8))),
        ),
    ];
    [
        x87_store32(x87_add(rows[0], m.translate(e, 0))),
        x87_store32(x87_add(rows[1], m.translate(e, 1))),
        x87_store32(x87_add(rows[2], m.translate(e, 2))),
    ]
}

fn skin_rotated(e: &Engine, m: &SkinBoneMatrix, v: u32) -> [u32; 3] {
    [
        x87_store32(skin_row(
            (m.stack[0], skin_fmem(e, v)),
            (m.stack[1], skin_fmem(e, v.wrapping_add(4))),
            (m.stack[2], skin_fmem(e, v.wrapping_add(8))),
        )),
        x87_store32(skin_row(
            (m.stack[3], skin_fmem(e, v)),
            (m.stack[4], skin_fmem(e, v.wrapping_add(4))),
            (m.entry(e, 5), skin_fmem(e, v.wrapping_add(8))),
        )),
        x87_store32(skin_row(
            (m.entry(e, 6), skin_fmem(e, v)),
            (m.entry(e, 7), skin_fmem(e, v.wrapping_add(4))),
            (m.entry(e, 8), skin_fmem(e, v.wrapping_add(8))),
        )),
    ]
}

fn skin_rotated_second(e: &Engine, m: &SkinBoneMatrix, v: u32) -> [u32; 3] {
    [
        x87_store32(skin_row(
            (m.stack[1], skin_fmem(e, v.wrapping_add(4))),
            (skin_fld(e, v), m.stack[0]),
            (m.stack[2], skin_fmem(e, v.wrapping_add(8))),
        )),
        x87_store32(skin_row(
            (m.stack[4], skin_fmem(e, v.wrapping_add(4))),
            (m.stack[3], skin_fmem(e, v)),
            (m.entry(e, 5), skin_fmem(e, v.wrapping_add(8))),
        )),
        x87_store32(skin_row(
            (m.entry(e, 7), skin_fmem(e, v.wrapping_add(4))),
            (m.entry(e, 6), skin_fmem(e, v)),
            (m.entry(e, 8), skin_fmem(e, v.wrapping_add(8))),
        )),
    ]
}

#[inline]
fn skin_vertex_weight(e: &Engine, weights: u32, k: u32) -> (u32, u32) {
    let at = weights.wrapping_add(k.wrapping_mul(8));
    (
        u32::from(e.mem.u16(at)),
        x87_store32(skin_fld(e, at.wrapping_add(4))),
    )
}

/// Performs CPU vertex skinning for positions and optional normal/binormal/tangent streams using
/// exact x87 accumulation order and unitizes output vector streams.
// Typed from 00a855f0
#[allow(clippy::too_many_arguments)]
pub fn skin_instance_deform(
    e: &mut Engine,
    this: Ptr,
    positions: u32,
    normals: u32,
    count: u32,
    out_positions: u32,
    out_normals: u32,
    out_second: u32,
    out_third: u32,
    stride: u32,
) {
    let this = this.addr();
    e.with_stack(0x190, |e, frame| {
        let frame = frame.addr();
        let root_parent = e.mem.u32(this.wrapping_add(0x10));
        typed_call!(
            FAMILY,
            0x004b_4880,
            crate::dispatch::math::invert_non_uniform(
                e,
                Ptr::<NiTransform>::new(root_parent.wrapping_add(0x68)),
                Ptr::<NiTransform>::new(frame.wrapping_add(0xf4)),
            )
        );
        let skin_data = e.mem.u32(this.wrapping_add(0x08));
        let product = typed_call!(
            FAMILY,
            0x0062_c250,
            crate::dispatch::math::compose(
                e,
                Ptr::<NiTransform>::new(skin_data.wrapping_add(0x0c)),
                Ptr::<NiTransform>::new(frame.wrapping_add(0x5c)),
                Ptr::<NiTransform>::new(frame.wrapping_add(0xf4)),
            )
        )
        .addr();
        for word in 0..13u32 {
            let value = e.mem.u32(product.wrapping_add(word * 4));
            e.mem
                .set_u32(frame.wrapping_add(0xf4).wrapping_add(word * 4), value);
        }
        let skin_data = e.mem.u32(this.wrapping_add(0x08));
        let bone_data = e.mem.u32(skin_data.wrapping_add(0x40));
        let bone_count = e.mem.u32(skin_data.wrapping_add(0x44));
        let size = count.wrapping_mul(12);
        if normals != 0 && out_normals != 0 {
            if out_second != 0 && out_third != 0 {
                let second = normals.wrapping_add(size);
                let third = second.wrapping_add(size);
                let outputs = [out_positions, out_normals, out_second, out_third];
                if stride == 12 {
                    for out in outputs {
                        typed_call!(
                            crate::crt::FAMILY,
                            0x00ec_61c0,
                            crate::crt::mem::memset(e, out, 0u32, size)
                        );
                    }
                } else {
                    let mut cursors = outputs;
                    skin_fill_start_point(e, &mut cursors, count, stride);
                }
                for bone in 0..bone_count {
                    let entry = bone_data.wrapping_add(bone.wrapping_mul(0x4c));
                    let vertices = u32::from(e.mem.u16(entry.wrapping_add(0x48)));
                    let m = skin_bone_matrix(
                        e,
                        frame,
                        this,
                        bone,
                        entry,
                        (frame.wrapping_add(0x15c), frame.wrapping_add(0x128)),
                        false,
                    );
                    let weights = e.mem.u32(entry.wrapping_add(0x44));
                    for k in 0..vertices {
                        let (vertex, weight) = skin_vertex_weight(e, weights, k);
                        let weight = x87_load32(weight);
                        let dst = vertex.wrapping_mul(stride);
                        let src = vertex.wrapping_mul(12);
                        let point = skin_point(e, &m, positions.wrapping_add(src));
                        let normal = skin_rotated(e, &m, normals.wrapping_add(src));
                        let second_v = skin_rotated_second(e, &m, second.wrapping_add(src));
                        let third_v = skin_rotated(e, &m, third.wrapping_add(src));
                        skin_add_to_output(
                            e,
                            out_positions.wrapping_add(dst),
                            skin_weighted(point, weight),
                        );
                        skin_add_to_output(
                            e,
                            out_normals.wrapping_add(dst),
                            skin_weighted(normal, weight),
                        );
                        skin_add_to_output(
                            e,
                            out_second.wrapping_add(dst),
                            skin_weighted(second_v, weight),
                        );
                        let v = [
                            x87_store32(x87_mul(x87_load32(third_v[0]), weight)),
                            x87_store32(x87_mul(x87_load32(third_v[1]), weight)),
                            x87_store32(x87_mul(weight, x87_m32(third_v[2]))),
                        ];
                        let out = out_third.wrapping_add(dst);
                        let x = x87_add(skin_fld(e, out), x87_m32(v[0]));
                        e.mem.set_u32(out, x87_store32(x));
                        let y = x87_add(x87_load32(v[1]), skin_fmem(e, out.wrapping_add(4)));
                        e.mem.set_u32(out.wrapping_add(4), x87_store32(y));
                        let z = x87_add(x87_load32(v[2]), skin_fmem(e, out.wrapping_add(8)));
                        e.mem.set_u32(out.wrapping_add(8), x87_store32(z));
                    }
                }
                for out in [out_normals, out_second, out_third] {
                    typed_call!(
                        crate::nimain::FAMILY,
                        0x00a7_e960,
                        crate::nimain::point3_xenon::unitize_vectors(
                            e,
                            Ptr::<NiPoint3>::new(out),
                            count as i32,
                            stride,
                        )
                    );
                }
                return;
            }
            if stride == 12 {
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_61c0,
                    crate::crt::mem::memset(e, out_positions, 0u32, size)
                );
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_61c0,
                    crate::crt::mem::memset(e, out_normals, 0u32, size)
                );
            } else {
                skin_fill_start_point(e, &mut [out_positions, out_normals], count, stride);
            }
            for bone in 0..bone_count {
                let entry = bone_data.wrapping_add(bone.wrapping_mul(0x4c));
                let vertices = u32::from(e.mem.u16(entry.wrapping_add(0x48)));
                let m = skin_bone_matrix(
                    e,
                    frame,
                    this,
                    bone,
                    entry,
                    (frame.wrapping_add(0x128), frame.wrapping_add(0x15c)),
                    false,
                );
                let weights = e.mem.u32(entry.wrapping_add(0x44));
                for k in 0..vertices {
                    let (vertex, weight) = skin_vertex_weight(e, weights, k);
                    let weight = x87_load32(weight);
                    let dst = vertex.wrapping_mul(stride);
                    let src = vertex.wrapping_mul(12);
                    let point = skin_point(e, &m, positions.wrapping_add(src));
                    let normal = skin_rotated(e, &m, normals.wrapping_add(src));
                    skin_add_to_output(
                        e,
                        out_positions.wrapping_add(dst),
                        skin_weighted(point, weight),
                    );
                    let v = [
                        x87_store32(x87_mul(x87_load32(normal[0]), weight)),
                        x87_store32(x87_mul(x87_load32(normal[1]), weight)),
                        x87_store32(x87_mul(weight, x87_m32(normal[2]))),
                    ];
                    skin_add_to_output(e, out_normals.wrapping_add(dst), v);
                }
            }
            typed_call!(
                crate::nimain::FAMILY,
                0x00a7_e960,
                crate::nimain::point3_xenon::unitize_vectors(
                    e,
                    Ptr::<NiPoint3>::new(out_normals),
                    count as i32,
                    stride,
                )
            );
            return;
        }
        if stride == 12 {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_61c0,
                crate::crt::mem::memset(e, out_positions, 0u32, size)
            );
        } else {
            skin_fill_start_point(e, &mut [out_positions], count, stride);
        }
        for bone in 0..bone_count {
            let entry = bone_data.wrapping_add(bone.wrapping_mul(0x4c));
            let vertices = u32::from(e.mem.u16(entry.wrapping_add(0x48)));
            let m = skin_bone_matrix(
                e,
                frame,
                this,
                bone,
                entry,
                (frame.wrapping_add(0x128), frame.wrapping_add(0x15c)),
                true,
            );
            let weights = e.mem.u32(entry.wrapping_add(0x44));
            for k in 0..vertices {
                let (vertex, weight) = skin_vertex_weight(e, weights, k);
                let weight = x87_m32(weight);
                let dst = out_positions.wrapping_add(vertex.wrapping_mul(stride));
                let p = positions.wrapping_add(vertex.wrapping_mul(12));
                let r0 = x87_store32(x87_add(
                    skin_row(
                        (skin_fld(e, p), m.scaled_operand(0)),
                        (m.scaled(1), skin_fmem(e, p.wrapping_add(4))),
                        (m.scaled(2), skin_fmem(e, p.wrapping_add(8))),
                    ),
                    m.translate(e, 0),
                ));
                let r1 = x87_store32(x87_add(
                    skin_row(
                        (m.scaled(4), skin_fmem(e, p.wrapping_add(4))),
                        (m.scaled(3), skin_fmem(e, p)),
                        (m.scaled(5), skin_fmem(e, p.wrapping_add(8))),
                    ),
                    m.translate(e, 1),
                ));
                let r2 = x87_store32(x87_add(
                    skin_row(
                        (m.scaled(7), skin_fmem(e, p.wrapping_add(4))),
                        (m.scaled(6), skin_fmem(e, p)),
                        (m.scaled(8), skin_fmem(e, p.wrapping_add(8))),
                    ),
                    m.translate(e, 2),
                ));
                let x = x87_mul(x87_load32(r0), weight);
                let y = x87_mul(x87_load32(r1), weight);
                let x = x87_add(x, skin_fmem(e, dst));
                let z = x87_mul(x87_load32(r2), weight);
                let y = x87_add(y, skin_fmem(e, dst.wrapping_add(4)));
                e.mem.set_u32(dst, x87_store32(x));
                let z = x87_add(z, skin_fmem(e, dst.wrapping_add(8)));
                e.mem.set_u32(dst.wrapping_add(4), x87_store32(y));
                e.mem.set_u32(dst.wrapping_add(8), x87_store32(z));
            }
        }
    });
}

/// `qsort` comparator for pointers to C strings (`1` if `first` is null, `-1` if `second` is null,
/// else unsigned `strcmp` sign).
// Typed from 00a86280
pub fn compare_string_ptrs(e: &mut Engine, first: u32, second: u32) -> i32 {
    if first == 0 {
        return 1;
    }
    if second == 0 {
        return -1;
    }
    let mut right = e.mem.u32(second);
    let mut left = e.mem.u32(first);
    loop {
        let a = e.mem.u8(left);
        let b = e.mem.u8(right);
        if a != b {
            return if a < b { -1 } else { 1 };
        }
        if a == 0 {
            return 0;
        }
        let a = e.mem.u8(left.wrapping_add(1));
        let b = e.mem.u8(right.wrapping_add(1));
        if a != b {
            return if a < b { -1 } else { 1 };
        }
        left = left.wrapping_add(2);
        right = right.wrapping_add(2);
        if a == 0 {
            return 0;
        }
    }
}

#[inline]
fn x87_spill32(v: f64) -> f64 {
    x87_load32(x87_store32(v))
}

/// Computes the quaternion exponential of `q` into `result`, matching the executable's x87 spill
/// points and small-sine cutoff.
// Typed from 00a88970
pub fn quaternion_exp(e: &mut Engine, result: Ptr, q: Ptr) -> Ptr {
    const SINE_EPSILON: u32 = 0x0109_c9c0;
    let q = q.addr();
    let y = x87_load32(e.mem.u32(q.wrapping_add(8)));
    let x = x87_load32(e.mem.u32(q.wrapping_add(4)));
    let z = x87_load32(e.mem.u32(q.wrapping_add(0xc)));
    let xx = x87_mul(x, x);
    let yy = x87_mul(y, y);
    let sum = x87_add(yy, xx);
    let zz = x87_mul(z, z);
    let length_squared = x87_spill32(x87_add(sum, zz));
    let root = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6040,
        crate::crt::math::ci_sqrt(e, length_squared)
    );
    let angle_bits = x87_store32(x87_spill32(root));
    let (sin_bits, cos_bits) = engine_core::x87::x87_fsincos32(angle_bits);
    let sine = x87_load32(sin_bits);
    let magnitude = x87_spill32(sine.abs());
    let epsilon = x87_load32(e.mem.u32(SINE_EPSILON));
    let scale = if epsilon > magnitude {
        1.0
    } else {
        x87_div(sine, x87_m32(angle_bits))
    };
    let k = x87_spill32(scale);
    let vz = x87_mul(x87_load32(e.mem.u32(q.wrapping_add(0xc))), k);
    let vy = x87_mul(k, x87_m32(e.mem.u32(q.wrapping_add(8))));
    let vx = x87_mul(k, x87_m32(e.mem.u32(q.wrapping_add(4))));
    let w_f = f32::from_bits(x87_quiet_bits(cos_bits));
    let x_f = f32::from_bits(x87_store32(x87_spill32(vx)));
    let y_f = f32::from_bits(x87_store32(x87_spill32(vy)));
    let z_f = f32::from_bits(x87_store32(x87_spill32(vz)));
    typed_call!(
        crate::anim_keys::FAMILY,
        0x00a6_db50,
        crate::anim_keys::quaternion::from_floats(
            e,
            Ptr::<NiQuaternion>::new(result.addr()),
            w_f,
            x_f,
            y_f,
            z_f,
        )
    );
    result
}

/// Constructs an `NiTriStripsDynamicData` object, forwarding its base arguments and storing active
/// vertex and triangle counts.
// Typed from 00a92340
#[allow(clippy::too_many_arguments)]
pub fn tri_strips_dynamic_data_construct(
    e: &mut Engine,
    this: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: u32,
    word_7: u32,
    word_8: u32,
    word_9: u32,
    word_10: u32,
    word_11: u32,
    vertices: u16,
    triangles: u16,
) -> Ptr {
    const TRI_STRIPS_DYNAMIC_DATA_VTABLE: u32 = 0x0109_fc54;
    typed_call!(
        crate::geometry::FAMILY,
        0x00a7_5dc0,
        crate::geometry::nimain_objects::tri_strips_data_construct(
            e, this, word_1, word_2, word_3, word_4, word_5, word_6, word_7, word_8, word_9,
            word_10, word_11,
        )
    );
    e.mem.set_u16(this.addr().wrapping_add(0x52), triangles);
    e.mem.set_u32(this.addr(), TRI_STRIPS_DYNAMIC_DATA_VTABLE);
    e.mem.set_u16(this.addr().wrapping_add(0x50), vertices);
    this
}

fn release_renderer_data_ref(e: &mut Engine, this: u32) -> bool {
    let object = e.mem.u32(this.wrapping_add(0x90));
    if object == 0 {
        return false;
    }
    if e.call(IMPORT_INTERLOCKED_DECREMENT, &[object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, 4, &[]);
    }
    true
}

/// Destructs an `NiPersistentSrcTextureRendererData` instance, releasing its reference at `+0x90`,
/// freeing its pixel buffer at `+0x60`, and chaining to `NiObject::~NiObject`.
// Typed from 00a98240
pub fn persistent_src_renderer_data_destruct(e: &mut Engine, this: u32) {
    const RENDERER_DATA_VTABLE: u32 = 0x010a_080c;
    const PERSISTENT_SRC_VTABLE: u32 = 0x010a_08ac;
    e.mem.set_u32(this, PERSISTENT_SRC_VTABLE);
    if release_renderer_data_ref(e, this) {
        e.mem.set_u32(this.wrapping_add(0x90), 0);
    }
    let buffer = e.mem.u32(this.wrapping_add(0x60));
    if buffer != 0 {
        typed_call!(
            FAMILY,
            0x00aa_10f0,
            crate::dispatch::object_callbacks::release(e, Ptr::new(buffer))
        );
        e.mem.set_u32(this.wrapping_add(0x6c), 0);
        e.mem.set_u32(this.wrapping_add(0x68), 0);
        e.mem.set_u32(this.wrapping_add(0x64), 0);
        e.mem.set_u32(this.wrapping_add(0x60), 0);
    }
    release_renderer_data_ref(e, this);
    e.mem.set_u32(this, RENDERER_DATA_VTABLE);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3d0,
        crate::nimain::object::destruct(e, Ptr::<NiObject>::new(this))
    );
}

/// Loads `NiIntegersExtraData` / `NiFloatsExtraData` from an `NiStream`: loads base extra data,
/// reads the 32-bit element count, and allocates/reads the element array when non-empty.
// Typed from 00a99a90
pub fn array_extra_data_load_binary(e: &mut Engine, this: u32, stream: u32) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b4a0,
        crate::nimain::extra_data::load_binary(e, Ptr::new(this), Ptr::new(stream))
    );
    ni_stream_read_raw(e, stream, this.wrapping_add(0xc), 4, 4);
    let count = e.mem.u32(this.wrapping_add(0xc));
    if count == 0 {
        e.mem.set_u32(this.wrapping_add(0x10), 0);
        return;
    }
    let size = count.wrapping_mul(4);
    let values = typed_call!(
        FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, size)
    )
    .addr();
    e.mem.set_u32(this.wrapping_add(0x10), values);
    ni_stream_read_raw(e, stream, values, size, 4);
}

/// Removes the entry matching `*key` from an `NiTMapBase` hash map, invoking virtual slot `+8` to
/// free the node and decrementing the entry count.
// Typed from 00aa0250
pub fn ni_t_map_remove_at(e: &mut Engine, this: Ptr, key: Ptr) -> bool {
    let at = this.addr();
    let wanted = e.mem.u32(key.addr());
    let buckets = e.mem.u32(at.wrapping_add(0x4));
    let index = wanted % buckets;
    let table = e.mem.u32(at.wrapping_add(0x8));
    let mut link = table.wrapping_add(index.wrapping_mul(4));
    let mut item = e.mem.u32(link);
    while item != 0 {
        if e.mem.u32(item.wrapping_add(4)) == wanted {
            let next = e.mem.u32(item);
            e.mem.set_u32(link, next);
            e.vcall(at, 0x8, &args![item]);
            let count = e.mem.u32(at.wrapping_add(0xc)).wrapping_sub(1);
            e.mem.set_u32(at.wrapping_add(0xc), count);
            return true;
        }
        link = item;
        item = e.mem.u32(item);
    }
    false
}

fn ni_allocator_object(e: &Engine) -> u32 {
    const ALLOCATOR_REFERENCE: u32 = 0x011f_6080;
    let reference = e.mem.u32(ALLOCATOR_REFERENCE);
    e.mem.u32(reference)
}

fn ni_allocator_resize(e: &mut Engine, block: Ptr, size: u32, second: u32, codes: [u32; 3]) -> Ptr {
    let [release_code, allocate_code, reallocate_code] = codes;
    if size == 0 && !block.is_null() {
        let object = ni_allocator_object(e);
        e.vcall(object, 0x14, &args![block, release_code, 0xffff_ffffu32]);
        return Ptr::NULL;
    }
    if size != 0 && !block.is_null() {
        let object = ni_allocator_object(e);
        return e.with_stack(8, |e, locals| {
            let a = locals.addr();
            e.mem.set_u32(a, size);
            e.mem.set_u32(a.wrapping_add(4), second);
            e.vcall(
                object,
                0x18,
                &args![
                    block,
                    a,
                    a.wrapping_add(4),
                    reallocate_code,
                    0u32,
                    0xffff_ffffu32,
                    0u32,
                    0xffff_ffffu32,
                    0u32,
                ],
            )
            .ptr()
        });
    }
    let requested = if size == 0 { 1 } else { size };
    let object = ni_allocator_object(e);
    e.with_stack(8, |e, locals| {
        let a = locals.addr();
        e.mem.set_u32(a, requested);
        e.mem.set_u32(a.wrapping_add(4), second);
        e.vcall(
            object,
            0x10,
            &args![
                a,
                a.wrapping_add(4),
                allocate_code,
                0u32,
                0u32,
                0xffff_ffffu32,
                0u32,
            ],
        )
        .ptr()
    })
}

/// Reallocates, frees, or allocates a block via the global Gamebryo allocator with alignment 4.
// Typed from 00aa11b0
pub fn ni_realloc_default(e: &mut Engine, block: Ptr, size: u32) -> Ptr {
    ni_allocator_resize(e, block, size, 4, [0xf, 0xb, 0xc])
}

/// Reallocates, frees, or allocates a block via the global Gamebryo allocator with caller-supplied
/// alignment/second word.
// Typed from 00aa1250
pub fn ni_realloc_aligned(e: &mut Engine, block: Ptr, size: u32, second: u32) -> Ptr {
    ni_allocator_resize(e, block, size, second, [0x10, 0xd, 0xe])
}

/// Returns elapsed seconds since first invocation using `QueryPerformanceCounter` and x87 division.
// Typed from 00aa12f0
pub fn ni_get_current_time_in_sec(e: &mut Engine) -> f32 {
    const TIMER_FIRST_CALL: u32 = 0x011a_c222;
    const TIMER_START: u32 = 0x011f_6068;
    const TIMER_FREQUENCY: u32 = 0x011f_6070;

    if e.mem.u8(TIMER_FIRST_CALL) != 0 {
        e.call(IMPORT_QUERY_PERFORMANCE_FREQUENCY, &args![TIMER_FREQUENCY]);
        e.call(IMPORT_QUERY_PERFORMANCE_COUNTER, &args![TIMER_START]);
        e.mem.set_u8(TIMER_FIRST_CALL, 0);
    }
    let now = e.with_stack(8, |e, counter| {
        e.call(IMPORT_QUERY_PERFORMANCE_COUNTER, &args![counter]);
        e.mem.u64(counter.addr())
    });
    let elapsed = now.wrapping_sub(e.mem.u64(TIMER_START)) as i64;
    let frequency = e.mem.u64(TIMER_FREQUENCY) as i64;
    use engine_core::units::crt::cvt::fild64;
    let quotient = engine_core::x87::x87_fdiv(fild64(elapsed), fild64(frequency));
    x87_quiet(f32::from_bits(quotient.store32()))
}

/// Searches outward in both directions from `m_pkDeallocChunk` to locate the chunk owning
/// `address`.
// Typed from 00aa34b0
pub fn fixed_allocator_find_chunk(e: &mut Engine, this: u32, address: u32) -> u32 {
    let mut down = e.mem.u32(this.wrapping_add(0x18));
    let first = e.mem.u32(this.wrapping_add(8));
    let span = u32::from(e.mem.u8(this.wrapping_add(4))).wrapping_mul(e.mem.u32(this));
    let count = e.mem.u32(this.wrapping_add(0xc));
    let end = first.wrapping_add(count.wrapping_mul(8));
    let mut up = down.wrapping_add(8);
    if up == end {
        up = 0;
    }
    let holds = |e: &Engine, chunk: u32| {
        let data = e.mem.u32(chunk);
        data <= address && address < data.wrapping_add(span)
    };
    loop {
        if down != 0 {
            if holds(e, down) {
                return down;
            }
            if down == first {
                down = 0;
                if up == 0 {
                    return 0;
                }
            } else {
                down = down.wrapping_sub(8);
            }
        }
        if up == 0 {
            continue;
        }
        if holds(e, up) {
            return up;
        }
        up = up.wrapping_add(8);
        if up == end {
            up = 0;
            if down == 0 {
                return 0;
            }
        }
    }
}

fn fixed_allocator_reserve_chunks(e: &mut Engine, this: u32, needed: u32) {
    if needed > e.mem.u32(this.wrapping_add(0x10)) {
        let chunks = e.mem.u32(this.wrapping_add(8));
        let grown = typed_call!(
            FAMILY,
            0x00aa_11b0,
            ni_realloc_default(e, Ptr::new(chunks), needed.wrapping_mul(8))
        )
        .addr();
        e.mem.set_u32(this.wrapping_add(8), grown);
        e.mem.set_u32(this.wrapping_add(0x10), needed);
    }
}

/// Allocates a fixed-size block from an `NiFixedAllocator` under its critical section, growing the
/// chunk array and adding a fresh chunk when all existing chunks are full.
// Typed from 00aa35a0
pub fn fixed_allocator_allocate(e: &mut Engine, this: u32) -> u32 {
    let section = this.wrapping_add(0x80);
    e.call(IMPORT_ENTER_CRITICAL_SECTION, &[section]);
    let current = e.mem.u32(this.wrapping_add(0x14));
    if current != 0 && e.mem.u8(current.wrapping_add(5)) == 0 {
        e.mem.set_u32(this.wrapping_add(0x14), 0);
    }
    let empty = e.mem.u32(this.wrapping_add(0x1c));
    if empty != 0 {
        e.mem.set_u32(this.wrapping_add(0x14), empty);
        e.mem.set_u32(this.wrapping_add(0x1c), 0);
    }
    if e.mem.u32(this.wrapping_add(0x14)) == 0 {
        let count = e.mem.u32(this.wrapping_add(0xc));
        let mut index = 0u32;
        while index < count {
            let chunk = e
                .mem
                .u32(this.wrapping_add(8))
                .wrapping_add(index.wrapping_mul(8));
            if e.mem.u8(chunk.wrapping_add(5)) != 0 {
                e.mem.set_u32(this.wrapping_add(0x14), chunk);
                break;
            }
            index = index.wrapping_add(1);
        }
        if e.mem.u32(this.wrapping_add(0x14)) == 0 {
            fixed_allocator_reserve_chunks(e, this, count.wrapping_add(1));
            let blocks = e.mem.u8(this.wrapping_add(4));
            let block_size = e.mem.u32(this);
            let data = typed_call!(
                FAMILY,
                0x00aa_1130,
                crate::dispatch::object_callbacks::initialize_allocate_second_slot(
                    e,
                    u32::from(blocks).wrapping_mul(block_size),
                    4u32,
                )
            )
            .addr();
            let mut next = 0u8;
            let mut at = data;
            while next != blocks {
                next = next.wrapping_add(1);
                e.mem.set_u8(at, next);
                at = at.wrapping_add(block_size);
            }
            let slot = e.mem.u32(this.wrapping_add(0xc));
            fixed_allocator_reserve_chunks(e, this, slot.wrapping_add(1));
            let chunks = e.mem.u32(this.wrapping_add(8));
            let chunk = chunks.wrapping_add(slot.wrapping_mul(8));
            e.mem.set_u32(chunk, data);
            e.mem.set_u8(chunk.wrapping_add(4), 0);
            e.mem.set_u8(chunk.wrapping_add(5), blocks);
            let count = e.mem.u32(this.wrapping_add(0xc)).wrapping_add(1);
            e.mem.set_u32(this.wrapping_add(0xc), count);
            let chunks = e.mem.u32(this.wrapping_add(8));
            let last = chunks.wrapping_add(count.wrapping_mul(8)).wrapping_sub(8);
            e.mem.set_u32(this.wrapping_add(0x14), last);
            e.mem.set_u32(this.wrapping_add(0x18), chunks);
        }
    }
    let chunk = e.mem.u32(this.wrapping_add(0x14));
    let available = e.mem.u8(chunk.wrapping_add(5));
    if available == 0 {
        e.call(IMPORT_LEAVE_CRITICAL_SECTION, &[section]);
        return 0;
    }
    let block = u32::from(e.mem.u8(chunk.wrapping_add(4)))
        .wrapping_mul(e.mem.u32(this))
        .wrapping_add(e.mem.u32(chunk));
    let next = e.mem.u8(block);
    e.mem.set_u8(chunk.wrapping_add(4), next);
    e.mem
        .set_u8(chunk.wrapping_add(5), available.wrapping_sub(1));
    e.call(IMPORT_LEAVE_CRITICAL_SECTION, &[section]);
    block
}

/// Returns `block` to the deallocation chunk of `NiFixedAllocator`, freeing a redundant empty
/// chunk when two chunks are completely empty.
// Typed from 00aa36f0
pub fn fixed_allocator_deallocate(e: &mut Engine, this: u32, block: u32) {
    let chunk = e.mem.u32(this.wrapping_add(0x18));
    let first_free = e.mem.u8(chunk.wrapping_add(4));
    let block_size = e.mem.u32(this);
    e.mem.set_u8(block, first_free);
    let index = block.wrapping_sub(e.mem.u32(chunk)) / block_size;
    let available = e.mem.u8(chunk.wrapping_add(5)).wrapping_add(1);
    e.mem.set_u8(chunk.wrapping_add(5), available);
    e.mem.set_u8(chunk.wrapping_add(4), low_u8(index));
    let mut chunk = e.mem.u32(this.wrapping_add(0x18));
    if e.mem.u8(chunk.wrapping_add(5)) != e.mem.u8(this.wrapping_add(4)) {
        return;
    }
    let empty = e.mem.u32(this.wrapping_add(0x1c));
    if empty != 0 {
        let count = e.mem.u32(this.wrapping_add(0xc));
        let last = e
            .mem
            .u32(this.wrapping_add(8))
            .wrapping_add(count.wrapping_mul(8))
            .wrapping_sub(8);
        if last == chunk {
            e.mem.set_u32(this.wrapping_add(0x18), empty);
        } else if last != empty {
            typed_call!(
                FAMILY,
                0x00aa_3530,
                crate::dispatch::methods::get_offset_4(e, empty, last)
            );
        }
        let data = e.mem.u32(last);
        typed_call!(
            FAMILY,
            0x00aa_1190,
            crate::dispatch::object_callbacks::release_4(e, Ptr::new(data))
        );
        chunk = e.mem.u32(this.wrapping_add(0x18));
        let count = e.mem.u32(this.wrapping_add(0xc)).wrapping_sub(1);
        e.mem.set_u32(this.wrapping_add(0xc), count);
        e.mem.set_u32(this.wrapping_add(0x14), chunk);
    }
    e.mem.set_u32(this.wrapping_add(0x1c), chunk);
}

/// Constructs the global `MemoryManager` singleton, checks available pagefile memory, and runs
/// heap and scrap-heap initialization.
// Typed from 00aa3880
pub fn memory_manager_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const SCRAP_HEAP_MAP_VTABLE: u32 = 0x010a_25f8;
    const NOT_ENOUGH_MEMORY_TEXT: u32 = 0x010a_2590;
    const MEMORY_ERROR_CAPTION: u32 = 0x010a_2580;
    const SCRAP_HEAP_SET_UP: u32 = 0x00aa_58d0;

    let at = this.addr();
    e.mem.set_u8(at, 0);
    e.mem.set_u16(at.wrapping_add(2), 0);
    e.mem.set_u16(at.wrapping_add(4), 0);
    e.mem.set_u32(at.wrapping_add(8), 0);
    typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_47e0,
        crate::bs_core::heap_lookup::fn_00aa47e0(e, Ptr::new(at.wrapping_add(0x114)), 0x25u32)
    );
    e.mem.set_u32(at.wrapping_add(0x114), SCRAP_HEAP_MAP_VTABLE);
    e.mem.set_u32(at.wrapping_add(0x124), 0);
    e.mem.set_u8(at.wrapping_add(0x128), 1);
    e.mem.set_u8(at.wrapping_add(0x129), 1);
    e.mem.set_u32(at.wrapping_add(0x12c), 0);
    e.mem.set_u32(at.wrapping_add(0x130), 0);
    e.mem.set_u32(at.wrapping_add(0x134), 0);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, at.wrapping_add(0xc), 0u32, 0x108u32)
    );
    let low_on_memory = e.with_stack(0x40, |e, status| {
        e.mem.set_u32(status.addr(), 0x40);
        let ok = e.call(IMPORT_GLOBAL_MEMORY_STATUS_EX, &args![status]).u32() != 0;
        ok && e.mem.u64(status.addr().wrapping_add(0x20)) < 0x2000_0000
    });
    if low_on_memory {
        e.call(
            IMPORT_MESSAGE_BOX_A,
            &args![0u32, NOT_ENOUGH_MEMORY_TEXT, MEMORY_ERROR_CAPTION, 0x10u32],
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_cec5,
            crate::crt::glue::exit(e, 0u32)
        );
    }
    typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_39c0,
        crate::bs_core::memorymanager::memory_manager_initialize(e, this.cast())
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_6690,
        crate::save::misc_small::fn_00866690(e, this)
    );
    e.call(SCRAP_HEAP_SET_UP, &[]);
    this
}

fn heap_report_message(e: &mut Engine, text: u32) {
    const MESSAGE_HANDLER: u32 = 0x011f_6388;
    let handler = e.mem.u32(MESSAGE_HANDLER);
    e.vcall(handler, 0x14, &args![2u32, text, 0u32, 0u32, 0u32]);
}

/// Walks an `AbstractHeap` free list from `*list`, tallying count, largest block, and total free
/// bytes, and emits diagnostic messages when the global message handler is installed.
// Typed from 00aa9760
pub fn abstract_heap_report_free_list(e: &mut Engine, _this: u32, size: u32, list: u32) {
    const MESSAGE_HANDLER: u32 = 0x011f_6388;
    const CHECKING_LIST_FORMAT: u32 = 0x010a_2a78;
    const LIST_TOTALS_FORMAT: u32 = 0x010a_2aa8;
    if e.mem.u32(MESSAGE_HANDLER) == 0 {
        return;
    }
    let mut count = 0u32;
    let mut largest = 0u32;
    let mut total = 0u32;
    e.with_stack(0x100, |e, text| {
        let text = text.addr();
        typed_call!(
            crate::crt::FAMILY, 0x0040_6d00,
            crate::crt::game_wrappers::sprintf_s(e, &args![text, 0x100u32, CHECKING_LIST_FORMAT, size]);
            words text, 0x100u32, CHECKING_LIST_FORMAT, size
        );
        heap_report_message(e, text);
        if list != 0 {
            let mut block = e.mem.u32(list);
            while block != 0 {
                count = count.wrapping_add(1);
                let length = e.mem.u32(block.wrapping_add(4)) & 0x0fff_ffff;
                total = total.wrapping_add(length);
                if length > largest {
                    largest = length;
                }
                let length = e.mem.u32(block.wrapping_add(4)) & 0x0fff_ffff;
                block = block.wrapping_add(length).wrapping_add(8);
            }
        }
        let available = e.with_stack(0x20, |e, status| {
            e.call(IMPORT_GLOBAL_MEMORY_STATUS, &[status.addr()]);
            e.mem.u32(status.addr().wrapping_add(0xc))
        });
        typed_call!(
            crate::crt::FAMILY, 0x0040_6d00,
            crate::crt::game_wrappers::sprintf_s(e, &args![text, 0x100u32, LIST_TOTALS_FORMAT, count, largest, total, available]);
            words text, 0x100u32, LIST_TOTALS_FORMAT, count, largest, total, available
        );
        heap_report_message(e, text);
    });
}

/// Merges two adjacent free `AbstractHeap` blocks (`first` followed by `second`) into `first` and
/// re-inserts the combined block on its free list.
// Typed from 00aa9970
pub fn abstract_heap_merge_blocks(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    const BLOCK_SIZE_MASK: u32 = 0x0fff_ffff;
    const BLOCK_FLAGS_MASK: u32 = 0xf000_0000;
    const BLOCK_NOT_COMMITTED: u32 = 0x2000_0000;

    let heap = this.addr();
    let (first_at, second_at) = (first.addr(), second.addr());
    typed_call!(
        FAMILY,
        0x00aa_a660,
        super::unplaced_b_g4_a::fn_00aaa660(e, this, first)
    );
    typed_call!(
        FAMILY,
        0x00aa_a660,
        super::unplaced_b_g4_a::fn_00aaa660(e, this, second)
    );
    if e.mem.u32(second_at.wrapping_add(4)) & BLOCK_NOT_COMMITTED != 0 {
        let flags = e.mem.u32(first_at.wrapping_add(4));
        e.mem
            .set_u32(first_at.wrapping_add(4), flags | BLOCK_NOT_COMMITTED);
    }
    let first_size = e.mem.u32(first_at.wrapping_add(4)) & BLOCK_SIZE_MASK;
    let second_size = e.mem.u32(second_at.wrapping_add(4)) & BLOCK_SIZE_MASK;
    let flags = e.mem.u32(first_at.wrapping_add(4)) & BLOCK_FLAGS_MASK;
    let joined = first_size.wrapping_add(second_size).wrapping_add(8) | flags;
    e.mem.set_u32(first_at.wrapping_add(4), joined);
    if second_at == e.mem.u32(heap.wrapping_add(0x3c)) {
        e.mem.set_u32(heap.wrapping_add(0x3c), first_at);
    } else {
        let size = e.mem.u32(second_at.wrapping_add(4)) & BLOCK_SIZE_MASK;
        let after = second_at.wrapping_add(size).wrapping_add(8);
        e.mem.set_u32(after, first_at);
    }
    let blocks = e.mem.u32(heap.wrapping_add(0x34)).wrapping_sub(1);
    e.mem.set_u32(heap.wrapping_add(0x34), blocks);
    typed_call!(
        FAMILY,
        0x00aa_9d30,
        super::unplaced_b_g4_a::fn_00aa9d30(e, this, first)
    );
}

/// Coalesces a free `AbstractHeap` block with all adjacent preceding and succeeding free blocks,
/// then trims free tail blocks.
// Typed from 00aa9bd0
pub fn abstract_heap_coalesce_block(e: &mut Engine, this: Ptr, block: Ptr) {
    const BLOCK_SIZE_MASK: u32 = 0x0fff_ffff;
    const BLOCK_FREE: u32 = 0x4000_0000;

    let heap = this.addr();
    let mut current = block.addr();
    if current != 0 {
        loop {
            let previous = e.mem.u32(current);
            if previous == 0 || e.mem.u32(previous.wrapping_add(4)) & BLOCK_FREE == 0 {
                break;
            }
            typed_call!(
                FAMILY,
                0x00aa_9970,
                abstract_heap_merge_blocks(e, this, Ptr::new(previous), Ptr::new(current))
            );
            current = previous;
        }
    }
    if current != 0 {
        while current != e.mem.u32(heap.wrapping_add(0x3c)) {
            let size = e.mem.u32(current.wrapping_add(4)) & BLOCK_SIZE_MASK;
            if e.mem.u32(current.wrapping_add(size).wrapping_add(0xc)) & BLOCK_FREE == 0 {
                break;
            }
            let size = e.mem.u32(current.wrapping_add(4)) & BLOCK_SIZE_MASK;
            let next = current.wrapping_add(size).wrapping_add(8);
            typed_call!(
                FAMILY,
                0x00aa_9970,
                abstract_heap_merge_blocks(e, this, Ptr::new(current), Ptr::new(next))
            );
        }
    }
    typed_call!(
        FAMILY,
        0x00aa_9a70,
        crate::dispatch::object_callbacks::abstract_heap_update_free_list_remove(e, this)
    );
}

/// Registers all 62 native functions of `unplaced-b-009` and `unplaced-b-010`.
#[rustfmt::skip]
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        // unplaced-b-009 (31 functions)
        entry!(0x0085_2740, save_load_copy_done(u32, u32)),
        entry!(0x0085_28d0, map_delete_values_and_empty(Ptr)),
        entry!(0x0086_4280, large_array_set_size(Ptr, u32)),
        entry!(0x008e_ea60, vcall_slot_218(Ptr) -> Ret),
        entry!(0x0097_e4b0, combat_controller_update(Ptr)),
        entry!(0x009a_0260, combat_state_check_movement_point(Ptr, Ptr, u32, u8, u8) -> Ret),
        entry!(0x009d_9ec0, assign_pointer_b0(Ptr, Ptr) -> Ret),
        entry!(0x00a1_1e10, pointer_list_remove_pos(Ptr<NiTPointerList>, Ptr) -> u32),
        entry!(0x00a1_1fa0, pointer_list_remove_tail(Ptr<NiTPointerList>) -> u32),
        entry!(0x00a2_2660, controls_construct(u32, u32) -> u32),
        entry!(0x00a2_2cb0, interface_language_index() -> i32),
        entry!(0x00a2_2e10, controls_save_bindings(u32)),
        entry!(0x00a2_2ef0, controls_load_bindings(u32)),
        entry!(0x00a2_32d0, joystick_object_mask_bit(Ptr, i32, u32) -> u32),
        entry!(0x00a2_3490, joystick_axis_mask_bit(Ptr, i32, u32) -> u32),
        entry!(0x00a2_35f0, joystick_bound_hat_key(Ptr, i32, i32) -> i32),
        entry!(0x00a2_36f0, joystick_set_range(Ptr, i32, u32, u32) -> u32),
        entry!(0x00a2_3820, controls_read_keyboard_event(Ptr, Ptr) -> u32),
        entry!(0x00a2_38a0, controls_translate_key_code(u32, i32, i32) -> u32),
        entry!(0x00a2_3c00, controls_recreate_mouse(Ptr, u8)),
        entry!(0x00a2_4830, controls_enum_joystick_callback(Ptr, Ptr) -> u32),
        entry!(0x00a2_4a30, controls_enum_object_callback(Ptr, Ptr) -> u32),
        entry!(0x00a2_4b70, controls_reset_bindings(Ptr, i32)),
        entry!(0x00a2_4eb0, controls_unbind_key(Ptr, i32, u32)),
        entry!(0x00a2_4fc0, controls_swap_bind_key(Ptr, i32, i32, u8) -> bool),
        entry!(0x00a2_5180, controls_assign_key(Ptr, i32, i32, u8)),
        entry!(0x00a2_51e0, controls_poll_rebind(Ptr, i32) -> bool),
        entry!(0x00a2_52d0, controls_set_joysticks_enabled(Ptr, u8)),
        entry!(0x00a2_9580, bool_key_load_binary(Ptr, Ptr)),
        entry!(0x00a2_95f0, bool_key_save_binary(Ptr, Ptr)),
        entry!(0x00a3_05e0, fixed_string_equals_cstr(Ptr, Ptr) -> bool),
        // unplaced-b-010 (31 functions)
        entry!(0x00a5_b270, global_string_hash(Ptr, u32) -> u32),
        entry!(0x00a5_b300, global_string_table_find(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00a5_b3c0, global_string_table_free_unused(Ptr)),
        entry!(0x00a5_b470, global_string_table_destruct(Ptr)),
        entry!(0x00a5_b530, global_string_table_construct(Ptr) -> Ptr),
        entry!(0x00a6_2030, texture_palette_clear_all()),
        entry!(0x00a6_4470, ni_block_holder_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x00a6_44a0, fixed_string_array_free(Ptr)),
        entry!(0x00a7_2330, agd_stream_component_sizes(u32, u32, u32, u32)),
        entry!(0x00a7_2440, agd_data_block_is_equal(u32, u32) -> bool),
        entry!(0x00a8_13c0, init_sin_cos_tables()),
        entry!(0x00a8_4810, skin_build_vertex_weights(u32, u32, u32) -> u32),
        entry!(0x00a8_4980, skin_partition_make_partitions(u32, u32, u32, u32, u32, u32, u32, u32, u32) -> bool),
        entry!(0x00a8_5510, noop_8_words(u32, u32, u32, u32, u32, u32, u32, u32, u32)),
        entry!(0x00a8_55f0, skin_instance_deform(Ptr, u32, u32, u32, u32, u32, u32, u32, u32)),
        entry!(0x00a8_6280, compare_string_ptrs(u32, u32) -> i32),
        entry!(0x00a8_8970, quaternion_exp(Ptr, Ptr) -> Ptr),
        entry!(0x00a9_2340, tri_strips_dynamic_data_construct(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u16, u16) -> Ptr),
        entry!(0x00a9_8240, persistent_src_renderer_data_destruct(u32)),
        entry!(0x00a9_9a90, array_extra_data_load_binary(u32, u32)),
        entry!(0x00aa_0250, ni_t_map_remove_at(Ptr, Ptr) -> bool),
        entry!(0x00aa_11b0, ni_realloc_default(Ptr, u32) -> Ptr),
        entry!(0x00aa_1250, ni_realloc_aligned(Ptr, u32, u32) -> Ptr),
        entry!(0x00aa_12f0, ni_get_current_time_in_sec() -> f32),
        entry!(0x00aa_34b0, fixed_allocator_find_chunk(u32, u32) -> u32),
        entry!(0x00aa_35a0, fixed_allocator_allocate(u32) -> u32),
        entry!(0x00aa_36f0, fixed_allocator_deallocate(u32, u32)),
        entry!(0x00aa_3880, memory_manager_construct(Ptr) -> Ptr),
        entry!(0x00aa_9760, abstract_heap_report_free_list(u32, u32, u32)),
        entry!(0x00aa_9970, abstract_heap_merge_blocks(Ptr, Ptr, Ptr)),
        entry!(0x00aa_9bd0, abstract_heap_coalesce_block(Ptr, Ptr)),
    ]
}
