//! Differential tests for batch ai-059 (13 addresses), each typed function against its
//! translation in `engine-fallout-ai`.
//!
//! Only the `leaf` family is named: the leaf memory readers run direct. Every other calle
//! — including `ai`-family members, whose own dependency chains (forms, extra_data, …)
//! are not set up here — goes by address (`goes_by_address`) with a double registered in
//! the setup, so the comparison checks the call words and the memory the function itself
//! reads and writes.
//!
//! Self-recursive calls (`009f2ea0`, `0096a970`) are kept out of the generated cases: the
//! setups choose inputs that return before the recursive step.
//!
//! Target module: `engine_typed::ai::ai_059`.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf::LEAVES;
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::ai::ai_059 as target;

// ---- Shared world constants ------------------------------------------------------------

/// The player character global (`PlayerCharacter*`).
const PLAYER_GLOBAL: u32 = 0x011d_ea3c;
/// The global object `0042ce10` is called on (patrol package code).
const PATROL_GLOBAL_OBJECT: u32 = 0x011d_df38;
/// A global `NiPoint3` the player-mover code copies to clear a point.
const UNSET_POINT_GLOBAL: u32 = 0x011f_426c;
/// `0.0` (`double`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// `pi / 4` (`double`).
const QUARTER_PI_DOUBLE: u32 = 0x0103_b100;
/// `pi / 2` (`double`).
const HALF_PI_DOUBLE: u32 = 0x0103_0f38;
/// `32.0` (`double`).
const THIRTY_TWO_DOUBLE: u32 = 0x0102_f070;

/// `PatrolActorPackageData` field offsets (Xbox PDB).
const PATROL_E_STATE: u32 = 0x04;
const PATROL_F_CURRENT_TIME_AT_REFERENCE: u32 = 0x08;
const PATROL_B_PATROL_DIRECTION: u32 = 0x0c;
const PATROL_P_ACTOR: u32 = 0x10;
const PATROL_P_PACKAGE: u32 = 0x14;
const PATROL_P_PACKAGE_DATA: u32 = 0x18;
const PATROL_REFERENCES: u32 = 0x1c;
const PATROL_B_CIRCULAR_ARRAY: u32 = 0x2c;
const PATROL_I_LOOP_AROUND_INDEX: u32 = 0x30;
const PATROL_I_CURRENT_REFERENCE: u32 = 0x34;

/// `ProcessArray` table offsets.
const PROCESS_ARRAY_HEADS: u32 = 0x10;
const PROCESS_ARRAY_TAILS: u32 = 0x20;
const PROCESS_ARRAY_NEXT_UPDATE: u32 = 0x30;

/// Map the exe data pages the functions read as globals.
fn map_data_pages(e: &mut Engine) {
    for page in [
        0x0101_2000, // ZERO_DOUBLE
        0x0102_f000, // THIRTY_TWO_DOUBLE
        0x0103_0000, // HALF_PI_DOUBLE
        0x0103_b000, // QUARTER_PI_DOUBLE
        0x011d_d000, // PATROL_GLOBALS_PAGE
        0x011d_e000, // PLAYER_GLOBAL, PATROL_GLOBAL_OBJECT
        0x011f_4000, // UNSET_POINT_GLOBAL
        0x0118_3000, // FORM_TYPE_DESCRIPTOR, PACKAGE_TYPE_DESCRIPTOR
    ] {
        e.map(page, 0x1000);
    }
    e.set_global::<f64>(ZERO_DOUBLE, 0.0);
    e.set_global::<f64>(QUARTER_PI_DOUBLE, core::f64::consts::FRAC_PI_4);
    e.set_global::<f64>(HALF_PI_DOUBLE, core::f64::consts::FRAC_PI_2);
    e.set_global::<f64>(THIRTY_TWO_DOUBLE, 32.0);
}

/// A vtable with a stand-in function at every slot up to `max_slot`, each answering
/// `Ret::default()` unless overridden.
fn vtable(e: &mut Engine, table: u32, max_slot: u32, base: u32) {
    for slot in (0..=max_slot).step_by(4) {
        let fn_addr = base + slot;
        e.mem.set_u32(table + slot, fn_addr);
        e.register_double(fn_addr, |_, _| Ret::default());
    }
}

/// Set one vtable slot to a specific stand-in that answers `eax`.
fn set_slot_answer(e: &mut Engine, table: u32, slot: u32, base: u32, eax: u32) {
    let fn_addr = base + slot;
    e.mem.set_u32(table + slot, fn_addr);
    e.register_double(fn_addr, move |_, _| Ret {
        eax,
        ..Ret::default()
    });
}

/// Stub every address in `calls` with a default double, except those in `skip`.
fn stub_calls(e: &mut Engine, calls: &[u32], skip: &[u32]) {
    for &addr in calls {
        if !skip.contains(&addr) {
            e.register_double(addr, |_, _| Ret::default());
        }
    }
}

// ---- 009bb8a0: muzzle_flash_update_light ------------------------------------------------

/// The callees `muzzle_flash_update_light` makes outside the `leaf` family.
const MUZZLE_FLASH_CALLS: &[u32] = &[
    0x0045_0b80, // multibound::getters::shadow_scene_node
    0x00b5_b4a0, // scene_node::lists::get_light
    0x00b5_c940, // scene_node::lists::add_light
    0x0050_dd20, // forms::methods::update_after_change
];

#[test]
fn muzzle_flash_update_light() {
    Diff::new(entry!(0x009b_b8a0, target::muzzle_flash_update_light(Ptr)))
        .family(&LEAVES)
        .goes_by_address(MUZZLE_FLASH_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            map_data_pages(e);
            let this = e.mem.alloc(0x20);
            let light = e.mem.alloc(0x100);
            // bEnabled varies with the case; spLight (+0x10) holds the light pointer.
            e.mem.set_u8(this, case.word(0) as u8);
            e.mem.set_u32(this + 0x10, light);
            stub_calls(e, MUZZLE_FLASH_CALLS, &[]);
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- 009f2c30: patrol_actor_package_data_handle_deleted_reference -----------------------

/// The callees `handle_deleted_reference` makes outside the `leaf` family. The `ai`-family
/// members (release, remove, set-current, resume) are stubbed here: their own dependency
/// chains are not set up in this test.
const PATROL_HANDLE_DELETED_CALLS: &[u32] = &[
    0x009f_2b30, // ai::components::patrolpackage_release
    0x006b_f8f0, // ai::methods::bs_simple_array_item_change_remove
    0x0042_ce10, // extra_data::classes::flag_2_of_244
    0x009f_30d0, // ai::combat_groups::patrol_actor_package_data_set_current_reference
    0x009f_31c0, // ai::combat_behavior::patrol_actor_package_data_resume_repeatable_patrol
    0x005d_43c0, // scripts::fields::tesscriptfunctions_member_address_at_44 (extra data)
];

/// Build a `PatrolActorPackageData` at `this` with a references array of `count` elements.
/// The embedded BSSimpleArray at +0x1c has its buffer pointer at +0x04 (this+0x20) and its
/// size at +0x08 (this+0x24). Each element is a reference pointer into `ref_base`.
fn patrol_package_data(e: &mut Engine, this: u32, count: u32, ref_base: u32) {
    let buffer = e.mem.alloc(0x100);
    e.mem.set_u32(this + PATROL_REFERENCES + 0x04, buffer);
    e.mem.set_u32(this + PATROL_REFERENCES + 0x08, count);
    for i in 0..count {
        e.mem.set_u32(buffer + 4 * i, ref_base + 0x100 * i);
    }
}

#[test]
fn patrol_handle_deleted_reference() {
    Diff::new(entry!(
        0x009f_2c30,
        target::patrol_actor_package_data_handle_deleted_reference(Ptr, u32)
    ))
    .family(&LEAVES)
    .goes_by_address(PATROL_HANDLE_DELETED_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        map_data_pages(e);
        let this = e.mem.alloc(0x40);
        let ref_base = e.mem.alloc(0x400);
        let actor = e.mem.alloc(0x200);
        // Actor vtable with slot 0x1f4 (GetPosition) answering a valid point.
        let table = e.mem.alloc(0x400);
        vtable(e, table, 0x400, 0x7000_0000);
        e.mem.set_u32(actor, table);
        let position = e.mem.alloc(0x10);
        set_slot_answer(e, table, 0x1f4, 0x7000_0000, position);
        let count = case.word(0) % 3;
        patrol_package_data(e, this, count, ref_base);
        e.mem.set_u32(this + PATROL_I_CURRENT_REFERENCE, 0);
        // pActor: set for case 1 (exercises the actor path), clear for case 0.
        if case.word(0) == 1 {
            e.mem.set_u32(this + PATROL_P_ACTOR, actor);
        }
        // The global object 0042ce10 is called on: a valid allocated buffer.
        let obj = e.mem.alloc(0x300);
        e.mem.set_u32(PATROL_GLOBAL_OBJECT, obj);
        stub_calls(e, PATROL_HANDLE_DELETED_CALLS, &[]);
        // flag_2_of_244 answers false so the actor path continues.
        e.register_double(0x0042_ce10, |_, _| Ret::default());
        // set_current_reference answers 1 (success) so resume is not reached.
        e.register_double(0x009f_30d0, |_, _| Ret {
            eax: 1,
            ..Ret::default()
        });
        // The reference argument: 0 (no match) or the actor itself.
        let reference = if case.word(1) != 0 { actor } else { 0 };
        vec![this, reference]
    })
    .run()
    .assert_same();
}

// ---- 009f2ea0: patrol_actor_package_data_set_next_reference_for_patrol ------------------

const PATROL_NEXT_REF_CALLS: &[u32] = &[
    0x004f_1540, // dispatch::refs::extra_kind (PATROL_REPEATS)
    0x0042_f3d0, // extra_data::more_setters::patrol_ref_can_be_used_by
    0x009f_30d0, // ai::combat_groups::patrol_actor_package_data_set_current_reference
    0x005d_43c0, // scripts::fields::tesscriptfunctions_member_address_at_44 (extra data)
];

#[test]
fn patrol_set_next_reference_for_patrol() {
    Diff::new(entry!(
        0x009f_2ea0,
        target::patrol_actor_package_data_set_next_reference_for_patrol(Ptr, u32) -> u8
    ))
    .family(&LEAVES)
    .goes_by_address(PATROL_NEXT_REF_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        map_data_pages(e);
        let this = e.mem.alloc(0x40);
        let ref_base = e.mem.alloc(0x400);
        let actor = e.mem.alloc(0x200);
        let count = 1 + case.word(0) % 4;
        patrol_package_data(e, this, count, ref_base);
        // Patrol state fields vary with the case.
        e.mem
            .set_u8(this + PATROL_B_PATROL_DIRECTION, (case.word(0) & 1) as u8);
        e.mem.set_u8(
            this + PATROL_B_CIRCULAR_ARRAY,
            ((case.word(0) >> 1) & 1) as u8,
        );
        e.mem
            .set_u32(this + PATROL_I_CURRENT_REFERENCE, case.word(0) % count);
        e.mem.set_u32(this + PATROL_I_LOOP_AROUND_INDEX, 0);
        e.mem.set_u32(this + PATROL_P_ACTOR, actor);
        // pPackageData: non-null when the case wants a repeating patrol.
        if case.word(0) & 4 != 0 {
            let data = e.mem.alloc(0x20);
            e.mem.set_u32(this + PATROL_P_PACKAGE_DATA, data);
        }
        stub_calls(e, PATROL_NEXT_REF_CALLS, &[]);
        // apply = 0: the function stores the index and returns before SetCurrentReference
        // and before the self-recursive fallback, so neither is reached.
        vec![this, 0u32]
    })
    .run()
    .assert_same();
}

// ---- 009f33d0: patrol_actor_package_data_save_game --------------------------------------

const PATROL_SAVE_CALLS: &[u32] = &[
    0x0086_5e50, // save::savegame_buffer::save_bytes
    0x0086_5df0, // save::refs::save_form_id
    0x0086_5f60, // save::savegame_buffer::save_variable_sized_value
    0x006a_7ad0, // pathing::search::element
];

#[test]
fn patrol_save_game() {
    Diff::new(entry!(
        0x009f_33d0,
        target::patrol_actor_package_data_save_game(Ptr, u32)
    ))
    .family(&LEAVES)
    .goes_by_address(PATROL_SAVE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        map_data_pages(e);
        let this = e.mem.alloc(0x40);
        let buffer = e.mem.alloc(0x100);
        let ref_base = e.mem.alloc(0x400);
        let count = case.word(0) % 4;
        patrol_package_data(e, this, count, ref_base);
        e.mem.set_u32(this + PATROL_E_STATE, case.word(0) % 3);
        // pPackage: a valid allocated form buffer (save_form_id is stubbed, but the
        // pointer must still be mapped for the translation side).
        let package = e.mem.alloc(0x100);
        e.mem.set_u32(this + PATROL_P_PACKAGE, package);
        e.mem
            .set_u32(this + PATROL_I_CURRENT_REFERENCE, count.saturating_sub(1));
        stub_calls(e, PATROL_SAVE_CALLS, &[0x006a_7ad0]);
        // element(array, index) must answer a mapped slot: the draft reads the reference
        // back from it (`e.mem.u32(slot)`). Point it into the references buffer.
        let refs_buffer = e.mem.u32(this + PATROL_REFERENCES + 0x04);
        e.register_double(0x006a_7ad0, move |_, a| Ret {
            eax: refs_buffer.wrapping_add(4u32.wrapping_mul(a[1])),
            ..Ret::default()
        });
        vec![this, buffer]
    })
    .run()
    .assert_same();
}

// ---- 009f34e0: patrol_actor_package_data_load_game --------------------------------------

const PATROL_LOAD_CALLS: &[u32] = &[
    0x0086_4980, // save::load_game_buffer::load_raw
    0x0086_48a0, // save::load_game_buffer::load_form_id
    0x0048_39c0, // forms::tesform::form_by_id
    0x0086_4a60, // save::load_game_buffer::load_variable
    0x006f_2290, // ai::process_tasks::bs_simple_array_tes_object_weap_set_size
    0x006a_7ad0, // pathing::search::element
    0x0086_48e0, // save::load_game_buffer::load_form_id_into
];

/// `__RTDynamicCast` — not converted, called via `e.call`.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;

#[test]
fn patrol_load_game() {
    Diff::new(entry!(
        0x009f_34e0,
        target::patrol_actor_package_data_load_game(Ptr, u32)
    ))
    .family(&LEAVES)
    .goes_by_address(PATROL_LOAD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        map_data_pages(e);
        let this = e.mem.alloc(0x40);
        let buffer = e.mem.alloc(0x100);
        let ref_base = e.mem.alloc(0x400);
        patrol_package_data(e, this, 0, ref_base);
        stub_calls(e, PATROL_LOAD_CALLS, &[0x0086_4a60, 0x006a_7ad0]);
        // __RTDynamicCast: answer the form unchanged.
        e.register_double(DYNAMIC_CAST, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        // load_variable answers 0: no array elements to load, so the element loop and
        // the set_size callee do nothing beyond the call itself.
        e.register_double(0x0086_4a60, |_, _| Ret::default());
        // element answers a mapped slot inside the references buffer.
        let refs_buffer = e.mem.u32(this + PATROL_REFERENCES + 0x04);
        e.register_double(0x006a_7ad0, move |_, a| Ret {
            eax: refs_buffer.wrapping_add(4u32.wrapping_mul(a[1])),
            ..Ret::default()
        });
        vec![this, buffer]
    })
    .run()
    .assert_same();
}

// ---- 009e9e50: player_mover_update ------------------------------------------------------

/// The callees `player_mover_update` makes outside the `leaf` family. The `ai`-family
/// members (bip_step, char_controller, controller_state_ready, anim_action, mover_flags)
/// are stubbed: their own dependency chains are not set up in this test.
const PLAYER_MOVER_CALLS: &[u32] = &[
    0x0095_0a60, // game_update::player_steps::animation (GetAnimation)
    0x004e_af60, // game_update::readers::third_person
    0x0043_01b0, // extra_data::objects::sequence_word (ANIMATION_GROUP_AT)
    0x0088_6b30, // ai::movement_step::bip_step
    0x0050_d4a0, // game_update::readers::flag_10
    0x0049_4390, // animation::anim_object::movement
    0x0093_06d0, // ai::mobile_object::char_controller
    0x008b_7320, // ai::actor_locomotion::controller_state_ready
    0x008a_7570, // ai::actor_steps::anim_action
    0x0045_7990, // pathing::point::length
    0x0043_6aa0, // dispatch::refs::position
    0x0043_9e90, // pathing::point::add
    0x0088_46e0, // ai::actor_frame::mover_flags
    0x008d_6f30, // ai_queries::queries::word_at_40
    0x0042_5fd0, // game_update::frame::cell_is_interior
    0x0054_6fb0, // cell_refs::reference_lifecycle::tes_object_cell_get_land
    0x0053_f180, // cell_refs::world_terrain::get_land_height
];

/// The x87 callees kept as `e.call` in the draft (signature mismatches with the typed forms).
const PLAYER_MOVER_X87_CALLS: &[u32] = &[
    0x0056_7400, // TESObjectREFR::GetScale
    0x004e_4470, // cosine
    0x0040_8840, // float abs
];

#[test]
fn player_mover_update() {
    Diff::new(entry!(0x009e_9e50, target::player_mover_update(Ptr, f32)))
        .family(&LEAVES)
        .goes_by_address(PLAYER_MOVER_CALLS)
        .goes_by_address(PLAYER_MOVER_X87_CALLS)
        .inputs(&[
            Input::Of(&[0, 1, 0xf, 0x4f]),
            Input::Of(&[0x3f80_0000, 0x3dcc_cccd]),
        ])
        .setup(|e, case| {
            map_data_pages(e);
            // The unset point global (three words).
            e.mem.set_u32(UNSET_POINT_GLOBAL, 0);
            e.mem.set_u32(UNSET_POINT_GLOBAL + 4, 0);
            e.mem.set_u32(UNSET_POINT_GLOBAL + 8, 0);
            // The player character: a large object with a vtable.
            let player = e.mem.alloc(0x800);
            let table = e.mem.alloc(0x400);
            vtable(e, table, 0x400, 0x7100_0000);
            e.mem.set_u32(player, table);
            // Slot 0x2e8 answers false (not in a state that blocks movement).
            set_slot_answer(e, table, 0x2e8, 0x7100_0000, 0);
            // Slot 0x1f4 (GetPosition) answers a valid point.
            let position = e.mem.alloc(0x10);
            set_slot_answer(e, table, 0x1f4, 0x7100_0000, position);
            // The process at player+0x68, with its own vtable for slot 0x3e4.
            let process = e.mem.alloc(0x100);
            let process_table = e.mem.alloc(0x400);
            vtable(e, process_table, 0x400, 0x7200_0000);
            e.mem.set_u32(process, process_table);
            set_slot_answer(e, process_table, 0x3e4, 0x7200_0000, 0);
            e.mem.set_u32(player + 0x68, process);
            e.mem.set_u32(PLAYER_GLOBAL, player);
            // The mover: SideVec (+0x88) and MoveMode (+0x94).
            let this = e.mem.alloc(0xa0);
            e.mem.set_f32(this + 0x88, 1.0); // SideVec.x
            e.mem.set_f32(this + 0x8c, 1.0); // SideVec.y
            e.mem.set_u32(this + 0x94, case.word(0)); // MoveMode
            stub_calls(
                e,
                PLAYER_MOVER_CALLS,
                &[0x0095_0a60, 0x0050_d4a0, 0x008d_6f30],
            );
            for &addr in PLAYER_MOVER_X87_CALLS {
                e.register_double(addr, |_, _| Ret {
                    st0: 1.0,
                    ..Ret::default()
                });
            }
            // GetAnimation answers 0 (no animation) so the animation path is skipped.
            e.register_double(0x0095_0a60, |_, _| Ret::default());
            // flag_10 answers false: the vector goes to slot 0x250, not the 0x2a8 path.
            e.register_double(0x0050_d4a0, |_, _| Ret::default());
            // word_at_40 (the cell) answers 0: the land-height check is skipped.
            e.register_double(0x008d_6f30, |_, _| Ret::default());
            // bip_step answers true: the vector is already filled, skipping the animation
            // and controller paths entirely.
            e.register_double(0x0088_6b30, |_, _| Ret {
                eax: 1,
                ..Ret::default()
            });
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

// ---- 006f2510 / 006f2630 / 006f2750: BSScrapArray constructors --------------------------

/// The callees the scrap-array constructors make outside the `leaf` family.
const SCRAP_ARRAY_CALLS: &[u32] = &[
    0x006f_30e0, // pathing::search::smoother_path_edge_array
    0x006f_3110, // pathing::search::smoother_unique_vertex_array
    0x006f_3140, // pathing::search::smoother_bounds_edge_array
    0x0040_1020, // draw_f::memory::memory_manager
    0x00aa_42e0, // bs_core::memorymanager::memory_manager_get_thread_scrap_heap
    0x006b_3eb0, // pathing::search::init_vertices
];

fn scrap_array_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    map_data_pages(e);
    let this = e.mem.alloc(0x20);
    stub_calls(e, SCRAP_ARRAY_CALLS, &[0x0040_1020, 0x00aa_42e0]);
    // The memory manager singleton and its scrap heap.
    let manager = e.mem.alloc(0x100);
    e.register_double(0x0040_1020, move |_, _| Ret {
        eax: manager,
        ..Ret::default()
    });
    let heap = e.mem.alloc(0x100);
    e.register_double(0x00aa_42e0, move |_, _| Ret {
        eax: heap,
        ..Ret::default()
    });
    vec![this, case.word(0), case.word(1), case.word(2)]
}

#[test]
fn fn_006f2510() {
    Diff::new(entry!(
        0x006f_2510,
        target::fn_006f2510(Ptr, u32, u32, u32) -> Ptr
    ))
    .family(&LEAVES)
    .goes_by_address(SCRAP_ARRAY_CALLS)
    .inputs(&[
        Input::Of(&[0, 7]),
        Input::Of(&[0, 8]),
        Input::Of(&[0, 0x9999]),
    ])
    .setup(scrap_array_setup)
    .run()
    .assert_same();
}

#[test]
fn fn_006f2630() {
    Diff::new(entry!(
        0x006f_2630,
        target::fn_006f2630(Ptr, u32, u32, u32) -> Ptr
    ))
    .family(&LEAVES)
    .goes_by_address(SCRAP_ARRAY_CALLS)
    .inputs(&[
        Input::Of(&[0, 7]),
        Input::Of(&[0, 8]),
        Input::Of(&[0, 0x9999]),
    ])
    .setup(scrap_array_setup)
    .run()
    .assert_same();
}

#[test]
fn fn_006f2750() {
    Diff::new(entry!(
        0x006f_2750,
        target::fn_006f2750(Ptr, u32, u32, u32) -> Ptr
    ))
    .family(&LEAVES)
    .goes_by_address(SCRAP_ARRAY_CALLS)
    .inputs(&[
        Input::Of(&[0, 7]),
        Input::Of(&[0, 8]),
        Input::Of(&[0, 0x9999]),
    ])
    .setup(scrap_array_setup)
    .run()
    .assert_same();
}

// ---- 00844590 / 00844690: NiTMapBase constructors ---------------------------------------

const NI_TMAP_CALLS: &[u32] = &[
    0x00aa_1070, // dispatch::runtime_objects::allocate_bytes
    0x0040_3d30, // crt::mem::memset_wrapper
];

fn ni_tmap_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    map_data_pages(e);
    let this = e.mem.alloc(0x10);
    // allocate_bytes answers a fresh buffer.
    let table = e.mem.alloc(0x400);
    e.register_double(0x00aa_1070, move |_, _| Ret {
        eax: table,
        ..Ret::default()
    });
    e.register_double(0x0040_3d30, |_, _| Ret::default());
    vec![this, case.word(0)]
}

#[test]
fn fn_00844590() {
    Diff::new(entry!(
        0x0084_4590,
        target::fn_00844590(Ptr, u32) -> Ptr
    ))
    .family(&LEAVES)
    .goes_by_address(NI_TMAP_CALLS)
    .inputs(&[Input::Of(&[0, 1, 37, 0x100])])
    .setup(ni_tmap_setup)
    .run()
    .assert_same();
}

#[test]
fn fn_00844690() {
    Diff::new(entry!(
        0x0084_4690,
        target::fn_00844690(Ptr, u32) -> Ptr
    ))
    .family(&LEAVES)
    .goes_by_address(NI_TMAP_CALLS)
    .inputs(&[Input::Of(&[0, 1, 37, 0x100])])
    .setup(ni_tmap_setup)
    .run()
    .assert_same();
}

// ---- 008c1d20: fn_008c1d20 (item cast-spell on an actor) ---------------------------------

/// The callees `fn_008c1d20` makes outside the `leaf` family.
const CAST_SPELL_CALLS: &[u32] = &[
    0x0040_9700, // magic::enchantment_item::book_flag_1
    0x0081_5480, // magic::magic_caster::magic_caster_cast_spell
];

/// `0094c950` (player notify) — not converted, called via `e.call`.
const PLAYER_NOTIFY: u32 = 0x0094_c950;

#[test]
fn fn_008c1d20() {
    Diff::new(entry!(0x008c_1d20, target::fn_008c1d20(Ptr, u32, u32)))
        .family(&LEAVES)
        .goes_by_address(CAST_SPELL_CALLS)
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 0x77]),
        ])
        .setup(|e, case| {
            map_data_pages(e);
            // The actor: a vtable with slot 0x17c, and the MagicCaster at +0x88.
            let actor = e.mem.alloc(0x100);
            let table = e.mem.alloc(0x200);
            vtable(e, table, 0x200, 0x7300_0000);
            e.mem.set_u32(actor, table);
            set_slot_answer(e, table, 0x17c, 0x7300_0000, 0);
            // The item: book_flag_1 reads +0xc0, the list pointer at +0x74.
            let item = if case.word(1) != 0 {
                let item = e.mem.alloc(0x100);
                e.mem.set_u8(item + 0xc0, case.word(0) as u8);
                // The list at +0x74: word_at_4 reads the first entry (list+4).
                let list = e.mem.alloc(0x20);
                e.mem.set_u32(list + 4, 0x5000);
                e.mem.set_u32(item + 0x74, list);
                item
            } else {
                0
            };
            // The player global: clear, so the player-notify path is not taken.
            e.mem.set_u32(PLAYER_GLOBAL, 0);
            stub_calls(e, CAST_SPELL_CALLS, &[0x0040_9700]);
            // book_flag_1 answers the case flag.
            let case_word_0 = case.word(0);
            e.register_double(0x0040_9700, move |_, _| Ret {
                eax: case_word_0,
                ..Ret::default()
            });
            e.register_double(PLAYER_NOTIFY, |_, _| Ret::default());
            vec![actor, item, case.word(2)]
        })
        .run()
        .assert_same();
}
