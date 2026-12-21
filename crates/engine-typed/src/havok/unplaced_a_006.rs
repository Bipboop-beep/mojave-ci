//! Native conversions for `unplaced-a-006`'s Havok listeners, character-proxy collision queries,
//! loaded-area bounds, water-zone helpers and blend settings (`0061f460` through `00633000`).
//!
//! **Threads.** Both main and Havok/AI threads execute these functions ([`super::HAVOK`],
//! `Threads::Both`).
//! **Floats.** Every x87 operation (`006214d0`, `00628f90`, `00631370`) uses the precision-aware
//! `engine_core::x87` helpers (`x87_load32`, `x87_m32`, `x87_add`, `x87_sub`, `x87_store32`,
//! `x87_quiet_bits`) step by step, matching the executable under every control word.

use super::{
    acoustic_space, area_bound, camera_caster, display_streams, entity_lifecycle, filter,
    hkpworld_a, hkpworld_b, keyframe, maths, methods, ragdoll_motion, run_0061fba0,
    simulation_operations, triangle_and_weapon_shapes, world_shapes, zone_target, FAMILY,
};
use crate::{
    ai, ai_queries, cell_refs, crt, dispatch, draw, draw_f, env, extra_data, forms, game_update,
    magic, multibound, nimain, pathing, save, scene, scripts, word_as,
};
use engine_core::typed::leaf;
use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// Listener and setting vtables.
const HKP_ENTITY_LISTENER_VTABLE: u32 = 0x0102_f13c;
const BHK_ENTITY_LISTENER_VTABLE: u32 = 0x0104_d91c;
const ACOUSTIC_SPACE_LISTENER_VTABLE: u32 = 0x0104_d8e8;
const ISLAND_ACTIVATION_LISTENER_VTABLE: u32 = 0x0104_de10;
const FO_ISLAND_LISTENER_VTABLE: u32 = 0x0104_de00;
const FO_ISLAND_LISTENER_ENTITY_VTABLE: u32 = 0x0104_dde4;
const WATER_ZONE_VTABLE: u32 = 0x0104_e4b0;
const BLEND_SETTING_VTABLE: u32 = 0x0104_e6e8;

/// Unconverted callees retained as address calls.
const SET_FROM_HK: u32 = 0x004a_3f10;
const PROXY_HOLDER: u32 = 0x0062_1a90;
const PROXY_CELL_HANDLE: u32 = 0x0062_1ad0;
const CONTROLLER_READ_FLOAT: u32 = 0x0062_1b00;
const CONTROLLER_WRITE_FLOAT: u32 = 0x0062_1b20;
const STACK_TRANSFORM_CONSTRUCT: u32 = 0x0056_ded0;
const ISLAND_DELETING_DTOR: u32 = 0x0062_4190;
const AREA_LIST_TEARDOWN: u32 = 0x0043_8af0;
const STORE_CONTAINMENT_FLAG: u32 = 0x0062_2570;
const FIND_COLLIDABLE_REF: u32 = 0x0062_b4e0;
const REFERENCE_SET_POSITION: u32 = 0x0056_10f0;
const LOOKUP_WATER_FOR_REFERENCE: u32 = 0x004e_59f0;
const WATER_ZONE_FIND: u32 = 0x0062_fe80;
const WATER_ZONE_REMOVE: u32 = 0x0062_05e0;
const WATER_PAIR_TAKE_BACK: u32 = 0x0062_fc70;
const HISTORY_NODE_CONSTRUCT: u32 = 0x0063_17f0;
const BLEND_SETTING_COLLECTION: u32 = 0x0063_2e20;

/// Globals and constants read by Havok helpers.
const PLAYER_PROCESS_GLOBAL: u32 = 0x011d_ea3c;
const CAMERA_DISTANCE_SETTING: u32 = 0x011c_c188;
const ACTIVE_ISLAND_COUNTER: u32 = 0x011f_942c;
const KIND_TABLE_GLOBAL: u32 = 0x0126_81c0;
const ASH_PILE_FORM_A: u32 = 0x011c_a27c;
const ASH_PILE_FORM_B: u32 = 0x011c_a280;
const LOWEST_FLOAT_GLOBAL: u32 = 0x0104_e148;
const HIGHEST_FLOAT_GLOBAL: u32 = 0x0104_da48;
const SMALL_Z_BUMP_GLOBAL: u32 = 0x0101_3ea4;
const TES_SINGLETON_GLOBAL: u32 = 0x011d_ea10;

const KIND_0X14: u32 = 0x14;
const KIND_NOT_FOUND: u32 = 0xb;
const BOX_SIZE: u32 = 0x20;
const LIST_SIZE: u32 = 0xc;
const PROXY_QUERY_FRAME_SIZE: u32 = 0x4b0;

/// Virtual slot offsets on references and physics objects.
const REFR_SLOT_48: u32 = 0x48;
const REFR_SLOT_100: u32 = 0x100;
const REFR_SLOT_150: u32 = 0x150;
const REFR_GET_3D: u32 = 0x1d0;
const REFR_SLOT_224: u32 = 0x224;
const REFR_SLOT_31C: u32 = 0x31c;

/// Resolves an entity's collision-object 3D node and `TESObjectREFR` (`004b5a50`, `0044ddc0`, `0056f930`).
fn entity_object_and_ref(e: &mut Engine, entity: u32) -> (u32, u32) {
    let owner = typed_call!(
        forms::FAMILY,
        0x004b_5a50,
        forms::file_records::globalfunc_query_world_object_get_property(e, Ptr::new(entity))
    );
    let object = if owner == 0 {
        0
    } else {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, owner))
    };
    let reference = if object == 0 {
        0
    } else {
        typed_call!(
            scene::FAMILY,
            0x0056_f930,
            scene::helpers::reference_for_3d(e, object)
        )
    };
    (object, reference)
}

/// Wakes a reference's cell object and increments the counter at `011f942c` when slot `+0x150` says so.
fn wake_entity_ref(e: &mut Engine, reference: u32) {
    let cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, reference)
    );
    let object = if cell == 0 {
        0
    } else {
        typed_call!(
            cell_refs::FAMILY,
            0x0054_97a0,
            cell_refs::components::tesobjectcell_query_argument(e, Ptr::new(cell))
        )
        .addr()
    };
    if object != 0 {
        if typed_call!(
            ai::FAMILY,
            0x008c_7aa0,
            ai::actor_update::thread_is_special(e)
        ) {
            typed_call!(
                cell_refs::FAMILY,
                0x0054_abd0,
                cell_refs::reference_updates::tesobjectcell_update_reference_get_3_d(
                    e,
                    Ptr::new(reference),
                    Ptr::new(object)
                )
            );
        } else {
            let node = e.vcall(reference, REFR_GET_3D, &args![]).u32();
            e.vcall(object, 0xdc, &args![node, 1u32]);
        }
    }
    if e.vcall(reference, REFR_SLOT_150, &args![]).bool() {
        typed_call!(FAMILY, 0x0062_4560, increment_active_island_counter(e));
    }
}

/// Reads an entity's 7-bit Havok layer via `00460140` -> `0043b540` -> `008c71b0` -> `0043b4d0`.
fn entity_layer(e: &mut Engine, entity: u32) -> u32 {
    let holder = typed_call!(
        dispatch::FAMILY,
        0x0046_0140,
        dispatch::refs::at_10(e, Ptr::new(entity))
    );
    let word = typed_call!(
        dispatch::FAMILY,
        0x0043_b540,
        dispatch::scene::handle_3d(e, holder)
    );
    e.with_stack(4, |e, local| {
        let stored = typed_call!(
            dispatch::FAMILY,
            0x008c_71b0,
            dispatch::refs::store_word(e, local, word)
        );
        typed_call!(FAMILY, 0x0043_b4d0, filter::layer_of(e, stored))
    })
}

/// Returns `004b5a80(entity)` when `reference` is non-null, slot `+0x100` is false and `0043b300` matches.
fn filtered_entity_body(e: &mut Engine, entity: u32, reference: u32) -> u32 {
    if reference == 0 || e.vcall(reference, REFR_SLOT_100, &args![]).bool() {
        return 0;
    }
    let object = typed_call!(
        forms::FAMILY,
        0x004b_5a80,
        forms::operations::globalfunc_query_3(e, Ptr::new(entity))
    );
    if object == 0
        || !typed_call!(
            draw_f::FAMILY,
            0x0043_b300,
            draw_f::helpers::is_kind_of(e, KIND_TABLE_GLOBAL, Ptr::new(object))
        )
    {
        return 0;
    }
    object
}

/// Fills `object_box` via `owner`'s `+0x58` object's vtable `+0x3c` and tests containment + overlap.
fn box_contains_and_overlaps(
    e: &mut Engine,
    bounds: Ptr,
    object: u32,
    owner: u32,
    object_box: Ptr,
) -> bool {
    let target = typed_call!(
        ai::FAMILY,
        0x0062_86d0,
        ai::methods::low_process_get_number_of_items_activated(e, Ptr::new(owner))
    ) as u32;
    let box_source = typed_call!(
        scene::FAMILY,
        0x007d_6bb0,
        scene::frame::member_at_14(e, Ptr::new(object))
    );
    e.vcall(target, 0x3c, &args![box_source, object_box]);
    let inside = e.with_stack(4, |e, flag| {
        let result = typed_call!(
            FAMILY,
            0x0062_8d10,
            aabb_contains_box(e, bounds, flag, object_box)
        );
        typed_call!(
            cell_refs::FAMILY,
            0x0056_09f0,
            cell_refs::fields::tesobjectrefr_read_i8(e, result)
        )
    });
    inside
        && typed_call!(
            FAMILY,
            0x0062_8c50,
            aabb_overlaps_box(e, bounds, object_box)
        ) != 0
}

/// Unlinks `node` from a `BSSimpleList`-style water list via a 4-byte stack cell (`0049c5d0`).
fn unlink_water_node(e: &mut Engine, list: u32, node: u32) {
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), node);
        typed_call!(
            forms::FAMILY,
            0x0049_c5d0,
            forms::operations::update_free_node(e, Ptr::new(list), cell)
        );
    });
}

// Typed from 0061f460
/// Constructs a `BGSAcousticSpaceListener`, initializing its base listener, map (`0x25` buckets) and byte `+0x14`.
pub fn acoustic_space_listener_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x0061_f4d0,
        bhk_entity_listener_construct(e, this, 0)
    );
    e.mem.set_u32(this.addr(), ACOUSTIC_SPACE_LISTENER_VTABLE);
    typed_call!(
        FAMILY,
        0x0061_fa10,
        acoustic_space::map_construct(e, Ptr::new(this.addr().wrapping_add(0x18)), 0x25)
    );
    e.mem.set_u8(this.addr().wrapping_add(0x14), 1);
    this
}

// Typed from 0061f4d0
/// Constructs a `bhkEntityListener` with vtable `0104d91c`, list node at `+0xc`, `owner` at `+4` and `+8 = 1`.
pub fn bhk_entity_listener_construct(e: &mut Engine, this: Ptr, owner: u32) -> Ptr {
    typed_call!(FAMILY, 0x0061_f580, hkp_entity_listener_construct(e, this));
    e.mem.set_u32(this.addr(), BHK_ENTITY_LISTENER_VTABLE);
    typed_call!(
        dispatch::FAMILY,
        0x004e_e810,
        dispatch::decal_node::list_node_construct(e, Ptr::new(this.addr().wrapping_add(0xc)))
    );
    e.mem.set_u32(this.addr().wrapping_add(4), owner);
    e.mem.set_u8(this.addr().wrapping_add(8), 1);
    this
}

// Typed from 0061f550
/// `bhkEntityListener` scalar deleting destructor: calls `005545f0` and deletes `this` when bit 0 is set.
pub fn bhk_entity_listener_deleting_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        cell_refs::FAMILY,
        0x0055_45f0,
        cell_refs::lifecycle::tesobjectcell_destruct_2(e, this)
    );
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 0061f580
/// Constructs a base `hkpEntityListener` by writing vtable `0102f13c`.
pub fn hkp_entity_listener_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), HKP_ENTITY_LISTENER_VTABLE);
    this
}

// Typed from 00621480
/// Returns `006214b0(world)` (`*(world + 0x350)`) when `world` is non-null, else 0.
pub fn bhk_world_from_hk_world(e: &mut Engine, world: Ptr) -> u32 {
    if world.is_null() {
        0
    } else {
        typed_call!(
            ai::FAMILY,
            0x0062_14b0,
            ai::fields::high_process_get_current_process_idle(e, world)
        )
        .addr()
    }
}

// Typed from 006214d0
/// Tests a character proxy against `subject` at `position` using either camera-distance or Havok point collection.
pub fn character_proxy_point_query(
    e: &mut Engine,
    this: u32,
    subject: u32,
    position: u32,
    first_float: u32,
    second_float: u32,
) -> bool {
    e.with_stack(PROXY_QUERY_FRAME_SIZE, |e, frame| {
        let at = |offset: u32| frame.addr() + PROXY_QUERY_FRAME_SIZE - offset;
        let first = at(0x30);
        let second = at(0x40);
        let distance_local = at(0x54);
        let first_scratch = at(0x80);
        let second_scratch = at(0x90);
        let block = at(0xf0);
        let collector = at(0x490);
        let out_byte = at(0x4ad);
        let mut answer = false;

        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, first));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, second));

        if typed_call!(
            FAMILY,
            0x0062_1240,
            camera_caster::controller_flag(e, subject)
        ) {
            let process = e.mem.u32(PLAYER_PROCESS_GLOBAL);
            if process != 0
                && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, process)) != 0
            {
                let process = e.mem.u32(PLAYER_PROCESS_GLOBAL);
                let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, process));
                if e.vcall(object, 0x6d4, &[]).u32() != 0 {
                    let process = e.mem.u32(PLAYER_PROCESS_GLOBAL);
                    let object =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, process));
                    let target = e.vcall(object, 0x6d4, &[]).u32();
                    let value = typed_call!(
                        draw::FAMILY,
                        0x0045_bb80,
                        draw::packet::world_translate(e, target)
                    );
                    typed_call!(
                        pathing::FAMILY,
                        0x0043_9ef0,
                        pathing::point::subtract(
                            e,
                            word_as(position),
                            word_as(distance_local),
                            word_as(value)
                        )
                    );
                    let distance = f64::from(typed_call!(
                        pathing::FAMILY,
                        0x0045_7990,
                        pathing::point::length(e, word_as(distance_local))
                    ));
                    let limit_slot = typed_call!(
                        game_update::FAMILY,
                        0x0040_3e20,
                        game_update::readers::setting_float(e, CAMERA_DISTANCE_SETTING)
                    );
                    let limit = x87_load32(e.mem.u32(limit_slot));
                    return limit > distance;
                }
            }
        }

        typed_call!(
            dispatch::FAMILY,
            0x004a_3e00,
            dispatch::math::havok_vector(e, Ptr::new(first), word_as(position))
        );
        let hk_position = typed_call!(
            FAMILY,
            0x0062_1a40,
            camera_caster::character_proxy_hk_position(e, subject)
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f10,
            crate::cell_refs::decal_picks::fn_004a3f10(
                e,
                crate::word_as(second),
                crate::word_as(hk_position)
            )
        );

        let process = e.mem.u32(PLAYER_PROCESS_GLOBAL);
        let controller = typed_call!(
            ai::FAMILY,
            0x0093_06d0,
            ai::mobile_object::char_controller(e, Ptr::new(process))
        );
        let member = if subject == controller {
            let member = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this));
            let a = typed_call!(
                cell_refs::FAMILY,
                0x0045_8700,
                cell_refs::tes_p2::fn_00458700(e, Ptr::new(first), Ptr::new(first_scratch), 2)
            );
            let first_value = f64::from(typed_call!(
                cell_refs::FAMILY,
                0x0045_86d0,
                cell_refs::tes_p2::fn_004586d0(e, a)
            ));
            let b = typed_call!(
                cell_refs::FAMILY,
                0x0045_8700,
                cell_refs::tes_p2::fn_00458700(e, Ptr::new(second), Ptr::new(second_scratch), 2)
            );
            let second_value = f64::from(typed_call!(
                cell_refs::FAMILY,
                0x0045_86d0,
                cell_refs::tes_p2::fn_004586d0(e, b)
            ));
            if second_value < first_value {
                for vector in [first, second] {
                    let word = typed_call!(
                        dispatch::FAMILY,
                        0x0056_0d30,
                        dispatch::math::lane(e, Ptr::new(vector), 2)
                    )
                    .addr();
                    let lowered = f64::from(typed_call!(
                        dispatch::FAMILY,
                        0x004a_3e90,
                        dispatch::math::havok_scale(
                            e,
                            f32::from_bits(x87_quiet_bits(second_float))
                        )
                    ));
                    let value = x87_sub(x87_m32(e.mem.u32(word)), lowered);
                    e.mem.set_u32(word, x87_store32(value));
                }
            }
            member
        } else {
            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this + 4))
        };

        typed_call!(FAMILY, 0x0062_1930, proxy_query_block_construct(e, block));
        typed_call!(
            FAMILY,
            0x0062_0ff0,
            camera_caster::all_cd_point_collector_construct(e, collector)
        );
        typed_call!(
            FAMILY,
            0x0062_18d0,
            proxy_query_block_set_float(e, block, 0.0f32.to_bits())
        );

        let model_first = typed_call!(
            dispatch::FAMILY,
            0x0043_b560,
            dispatch::scene::loaded_handle(e, Ptr::new(member))
        );
        let holder = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_1a90,
            crate::havok::camera_caster::contact_shape(e, crate::word_as(subject))
        );
        let model_second = typed_call!(
            dispatch::FAMILY,
            0x0046_0140,
            dispatch::refs::at_10(e, Ptr::new(holder))
        )
        .addr();
        let proxy = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_1ad0,
            crate::havok::camera_caster::controller_world(e, crate::word_as(subject))
        );
        if proxy != 0 {
            typed_call!(FAMILY, 0x0062_19c0, proxy_touch_world_slot(e, proxy));
            let cell = typed_call!(
                cell_refs::FAMILY,
                0x0054_1c80,
                cell_refs::operations::tesobjectcell_query(e, Ptr::new(proxy))
            );
            let source = typed_call!(
                forms::FAMILY,
                0x004f_b070,
                forms::bgs_explosion::word_at_80(e, Ptr::new(cell))
            );
            typed_call!(FAMILY, 0x0062_19c0, proxy_touch_world_slot(e, proxy));
            if source != 0 {
                typed_call!(
                    save::FAMILY,
                    0x0053_7e90,
                    save::unloaded_form_buffer::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
                        e,
                        word_as(block),
                        source
                    )
                );
                typed_call!(FAMILY, 0x0062_19c0, proxy_touch_world_slot(e, proxy));
                let cell = typed_call!(
                    cell_refs::FAMILY,
                    0x0054_1c80,
                    cell_refs::operations::tesobjectcell_query(e, Ptr::new(proxy))
                );
                let other = typed_call!(
                    magic::FAMILY,
                    0x0040_7840,
                    magic::effect_setting::enchant_effect(e, word_as(cell))
                );
                typed_call!(
                    save::FAMILY,
                    0x0053_7e90,
                    save::unloaded_form_buffer::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
                        e,
                        word_as(block + 0xc),
                        other
                    )
                );
                typed_call!(FAMILY, 0x0062_19c0, proxy_touch_world_slot(e, proxy));
                typed_call!(FAMILY, 0x0062_19f0, proxy_move_phantom(e, member, first));
                let controller_object = typed_call!(
                    scene::FAMILY,
                    0x004a_e6c0,
                    scene::containers::proxy_word(e, Ptr::new(member))
                );
                let inner_second =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, model_second));
                let column = typed_call!(
                    dispatch::FAMILY,
                    0x0043_b230,
                    dispatch::scene::first_controller(e, word_as(inner_second))
                )
                .addr();
                let inner_first =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, model_first));
                let row = typed_call!(
                    dispatch::FAMILY,
                    0x0043_b230,
                    dispatch::scene::first_controller(e, word_as(inner_first))
                )
                .addr();
                let function = typed_call!(
                    FAMILY,
                    0x0062_18f0,
                    collision_dispatch_table_lookup(e, source, row, column)
                );
                if function != 0 {
                    let saved = x87_store32(
                        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x0062_1b00,
                            crate::havok::decal_caster::float_at_10(
                                e,
                                crate::word_as(controller_object)
                            )
                        ))
                        .f64(),
                    );
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x0062_1b20,
                        crate::havok::decal_caster::set_float_at_10(
                            e,
                            crate::word_as(controller_object),
                            crate::word_as(x87_quiet_bits(first_float))
                        )
                    );
                    e.call(
                        function,
                        &args![model_first, model_second, block, collector],
                    );
                    let result = typed_call!(
                        FAMILY,
                        0x0062_1210,
                        camera_caster::has_hits(e, collector, out_byte)
                    );
                    answer = typed_call!(
                        cell_refs::FAMILY,
                        0x0056_09f0,
                        cell_refs::fields::tesobjectrefr_read_i8(e, Ptr::new(result))
                    );
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x0062_1b20,
                        crate::havok::decal_caster::set_float_at_10(
                            e,
                            crate::word_as(controller_object),
                            crate::word_as(x87_quiet_bits(saved))
                        )
                    );
                }
            }
        }
        typed_call!(
            FAMILY,
            0x0062_11b0,
            camera_caster::all_cd_point_collector_destructor(e, collector)
        );
        answer
    })
}

// Typed from 006218d0
/// Passes `value` (with sNaN quieted) to `0052ce20` on `this + 8`.
pub fn proxy_query_block_set_float(e: &mut Engine, this: u32, value: u32) {
    typed_call!(
        forms::FAMILY,
        0x0052_ce20,
        forms::methods::tesimagespacemodifier_set(
            e,
            Ptr::new(this + 8),
            f32::from_bits(x87_quiet_bits(value))
        )
    );
}

// Typed from 006218f0
/// Reads the dispatch function pointer indexed by `byte[this + 0x1a0 + (row << 5) + column]`.
pub fn collision_dispatch_table_lookup(e: &mut Engine, this: u32, row: u32, column: u32) -> u32 {
    let cell = (row << 5).wrapping_add(column);
    let index = u32::from(e.mem.u8(this.wrapping_add(cell).wrapping_add(0x1a0)));
    e.mem.u32(
        this.wrapping_add(index.wrapping_mul(0x14))
            .wrapping_add(0x9a8),
    )
}

// Typed from 00621930
/// Constructs a 0x50-byte proxy query input block by running `006815c0` on `+0..+0x14` and `00621990` on `+0x20`.
pub fn proxy_query_block_construct(e: &mut Engine, this: u32) -> u32 {
    for offset in [0x0u32, 0x4, 0x8, 0xc, 0x10, 0x14] {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this + offset));
    }
    typed_call!(FAMILY, 0x0062_1990, vector_triple_construct(e, this + 0x20));
    this
}

// Typed from 00621990
/// Constructs three 16-byte vectors at `this`, `this + 0x10` and `this + 0x20` via `006815c0`.
pub fn vector_triple_construct(e: &mut Engine, this: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this + 0x10));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this + 0x20));
    this
}

// Typed from 006219c0
/// Queries vtable `+0x94` on `this` and invokes no-op `00483710` on the result if non-null.
pub fn proxy_touch_world_slot(e: &mut Engine, this: u32) {
    let object = e.vcall(this, 0x94, &[]).u32();
    if object != 0 {
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, object)
        );
    }
}

// Typed from 006219f0
/// Moves `this`'s character-proxy phantom (`004ae750`) to `position` with tolerance `0.0` between `00a29680` calls.
pub fn proxy_move_phantom(e: &mut Engine, this: u32, position: u32) {
    let phantom = typed_call!(
        dispatch::FAMILY,
        0x004a_e750,
        dispatch::scene::character_proxy(e, Ptr::new(this))
    );
    if phantom == 0 {
        return;
    }
    typed_call!(crt::FAMILY, 0x00a2_9680, crt::ni_alloc::empty(e); words this);
    typed_call!(
        FAMILY,
        0x00c9_e990,
        world_shapes::hkp_shape_phantom_set_position(e, Ptr::new(phantom), Ptr::new(position), 0.0)
    );
    typed_call!(crt::FAMILY, 0x00a2_9680, crt::ni_alloc::empty(e); words this);
}

// Typed from 00624210
/// Restores `hkpIslandActivationListener`'s base vtable `0104de10`.
pub fn island_activation_listener_destruct(e: &mut Engine, this: Ptr) {
    e.mem
        .set_u32(this.addr(), ISLAND_ACTIVATION_LISTENER_VTABLE);
}

// Typed from 00624230
/// Destroys `FOIslandActivationListener`, tearing down its entity-listener (`+4`) and activation-listener bases.
pub fn fo_island_listener_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), FO_ISLAND_LISTENER_VTABLE);
    e.mem
        .set_u32(this.addr() + 4, FO_ISLAND_LISTENER_ENTITY_VTABLE);
    typed_call!(
        cell_refs::FAMILY,
        0x0055_4650,
        cell_refs::fields::tesobjectcell_write_entity_listener_vtable(e, Ptr::new(this.addr() + 4))
    );
    typed_call!(
        FAMILY,
        0x0062_4210,
        island_activation_listener_destruct(e, this)
    );
}

// Typed from 006242a0
/// Registers `FOIslandActivationListener` (`this` and `this + 4`) on a non-null `hkpWorld`.
pub fn fo_island_listener_attach(e: &mut Engine, this: Ptr, world: Ptr) {
    if world.is_null() {
        return;
    }
    typed_call!(
        FAMILY,
        0x00c9_38a0,
        hkpworld_b::push_island_activation_listener(e, world, this.addr())
    );
    let entity_part = if this.is_null() { 0 } else { this.addr() + 4 };
    typed_call!(
        FAMILY,
        0x00c9_3820,
        hkpworld_b::push_entity_listener(e, world, entity_part)
    );
}

// Typed from 006242f0
/// Unregisters `FOIslandActivationListener` (`this` and `this + 4`) from a non-null `hkpWorld`.
pub fn fo_island_listener_detach(e: &mut Engine, this: Ptr, world: Ptr) {
    if world.is_null() {
        return;
    }
    typed_call!(
        FAMILY,
        0x00c9_1840,
        hkpworld_a::null_island_activation_listener(e, world, this.addr())
    );
    let entity_part = if this.is_null() { 0 } else { this.addr() + 4 };
    typed_call!(
        FAMILY,
        0x00c9_17a0,
        hkpworld_a::null_entity_listener(e, world, entity_part)
    );
}

// Typed from 00624340
/// Entity activation callback: wakes active entities' references, or signals layer-`0x14` inactive bodies' slot `+0xe4(4)`.
pub fn fo_island_listener_on_entity(e: &mut Engine, _this: Ptr, entity: Ptr) {
    if entity.is_null() {
        return;
    }
    let active = e.with_stack(4, |e, flag| {
        let out = typed_call!(
            FAMILY,
            0x00c9_bff0,
            entity_lifecycle::hkpentity_sdk::hkp_entity_is_active(e, entity, flag)
        );
        typed_call!(
            cell_refs::FAMILY,
            0x0056_09f0,
            cell_refs::fields::tesobjectrefr_read_i8(e, out)
        )
    });
    if active {
        let (_, reference) = entity_object_and_ref(e, entity.addr());
        if reference != 0 && !e.vcall(reference, REFR_SLOT_100, &args![]).bool() {
            wake_entity_ref(e, reference);
        }
    } else if entity_layer(e, entity.addr()) == KIND_0X14 {
        let (_, reference) = entity_object_and_ref(e, entity.addr());
        let object = filtered_entity_body(e, entity.addr(), reference);
        if object != 0 {
            e.vcall(object, 0xe4, &args![4u32]);
        }
    }
}

// Typed from 00624560
/// Increments the active-island counter at `011f942c` and returns the updated count.
pub fn increment_active_island_counter(e: &mut Engine) -> u32 {
    let value = e.global::<u32>(ACTIVE_ISLAND_COUNTER).wrapping_add(1);
    e.set_global(ACTIVE_ISLAND_COUNTER, value);
    value
}

// Typed from 00624580
/// Island activation callback: marks (`+0x48(4)`) and wakes each qualifying entity's reference in `island`.
pub fn fo_island_listener_on_activate(e: &mut Engine, _this: Ptr, island: Ptr) {
    if island.is_null() {
        return;
    }
    let entities = typed_call!(FAMILY, 0x0062_4700, island_entities_array(e, island));
    let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entities)) as i32;
    let mut index = 0i32;
    while index < count {
        let slot = typed_call!(
            env::FAMILY,
            0x0062_9ab0,
            env::loadedareabound::fn_00629ab0(e, Ptr::new(entities), index)
        )
        .addr();
        let entity = e.mem.u32(slot);
        let (_, reference) = entity_object_and_ref(e, entity);
        if reference != 0 && !e.vcall(reference, REFR_SLOT_100, &args![]).bool() {
            e.vcall(reference, REFR_SLOT_48, &args![4u32]);
            wake_entity_ref(e, reference);
        }
        index += 1;
    }
}

// Typed from 00624700
/// Returns `this + 0x48` (address of a simulation island's entity array).
pub fn island_entities_array(_e: &mut Engine, this: Ptr) -> u32 {
    this.addr().wrapping_add(0x48)
}

// Typed from 00624720
/// Island deactivation callback: settles references, updates lighting/ash-piles (with JIP seam `00624958`), and syncs transforms.
pub fn fo_island_listener_on_deactivate(e: &mut Engine, _this: Ptr, island: Ptr) {
    if island.is_null() {
        return;
    }
    let entities = typed_call!(FAMILY, 0x0062_4700, island_entities_array(e, island));
    let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entities)) as i32;
    let mut index = 0i32;
    while index < count {
        let slot = typed_call!(
            env::FAMILY,
            0x0062_9ab0,
            env::loadedareabound::fn_00629ab0(e, Ptr::new(entities), index)
        )
        .addr();
        let entity = e.mem.u32(slot);
        let (object, reference) = entity_object_and_ref(e, entity);
        let model_swap = if reference == 0 {
            0
        } else {
            let extra = typed_call!(
                scripts::FAMILY,
                0x005d_43c0,
                scripts::fields::tesscriptfunctions_member_address_at_44(e, reference)
            );
            typed_call!(
                extra_data::FAMILY,
                0x0042_e250,
                extra_data::more_setters::model_swap(e, extra)
            )
        };
        let flag_8 = reference != 0 && {
            let node = e.vcall(reference, REFR_GET_3D, &args![]).u32();
            typed_call!(
                nimain::FAMILY,
                0x0062_4b70,
                nimain::flags::find(e, Ptr::new(node), 8)
            ) != 0
        };
        let flag_80 = reference != 0 && {
            let node = e.vcall(reference, REFR_GET_3D, &args![]).u32();
            typed_call!(
                nimain::FAMILY,
                0x0062_4b70,
                nimain::flags::find(e, Ptr::new(node), 0x80)
            ) != 0
        };
        if reference != 0 {
            if e.vcall(reference, REFR_SLOT_224, &args![]).bool() {
                e.vcall(reference, REFR_SLOT_31C, &args![]);
            }
            let attach = !e.vcall(reference, REFR_SLOT_100, &args![]).bool()
                && model_swap == 0
                && (!flag_8 || flag_80);
            if attach {
                let cell = typed_call!(
                    ai_queries::FAMILY,
                    0x008d_6f30,
                    ai_queries::queries::word_at_40(e, reference)
                );
                if cell != 0 {
                    typed_call!(
                        cell_refs::FAMILY,
                        0x0054_8880,
                        cell_refs::scene_effects::tes_object_cell_attach_reference_3d(
                            e,
                            word_as(cell),
                            Ptr::new(reference),
                            0
                        )
                    );
                }
                if e.vcall(reference, REFR_SLOT_150, &args![]).bool() {
                    typed_call!(FAMILY, 0x0062_4bd0, clear_active_island_counter(e));
                }
            } else if !e.vcall(reference, REFR_SLOT_100, &args![]).bool() {
                let node = e.vcall(reference, REFR_GET_3D, &args![]).u32();
                let scene = typed_call!(
                    multibound::FAMILY,
                    0x0045_0b80,
                    multibound::getters::shadow_scene_node(e, 0)
                );
                typed_call!(
                    cell_refs::FAMILY,
                    0x00b5_d9f0,
                    cell_refs::lighting::update_object_lighting(e, scene, node, 0)
                );
            }
            let jip = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
                e.site(0x0062_4958, &[reference])
            } else {
                None
            };
            let matches = match jip {
                Some(answer) => answer & 0xff != 0,
                None => {
                    let form =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                    form == e.global::<u32>(ASH_PILE_FORM_A) || {
                        let form =
                            typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                        form == e.global::<u32>(ASH_PILE_FORM_B)
                    }
                }
            };
            if matches {
                typed_call!(
                    FAMILY,
                    0x00c6_a350,
                    display_streams::bhk_world_set_motion(e, Ptr::new(object), 5, 1, 0, 1)
                );
            }
        }
        let body = if entity_layer(e, entity) == KIND_0X14 {
            filtered_entity_body(e, entity, reference)
        } else {
            0
        };
        if body != 0 {
            e.vcall(body, 0xe4, &args![4u32]);
            let owner = typed_call!(
                forms::FAMILY,
                0x004b_5a50,
                forms::file_records::globalfunc_query_world_object_get_property(
                    e,
                    Ptr::new(entity)
                )
            );
            if owner != 0
                && (typed_call!(
                    FAMILY,
                    0x0062_4bb0,
                    collision_object_flag_8(e, Ptr::new(owner))
                ) & 0xff)
                    == 0
            {
                typed_call!(
                    dispatch::FAMILY,
                    0x0057_3f00,
                    dispatch::forward::tesobjectrefr_forward_3(e, Ptr::new(owner), 1)
                );
                e.with_stack(0x40, |e, transform| {
                    e.with_stack(0x34, |e, ni_transform| {
                        engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0056_ded0,
                            crate::cell_refs::refr_updates::fn_0056ded0(
                                e,
                                crate::word_as(transform)
                            )
                        );
                        typed_call!(
                            dispatch::FAMILY,
                            0x0047_6a80,
                            dispatch::math::transform_new(e, word_as(ni_transform))
                        );
                        e.vcall(body, 0xf4, &args![transform]);
                        typed_call!(
                            FAMILY,
                            0x0062_4ad0,
                            hk_to_ni_transform_copy(e, ni_transform, transform)
                        );
                        e.vcall(owner, 0xb8, &args![ni_transform]);
                    });
                });
                typed_call!(
                    dispatch::FAMILY,
                    0x0057_3f00,
                    dispatch::forward::tesobjectrefr_forward_3(e, Ptr::new(owner), 0)
                );
            }
        }
        index += 1;
    }
}

// Typed from 00624ad0
/// Copies a Havok transform at `source` into a `NiTransform` at `destination` (rotation + translation).
pub fn hk_to_ni_transform_copy(e: &mut Engine, destination: Ptr, source: Ptr) -> Ptr {
    let rotation = Ptr::new(typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, source)
    ));
    typed_call!(
        FAMILY,
        0x0062_4b10,
        hk_to_ni_rotation_copy(e, destination, rotation)
    );
    let translation = typed_call!(
        dispatch::FAMILY,
        0x0043_6aa0,
        dispatch::refs::position(e, source)
    );
    typed_call!(
        cell_refs::FAMILY,
        0x0045_8620,
        cell_refs::tes_p2::fn_00458620(
            e,
            Ptr::new(destination.addr().wrapping_add(0x24)),
            translation
        )
    );
    destination
}

// Typed from 00624b10
/// Copies the three 16-byte rows of a Havok matrix at `source` into columns of a `NiMatrix3` at `destination`.
pub fn hk_to_ni_rotation_copy(e: &mut Engine, destination: Ptr, source: Ptr) -> Ptr {
    e.with_stack(0x0c, |e, point| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
        for index in 0..3u32 {
            let row = typed_call!(
                dispatch::FAMILY,
                0x004b_4cf0,
                dispatch::scene::plane(e, source, index)
            );
            typed_call!(
                cell_refs::FAMILY,
                0x004a_3970,
                cell_refs::reference_lifecycle::bgsdecalmanager_initialize(e, point, row)
            );
            typed_call!(
                dispatch::FAMILY,
                0x0047_69c0,
                dispatch::math::set_column(e, word_as(destination), index, word_as(point))
            );
        }
    });
    destination
}

// Typed from 00624bb0
/// Tests flag 8 on `this` via `0047b4d0` and returns its `EAX`.
pub fn collision_object_flag_8(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(typed_call!(
        forms::FAMILY,
        0x0047_b4d0,
        forms::methods::get_step(e, this, 8)
    ))
}

// Typed from 00624bd0
/// Zeroes the active-island counter at `011f942c`.
pub fn clear_active_island_counter(e: &mut Engine) {
    e.set_global(ACTIVE_ISLAND_COUNTER, 0u32);
}

// Typed from 00624be0
/// Adjusts `this` by `-4` and tail-jumps to `FOIslandActivationListener`'s deleting destructor `00624190`.
pub fn fo_island_listener_entity_deleting_thunk(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_4190,
        crate::havok::collision_listener::delete_cell_listener(
            e,
            crate::word_as(this.addr().wrapping_sub(4)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 006286f0
/// Builds the bounding box over `this`'s six wall objects (`+0x08..+0x1c`) and enforces it on the cell's physics lists.
pub fn loaded_area_bound_update(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.with_stack(0x60, |e, locals| {
        let bounds = locals;
        let max = locals.byte_add(0x20);
        let min = locals.byte_add(0x30);
        let object_box = locals.byte_add(0x40);
        typed_call!(
            cell_refs::FAMILY,
            0x0043_7c10,
            cell_refs::methods::extradataobjects_construct_2(e, bounds)
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, min));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, max));
        let lowest = f32::from_bits(x87_quiet_bits(e.global::<u32>(LOWEST_FLOAT_GLOBAL)));
        typed_call!(
            cell_refs::FAMILY,
            0x0045_89c0,
            cell_refs::tes_p2::fn_004589c0(e, max, lowest)
        );
        let highest = f32::from_bits(x87_quiet_bits(e.global::<u32>(HIGHEST_FLOAT_GLOBAL)));
        typed_call!(
            cell_refs::FAMILY,
            0x0045_89c0,
            cell_refs::tes_p2::fn_004589c0(e, min, highest)
        );
        for index in 0..6u32 {
            typed_call!(
                cell_refs::FAMILY,
                0x0043_7c10,
                cell_refs::methods::extradataobjects_construct_2(e, object_box)
            );
            let object = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, t + index * 4 + 8)
            );
            typed_call!(
                FAMILY,
                0x0062_88c0,
                proxy_get_aabb(e, Ptr::new(object), object_box)
            );
            typed_call!(
                FAMILY,
                0x0062_8640,
                area_bound::set_maximum(e, max, max, object_box.byte_add(0x10))
            );
            typed_call!(
                FAMILY,
                0x0062_85e0,
                area_bound::set_minimum(e, min, min, object_box)
            );
        }
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f10,
            crate::cell_refs::decal_picks::fn_004a3f10(
                e,
                crate::word_as(bounds),
                crate::word_as(min)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f10,
            crate::cell_refs::decal_picks::fn_004a3f10(
                e,
                crate::word_as(bounds.byte_add(0x10)),
                crate::word_as(max)
            )
        );
        let cell = e.mem.u32(t + 0x20);
        let cell_object = typed_call!(
            game_update::FAMILY,
            0x0045_43c0,
            game_update::cell_frame::cell_havok_world(e, cell)
        );
        let data = if cell_object != 0 {
            typed_call!(
                cell_refs::FAMILY,
                0x0054_1c80,
                cell_refs::operations::tesobjectcell_query(e, Ptr::new(cell_object))
            )
        } else {
            0
        };
        if data != 0 {
            let first_array = data + 0x28;
            let second_array = data + 0x34;
            let objects = typed_call!(FAMILY, 0x0062_88a0, world_phantoms_array(e, Ptr::new(data)));
            typed_call!(
                FAMILY,
                0x0062_8df0,
                loaded_area_bound_check_phantoms(e, this, bounds, objects, data)
            );
            typed_call!(
                FAMILY,
                0x0062_8980,
                loaded_area_bound_check_islands(e, this, bounds, Ptr::new(first_array))
            );
            typed_call!(
                FAMILY,
                0x0062_8980,
                loaded_area_bound_check_islands(e, this, bounds, Ptr::new(second_array))
            );
        }
    });
}

// Typed from 006288a0
/// Returns `this + 0x110`.
pub fn world_phantoms_array(_e: &mut Engine, this: Ptr) -> Ptr {
    this.byte_add(0x110)
}

// Typed from 006288c0
/// Writes a proxy's AABB (`+0xb0`) into `out`, or constructs a zero-vector box when `004ae750` returns null.
pub fn proxy_get_aabb(e: &mut Engine, this: Ptr, out: Ptr) {
    let proxy = typed_call!(
        dispatch::FAMILY,
        0x004a_e750,
        dispatch::scene::character_proxy(e, this)
    );
    if proxy != 0 {
        typed_call!(crt::FAMILY, 0x00a2_9680, crt::ni_alloc::empty(e); words this);
        let bounds = typed_call!(
            ai::FAMILY,
            0x0098_4230,
            ai::fields::run_member_address_at_b0(e, Ptr::new(proxy))
        );
        typed_call!(FAMILY, 0x0062_81a0, area_bound::copy_box(e, out, bounds));
        typed_call!(crt::FAMILY, 0x00a2_9680, crt::ni_alloc::empty(e); words this);
    } else {
        e.with_stack(BOX_SIZE, |e, local| {
            let first = typed_call!(scene::FAMILY, 0x0045_8b20, scene::frame::zero_vector(e));
            let second = typed_call!(scene::FAMILY, 0x0045_8b20, scene::frame::zero_vector(e));
            let made = typed_call!(
                FAMILY,
                0x0062_8950,
                aabb_from_min_max(e, local, second, first)
            );
            typed_call!(FAMILY, 0x0062_81a0, area_bound::copy_box(e, out, made));
        });
    }
}

// Typed from 00628950
/// Copies `min` to `this` and `max` to `this + 0x10` via `004a3c90`, returning `this`.
pub fn aabb_from_min_max(e: &mut Engine, this: Ptr, min: Ptr, max: Ptr) -> Ptr {
    typed_call!(
        dispatch::FAMILY,
        0x004a_3c90,
        dispatch::math::copy_16(e, this, min)
    );
    typed_call!(
        dispatch::FAMILY,
        0x004a_3c90,
        dispatch::math::copy_16(e, this.byte_add(0x10), max)
    );
    this
}

// Typed from 00628980
/// Collects out-of-bounds entities from `groups` (excluding kinds 4, 5, 7) and relocates each unique body via `00628f90`.
pub fn loaded_area_bound_check_islands(e: &mut Engine, this: Ptr, bounds: Ptr, groups: Ptr) {
    e.with_stack(BOX_SIZE + 8 + LIST_SIZE * 3, |e, locals| {
        let object_box = locals;
        let reference_slot = locals.byte_add(BOX_SIZE).addr();
        let gathered = locals.byte_add(BOX_SIZE + 8);
        let done = locals.byte_add(BOX_SIZE + 8 + LIST_SIZE);
        let for_key = locals.byte_add(BOX_SIZE + 8 + 2 * LIST_SIZE);
        typed_call!(
            cell_refs::FAMILY,
            0x0043_7c10,
            cell_refs::methods::extradataobjects_construct_2(e, object_box)
        );
        typed_call!(
            env::FAMILY,
            0x0062_99a0,
            env::loadedareabound::fn_006299a0(e, gathered)
        );
        let mut group = 0i32;
        while group < typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, groups)) as i32 {
            let element = typed_call!(
                env::FAMILY,
                0x0062_9ab0,
                env::loadedareabound::fn_00629ab0(e, groups, group)
            )
            .addr();
            let item = e.mem.u32(element);
            let actor = typed_call!(
                ai::FAMILY,
                0x0096_11e0,
                ai::actor_frame::word_at_18(e, Ptr::new(item))
            );
            let element = typed_call!(
                env::FAMILY,
                0x0062_9ab0,
                env::loadedareabound::fn_00629ab0(e, groups, group)
            )
            .addr();
            let item = e.mem.u32(element);
            let inner = typed_call!(
                FAMILY,
                0x0062_4700,
                island_entities_array(e, Ptr::new(item))
            );
            let mut index = 0i32;
            while index < typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, inner)) as i32 {
                let element = typed_call!(
                    env::FAMILY,
                    0x0062_9ab0,
                    env::loadedareabound::fn_00629ab0(e, Ptr::new(inner), index)
                )
                .addr();
                let item = e.mem.u32(element);
                let object = typed_call!(
                    dispatch::FAMILY,
                    0x0046_0140,
                    dispatch::refs::at_10(e, Ptr::new(item))
                )
                .addr();
                if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, object)) != 0
                    && !box_contains_and_overlaps(e, bounds, object, actor, object_box)
                {
                    let reference = typed_call!(
                        forms::FAMILY,
                        0x004b_59f0,
                        forms::operations::globalfunc_query_in_order(e, Ptr::new(object))
                    );
                    e.mem.set_u32(reference_slot, reference);
                    if reference != 0
                        && typed_call!(
                            forms::FAMILY,
                            0x0051_7670,
                            forms::operations::query_plus_e0(e, Ptr::new(reference))
                        ) != 4
                        && typed_call!(
                            forms::FAMILY,
                            0x0051_7670,
                            forms::operations::query_plus_e0(e, Ptr::new(reference))
                        ) != 5
                        && typed_call!(
                            forms::FAMILY,
                            0x0051_7670,
                            forms::operations::query_plus_e0(e, Ptr::new(reference))
                        ) != 7
                    {
                        typed_call!(
                            env::FAMILY,
                            0x0062_99c0,
                            env::loadedareabound::fn_006299c0(
                                e,
                                gathered,
                                Ptr::new(reference_slot)
                            )
                        );
                    }
                }
                index += 1;
            }
            group += 1;
        }
        typed_call!(
            env::FAMILY,
            0x0062_99a0,
            env::loadedareabound::fn_006299a0(e, done)
        );
        let mut index = 0i32;
        while index < typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, gathered)) as i32 {
            let element = typed_call!(
                env::FAMILY,
                0x0062_9ab0,
                env::loadedareabound::fn_00629ab0(e, gathered, index)
            );
            let found = typed_call!(
                env::FAMILY,
                0x0062_9f10,
                env::loadedareabound::fn_00629f10(e, done, element, 0, -1)
            );
            if found == -1 {
                let element = typed_call!(
                    env::FAMILY,
                    0x0062_9ab0,
                    env::loadedareabound::fn_00629ab0(e, gathered, index)
                )
                .addr();
                let reference = e.mem.u32(element);
                let key = typed_call!(
                    forms::FAMILY,
                    0x004b_5a80,
                    forms::operations::globalfunc_query_3(e, Ptr::new(reference))
                );
                typed_call!(
                    env::FAMILY,
                    0x0062_99a0,
                    env::loadedareabound::fn_006299a0(e, for_key)
                );
                typed_call!(
                    FAMILY,
                    0x0062_8f90,
                    loaded_area_bound_warp_body(e, this, key, for_key.addr())
                );
                let mut added = 0i32;
                while added
                    < typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, for_key)) as i32
                {
                    let element = typed_call!(
                        env::FAMILY,
                        0x0062_9ab0,
                        env::loadedareabound::fn_00629ab0(e, for_key, added)
                    );
                    typed_call!(
                        env::FAMILY,
                        0x0062_99c0,
                        env::loadedareabound::fn_006299c0(e, done, element)
                    );
                    added += 1;
                }
                typed_call!(
                    env::FAMILY,
                    0x0062_9b40,
                    env::loadedareabound::fn_00629b40(e, for_key)
                );
            }
            index += 1;
        }
        typed_call!(
            env::FAMILY,
            0x0062_9b40,
            env::loadedareabound::fn_00629b40(e, done)
        );
        typed_call!(
            env::FAMILY,
            0x0062_9b40,
            env::loadedareabound::fn_00629b40(e, gathered)
        );
    });
}

// Typed from 00628c50
/// Tests x/y/z overlap of AABBs `this` and `other` (`this.min <= other.max && other.min <= this.max`).
pub fn aabb_overlaps_box(e: &mut Engine, this: Ptr, other: Ptr) -> u32 {
    e.with_stack(0x30, |e, locals| {
        let low = locals;
        let high = locals.byte_add(0x10);
        let both = locals.byte_add(0x20);
        typed_call!(
            cell_refs::FAMILY,
            0x0045_8a60,
            cell_refs::tes_p2::fn_00458a60(e, this, low, other.byte_add(0x10))
        );
        typed_call!(
            cell_refs::FAMILY,
            0x0045_8a60,
            cell_refs::tes_p2::fn_00458a60(e, other, high, this.byte_add(0x10))
        );
        typed_call!(FAMILY, 0x0062_8cc0, vector_and_lanes(e, both, low, high));
        u32::from(typed_call!(
            cell_refs::FAMILY,
            0x0045_8990,
            cell_refs::tes_p2::fn_00458990(e, both, 7)
        ))
    })
}

// Typed from 00628cc0
/// Bitwise-ANDs four 32-bit lanes from `a` and `b` (`ANDPS`) and stores them into `this`.
pub fn vector_and_lanes(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr) {
    let right = maths::load(e, b.addr());
    let left = maths::load(e, a.addr());
    maths::store(e, this.addr(), ragdoll_motion::andps(left, right));
}

// Typed from 00628d10
/// Tests x/y/z containment of `other` within `this`, storing the result byte at `out` via `00622570`.
pub fn aabb_contains_box(e: &mut Engine, this: Ptr, out: Ptr, other: Ptr) -> Ptr {
    let inside = e.with_stack(0x30, |e, locals| {
        let low = locals;
        let high = locals.byte_add(0x10);
        let both = locals.byte_add(0x20);
        typed_call!(
            cell_refs::FAMILY,
            0x0045_8a60,
            cell_refs::tes_p2::fn_00458a60(e, this, low, other)
        );
        typed_call!(
            cell_refs::FAMILY,
            0x0045_8a60,
            cell_refs::tes_p2::fn_00458a60(e, other.byte_add(0x10), high, this.byte_add(0x10))
        );
        typed_call!(FAMILY, 0x0062_8cc0, vector_and_lanes(e, both, low, high));
        typed_call!(
            cell_refs::FAMILY,
            0x0045_8990,
            cell_refs::tes_p2::fn_00458990(e, both, 7)
        )
    });
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_2570,
        crate::havok::cell_mopp::construct_bool(
            e,
            crate::word_as(out),
            crate::word_as(u32::from(inside))
        )
    );
    out
}

// Typed from 00628da0
/// Clears `this + 0x20`, releases the six `NiPointer` walls at `+0x08..+0x1c`, and tears down `+0x24`.
pub fn loaded_area_bound_clear(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t + 0x20, 0);
    for index in 0..6u32 {
        typed_call!(
            scene::FAMILY,
            0x0066_b0d0,
            scene::helpers::pointer_assign(e, Ptr::new(t + index * 4 + 8), Ptr::new(0))
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(t + 0x24))
    );
}

// Typed from 00628df0
/// Warps any layer-`0x1e` actor phantom in `objects` whose AABB lies outside `bounds`.
pub fn loaded_area_bound_check_phantoms(
    e: &mut Engine,
    this: Ptr,
    bounds: Ptr,
    objects: Ptr,
    owner: u32,
) {
    e.with_stack(BOX_SIZE + 4, |e, locals| {
        let object_box = locals;
        let type_word = locals.byte_add(BOX_SIZE);
        typed_call!(
            cell_refs::FAMILY,
            0x0043_7c10,
            cell_refs::methods::extradataobjects_construct_2(e, object_box)
        );
        let mut index = 0i32;
        while index < typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, objects)) as i32 {
            let element = typed_call!(
                env::FAMILY,
                0x0062_9ab0,
                env::loadedareabound::fn_00629ab0(e, objects, index)
            )
            .addr();
            let item = e.mem.u32(element);
            let object = typed_call!(
                dispatch::FAMILY,
                0x0046_0140,
                dispatch::refs::at_10(e, Ptr::new(item))
            )
            .addr();
            if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, object)) != 0
                && !box_contains_and_overlaps(e, bounds, object, owner, object_box)
            {
                let word = typed_call!(
                    dispatch::FAMILY,
                    0x0043_b540,
                    dispatch::scene::handle_3d(e, Ptr::new(object))
                );
                typed_call!(
                    dispatch::FAMILY,
                    0x008c_71b0,
                    dispatch::refs::store_word(e, type_word, word)
                );
                if typed_call!(FAMILY, 0x0043_b4d0, filter::layer_of(e, type_word)) == 0x1e {
                    let reference = engine_core::typed_call!(
                        crate::env::FAMILY,
                        0x0062_b4e0,
                        crate::env::shape::collidable_reference(e, crate::word_as(object))
                    )
                    .addr();
                    if reference != 0 && e.vcall(reference, REFR_SLOT_100, &[]).bool() {
                        typed_call!(
                            env::FAMILY,
                            0x0062_95e0,
                            env::loadedareabound::loaded_area_bound_warp_actor(
                                e,
                                word_as(this),
                                Ptr::new(reference)
                            )
                        );
                    }
                }
            }
            index += 1;
        }
    });
}

// Typed from 00628f30
/// Sets (`set != 0`) or clears (`00628f70`) `mask` bits in the flag word at `this + 0x10`.
pub fn set_or_clear_flags_10(e: &mut Engine, this: Ptr, mask: u32, set: u8) {
    if set != 0 {
        let flags = e.mem.u32(this.addr() + 0x10) | mask;
        e.mem.set_u32(this.addr() + 0x10, flags);
    } else {
        typed_call!(FAMILY, 0x0062_8f70, clear_flags_10(e, this, mask));
    }
}

// Typed from 00628f70
/// Clears the `mask` bits in the flag word at `this + 0x10`.
pub fn clear_flags_10(e: &mut Engine, this: Ptr, mask: u32) {
    let flags = !mask & e.mem.u32(this.addr() + 0x10);
    e.mem.set_u32(this.addr() + 0x10, flags);
}

// Typed from 00628f90
/// Warps an out-of-bounds rigid body (or its constraint group) to a valid location, honoring JIP seam `00629006`.
pub fn loaded_area_bound_warp_body(e: &mut Engine, this: Ptr, reference: u32, out: u32) {
    if reference == 0 {
        return;
    }
    if typed_call!(
        cell_refs::FAMILY,
        0x0056_31e0,
        cell_refs::operations::tesobjectrefr_test(e, Ptr::new(reference), 0x20)
    ) {
        return;
    }
    e.with_stack(0x250, |e, frame| {
        let at = |n: u32| frame.addr() + 0x250 - n;
        let model = typed_call!(
            dispatch::FAMILY,
            0x0043_b560,
            dispatch::scene::loaded_handle(e, Ptr::new(reference))
        );
        let collidable = engine_core::typed_call!(crate::env::FAMILY, 0x0062_b4e0, crate::env::shape::collidable_reference(e, crate::word_as(model))).addr();
        let jip = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
            e.site(0x0062_9006, &[collidable])
        } else {
            None
        };
        match jip {
            Some(0) => {}
            Some(_) => return,
            None => {
                typed_call!(
                    leaf::FAMILY,
                    0x0068_15c0,
                    leaf::same_word(e, at(0x28))
                );
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_ded0, crate::cell_refs::refr_updates::fn_0056ded0(e, crate::word_as(at(0x70))));
            }
        }
        e.vcall(reference, 0xf4, &args![at(0x70)]);
        typed_call!(
            dispatch::FAMILY,
            0x0047_6a80,
            dispatch::math::transform_new(e, word_as(at(0xa4)))
        );
        typed_call!(
            FAMILY,
            0x0062_4ad0,
            hk_to_ni_transform_copy(e, Ptr::new(at(0xa4)), Ptr::new(at(0x70)))
        );
        typed_call!(
            env::FAMILY,
            0x0062_96d0,
            env::loadedareabound::loaded_area_bound_find_warp_location(
                e,
                word_as(this),
                Ptr::new(collidable),
                Ptr::new(at(0x80)),
                Ptr::new(at(0x28))
            )
        );
        let mut found = false;
        typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(e, word_as(at(0x28)), word_as(at(0xb4)), word_as(at(0x80)))
        );
        let entity = typed_call!(
            dispatch::FAMILY,
            0x0062_0b80,
            dispatch::scene::word_8(e, reference)
        );
        let mut index = 0i32;
        while index
            < typed_call!(
                FAMILY,
                0x00c9_c380,
                methods::hkpentity_get_offset(e, Ptr::new(entity))
            )
            && !found
        {
            let item = typed_call!(
                FAMILY,
                0x00c9_c390,
                simulation_operations::hkpentity_get(e, Ptr::new(entity), index)
            );
            let object = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item));
            let kind = e.vcall(object, 0x20, &args![]).u32();
            found = kind != KIND_NOT_FOUND;
            index = index.wrapping_add(1);
        }
        if found {
            let items = at(0xcc);
            typed_call!(
                env::FAMILY,
                0x0062_99a0,
                env::loadedareabound::fn_006299a0(e, Ptr::new(items))
            );
            typed_call!(
                FAMILY,
                0x00c8_09e0,
                world_shapes::bhkutilfunctions_update_in_order(e, Ptr::new(entity), Ptr::new(items))
            );
            let bounds = at(0xf0);
            typed_call!(
                cell_refs::FAMILY,
                0x0043_7c10,
                cell_refs::methods::extradataobjects_construct_2(e, Ptr::new(bounds))
            );
            typed_call!(FAMILY, 0x0062_95a0, aabb_set_empty(e, Ptr::new(bounds)));
            let data = e.vcall(reference, 0x94, &args![]).u32();
            let mut item = 0i32;
            while item
                < typed_call!(
                    leaf::FAMILY,
                    0x0072_6070,
                    leaf::word_at_4(e, items)
                ) as i32
            {
                typed_call!(
                    cell_refs::FAMILY,
                    0x0043_7c10,
                    cell_refs::methods::extradataobjects_construct_2(e, Ptr::new(at(0x120)))
                );
                let filler = typed_call!(
                    ai::FAMILY,
                    0x0062_86d0,
                    ai::methods::low_process_get_number_of_items_activated(e, Ptr::new(data))
                ) as u32;
                let element = typed_call!(
                    env::FAMILY,
                    0x0062_9ab0,
                    env::loadedareabound::fn_00629ab0(e, Ptr::new(items), item)
                )
                .addr();
                let word = e.mem.u32(element);
                let inner = typed_call!(
                    dispatch::FAMILY,
                    0x0046_0140,
                    dispatch::refs::at_10(e, Ptr::new(word))
                );
                let source = typed_call!(
                    scene::FAMILY,
                    0x007d_6bb0,
                    scene::frame::member_at_14(e, inner)
                );
                e.vcall(filler, 0x3c, &args![source, at(0x120)]);
                typed_call!(
                    FAMILY,
                    0x0062_9560,
                    aabb_include_point(e, Ptr::new(bounds), at(0x110))
                );
                typed_call!(
                    FAMILY,
                    0x0062_9560,
                    aabb_include_point(e, Ptr::new(bounds), at(0x120))
                );
                item = item.wrapping_add(1);
            }
            let offset_z = typed_call!(
                cell_refs::FAMILY,
                0x004a_51b0,
                cell_refs::methods::bgsprimitive_get_stride(e, Ptr::new(at(0xb4)), 2)
            );
            let top = typed_call!(
                dispatch::FAMILY,
                0x0056_0d30,
                dispatch::math::lane(e, Ptr::new(at(0xe0)), 2)
            )
            .addr();
            let bottom = typed_call!(
                dispatch::FAMILY,
                0x0056_0d30,
                dispatch::math::lane(e, Ptr::new(bounds), 2)
            )
            .addr();
            let height = x87_sub(x87_load32(e.mem.u32(top)), x87_m32(e.mem.u32(bottom)));
            let raised = x87_add(height, x87_m32(e.mem.u32(offset_z)));
            e.mem.set_u32(offset_z, x87_store32(raised));

            let mut item = 0i32;
            while item
                < typed_call!(
                    leaf::FAMILY,
                    0x0072_6070,
                    leaf::word_at_4(e, items)
                ) as i32
            {
                let position = at(0x138);
                typed_call!(
                    leaf::FAMILY,
                    0x0068_15c0,
                    leaf::same_word(e, position)
                );
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_ded0, crate::cell_refs::refr_updates::fn_0056ded0(e, crate::word_as(at(0x180))));
                e.vcall(reference, 0xf4, &args![at(0x180)]);
                typed_call!(
                    dispatch::FAMILY,
                    0x0047_6a80,
                    dispatch::math::transform_new(e, word_as(at(0x1b4)))
                );
                typed_call!(
                    FAMILY,
                    0x0062_4ad0,
                    hk_to_ni_transform_copy(e, Ptr::new(at(0x1b4)), Ptr::new(at(0x180)))
                );
                let moved = typed_call!(
                    pathing::FAMILY,
                    0x0043_9e90,
                    pathing::point::add(e, word_as(at(0x190)), word_as(at(0x1c0)), word_as(at(0xb4)))
                )
                .addr();
                for word in 0..3u32 {
                    let value = e.mem.u32(moved.wrapping_add(4 * word));
                    e.mem.set_u32(position + 4 * word, value);
                }
                let element = typed_call!(
                    env::FAMILY,
                    0x0062_9ab0,
                    env::loadedareabound::fn_00629ab0(e, Ptr::new(items), item)
                )
                .addr();
                let word = e.mem.u32(element);
                let actor = typed_call!(
                    forms::FAMILY,
                    0x004b_5a80,
                    forms::operations::globalfunc_query_3(e, Ptr::new(word))
                );
                if reference != actor {
                    let element = typed_call!(
                        env::FAMILY,
                        0x0062_9ab0,
                        env::loadedareabound::fn_00629ab0(e, Ptr::new(items), item)
                    );
                    typed_call!(
                        env::FAMILY,
                        0x0062_99c0,
                        env::loadedareabound::fn_006299c0(e, Ptr::new(out), element)
                    );
                }
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_10f0, crate::cell_refs::object_refr::fn_005610f0(e, crate::word_as(actor), crate::word_as(position)));
                let small = f32::from_bits(x87_quiet_bits(e.global::<u32>(SMALL_Z_BUMP_GLOBAL)));
                typed_call!(
                    cell_refs::FAMILY,
                    0x0055_32a0,
                    cell_refs::cell_state::create_vector(e, Ptr::new(at(0x1e0)), 0.0, 0.0, small, 0.0)
                );
                typed_call!(
                    cell_refs::FAMILY,
                    0x0055_32a0,
                    cell_refs::cell_state::create_vector(e, Ptr::new(at(0x1f0)), 0.0, 0.0, 0.0, 0.0)
                );
                typed_call!(
                    FAMILY,
                    0x0056_1690,
                    keyframe::object_set_linear_velocity(e, Ptr::new(actor), Ptr::new(at(0x1e0)))
                );
                typed_call!(
                    FAMILY,
                    0x0056_17c0,
                    keyframe::object_set_angular_velocity(e, Ptr::new(actor), Ptr::new(at(0x1f0)))
                );
                item = item.wrapping_add(1);
            }
            if collidable != 0
                && e.vcall(collidable, REFR_SLOT_100, &args![]).u8() != 0
                && e.mem.u32(collidable + 0xb0) != 0
            {
                let word = typed_call!(
                    ai::FAMILY,
                    0x0093_1ed0,
                    ai::movement::controller_word(e, Ptr::new(collidable), at(0x1f8))
                );
                let value = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, word)
                );
                let answer = e.vcall(collidable, REFR_GET_3D, &args![]).u32();
                let target = e.mem.u32(collidable + 0xb0);
                typed_call!(
                    FAMILY,
                    0x00ca_2ad0,
                    triangle_and_weapon_shapes::support_21_without_nodes_the_attempt_flag_is_raised_and_given_up_after_five_state::without_nodes_the_attempt_flag_is_raised_and_given_up_after_five(
                        e,
                        target,
                        answer,
                        value
                    )
                );
            }
            typed_call!(
                env::FAMILY,
                0x0062_9b40,
                env::loadedareabound::fn_00629b40(e, Ptr::new(items))
            );
        }
        if !found {
            let bounds = at(0x220);
            typed_call!(
                cell_refs::FAMILY,
                0x0043_7c10,
                cell_refs::methods::extradataobjects_construct_2(e, Ptr::new(bounds))
            );
            typed_call!(
                FAMILY,
                0x00c8_d390,
                ragdoll_motion::get_aabb_local(e, word_as(reference), Ptr::new(bounds))
            );
            let top_slot = typed_call!(
                dispatch::FAMILY,
                0x0056_0d30,
                dispatch::math::lane(e, Ptr::new(at(0x210)), 2)
            )
            .addr();
            let top = f32::from_bits(x87_quiet_bits(e.mem.u32(top_slot)));
            let first = f64::from(typed_call!(
                cell_refs::FAMILY,
                0x0045_87d0,
                cell_refs::tes_p2::fn_004587d0(e, top)
            ));
            let bottom_slot = typed_call!(
                dispatch::FAMILY,
                0x0056_0d30,
                dispatch::math::lane(e, Ptr::new(bounds), 2)
            )
            .addr();
            let bottom = f32::from_bits(x87_quiet_bits(e.mem.u32(bottom_slot)));
            let second = f32::from_bits(x87_store32(f64::from(typed_call!(
                cell_refs::FAMILY,
                0x0045_87d0,
                cell_refs::tes_p2::fn_004587d0(e, bottom)
            ))));
            let third = f64::from(typed_call!(
                pathing::FAMILY,
                0x0040_8840,
                pathing::point::abs(e, second)
            ));
            let lift = x87_store32(x87_add(third, first));
            let height = typed_call!(
                cell_refs::FAMILY,
                0x004a_51b0,
                cell_refs::methods::bgsprimitive_get_stride(e, Ptr::new(at(0x28)), 2)
            );
            let raised = x87_add(x87_load32(e.mem.u32(height)), x87_m32(lift));
            e.mem.set_u32(height, x87_store32(raised));
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_10f0, crate::cell_refs::object_refr::fn_005610f0(e, crate::word_as(reference), crate::word_as(at(0x28))));
            let small = f32::from_bits(x87_quiet_bits(e.global::<u32>(SMALL_Z_BUMP_GLOBAL)));
            typed_call!(
                cell_refs::FAMILY,
                0x0055_32a0,
                cell_refs::cell_state::create_vector(e, Ptr::new(at(0x240)), 0.0, 0.0, small, 0.0)
            );
            typed_call!(
                FAMILY,
                0x0056_1690,
                keyframe::object_set_linear_velocity(e, Ptr::new(reference), Ptr::new(at(0x240)))
            );
        }
    });
}

// Typed from 00629560
/// Expands AABB `this` (`min` at `+0`, `max` at `+0x10`) to enclose the vector at `value`.
pub fn aabb_include_point(e: &mut Engine, this: Ptr, value: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x0062_85e0,
        area_bound::set_minimum(e, this, this, Ptr::new(value))
    );
    typed_call!(
        FAMILY,
        0x0062_8640,
        area_bound::set_maximum(
            e,
            Ptr::new(base + 0x10),
            Ptr::new(base + 0x10),
            Ptr::new(value)
        )
    );
}

// Typed from 006295a0
/// Initializes AABB `this` to inverted limits (`min = 0104da48`, `max = 0104e148`).
pub fn aabb_set_empty(e: &mut Engine, this: Ptr) {
    let first = f32::from_bits(x87_quiet_bits(e.global::<u32>(HIGHEST_FLOAT_GLOBAL)));
    typed_call!(
        cell_refs::FAMILY,
        0x0045_89c0,
        cell_refs::tes_p2::fn_004589c0(e, this, first)
    );
    let second = f32::from_bits(x87_quiet_bits(e.global::<u32>(LOWEST_FLOAT_GLOBAL)));
    typed_call!(
        cell_refs::FAMILY,
        0x0045_89c0,
        cell_refs::tes_p2::fn_004589c0(e, Ptr::new(this.addr() + 0x10), second)
    );
}

// Typed from 00631180
/// Allocates and constructs a `WaterZone` (0x20 bytes) and stores `004e59f0(reference, 0, 0.0)` at `+0x1c`.
pub fn water_zone_create(e: &mut Engine, _this: Ptr, reference: u32, second: u32) -> u32 {
    let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0x20)).addr();
    let zone = if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0063_1230,
            water_zone_construct(e, Ptr::new(block), reference, second)
        )
        .addr()
    };
    let tes: u32 = e.global(TES_SINGLETON_GLOBAL);
    let object = typed_call!(
        multibound::FAMILY,
        0x0070_ec90,
        multibound::getters::word_at_64(e, Ptr::new(tes))
    );
    let value = e
        .call(
            LOOKUP_WATER_FOR_REFERENCE,
            &args![object, reference, 0u32, 0.0f32.to_bits()],
        )
        .u32();
    e.mem.set_u32(zone + 0x1c, value);
    zone
}

// Typed from 00631230
/// Constructs a `WaterZone` (`0061fc10`, vtable `0104e4b0`, height float at `+0x18`, `+0x1c = 0`).
pub fn water_zone_construct(e: &mut Engine, this: Ptr, reference: u32, second: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0061_fc10,
        run_0061fba0::zone_entry_construct(e, this, reference, second)
    );
    let base = this.addr();
    e.mem.set_u32(base, WATER_ZONE_VTABLE);
    let height = if reference != 0 {
        let data = e.vcall(reference, 0x1f4, &args![]).u32();
        x87_quiet_bits(e.mem.u32(data + 8))
    } else {
        0.0f32.to_bits()
    };
    e.mem.set_u32(base + 0x18, x87_quiet_bits(height));
    e.mem.set_u32(base + 0x1c, 0);
    this
}

// Typed from 006312d0
/// Removes the water zone looked up by `key` from every tracked reference's extra data and from `this + 0x14`.
pub fn water_listener_remove_zone(e: &mut Engine, this: Ptr, key: u32) {
    let object = engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_fe80,
        crate::env::water::water_entry(e, crate::word_as(key))
    );
    if object == 0 {
        return;
    }
    let mut node = typed_call!(
        scene::FAMILY,
        0x0082_5c00,
        scene::frame::word_at_14(e, Ptr::new(object))
    );
    while node != 0 {
        let reference = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, node + 0x10));
        if reference != 0 {
            loop {
                let extra = typed_call!(
                    scripts::FAMILY,
                    0x005d_43c0,
                    scripts::fields::tesscriptfunctions_member_address_at_44(e, reference)
                );
                if !typed_call!(
                    extra_data::FAMILY,
                    0x0042_f130,
                    extra_data::more_setters::water_zone_has(e, extra, object)
                ) {
                    break;
                }
                let extra = typed_call!(
                    scripts::FAMILY,
                    0x005d_43c0,
                    scripts::fields::tesscriptfunctions_member_address_at_44(e, reference)
                );
                typed_call!(
                    extra_data::FAMILY,
                    0x0042_f030,
                    extra_data::more_setters::update_water_zone(e, extra, object, 0)
                );
            }
        }
        node = typed_call!(
            FAMILY,
            0x0061_fef0,
            zone_target::next_entry(e, Ptr::new(node))
        );
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_05e0,
        crate::havok::zone_target::discard_target(
            e,
            crate::word_as(this.addr() + 0x14),
            crate::word_as(object)
        )
    );
}

// Typed from 00631370
/// Walks `this + 0x34`, pruning invalid or matching water-contact triples (with optional z-limit test).
pub fn water_listener_prune_contacts(
    e: &mut Engine,
    this: Ptr,
    matching: u32,
    check_distance: u8,
    keep: u8,
) {
    let list = this.addr().wrapping_add(0x34);
    let mut node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
    while node != 0 {
        let next = typed_call!(
            multibound::FAMILY,
            0x007b_52d0,
            multibound::getters::next_position(e, Ptr::new(list), Ptr::new(node))
        );
        let item_slot = typed_call!(
            multibound::FAMILY,
            0x0063_17a0,
            multibound::getters::item_address(e, Ptr::new(list), Ptr::new(node))
        );
        let triple = e.mem.u32(item_slot);
        let first = e.mem.u32(triple);
        if e.vcall(first, REFR_GET_3D, &args![]).u32() == 0 {
            engine_core::typed_call!(
                crate::env::FAMILY,
                0x0062_fc70,
                crate::env::water_listener::carry_out_removal(
                    e,
                    crate::word_as(this),
                    crate::word_as(triple)
                )
            );
            unlink_water_node(e, list, node);
            typed_call!(
                draw_f::FAMILY,
                0x0040_1030,
                draw_f::memory::operator_delete(e, Ptr::new(triple))
            );
        } else {
            let mut selected = matching == 0
                || e.mem.u32(triple) == matching
                || e.mem.u32(triple.wrapping_add(8)) == matching;
            if check_distance != 0 {
                selected = e.with_stack(0x20, |e, vectors| {
                    typed_call!(
                        cell_refs::FAMILY,
                        0x0043_7c10,
                        cell_refs::methods::extradataobjects_construct_2(e, vectors)
                    );
                    let second = e.mem.u32(triple.wrapping_add(4));
                    e.vcall(second, 0xf8, &args![vectors]);
                    let limit_slot = typed_call!(
                        dispatch::FAMILY,
                        0x0056_0d30,
                        dispatch::math::lane(e, vectors, 2)
                    )
                    .addr();
                    let third = e.mem.u32(triple.wrapping_add(8));
                    let record = e.vcall(third, 0x1f4, &args![]).u32();
                    let value = f32::from_bits(x87_quiet_bits(e.mem.u32(record.wrapping_add(8))));
                    let scaled = f64::from(typed_call!(
                        dispatch::FAMILY,
                        0x004a_3e90,
                        dispatch::math::havok_scale(e, value)
                    ));
                    let limit = x87_load32(e.mem.u32(limit_slot));
                    limit > scaled
                });
            }
            if selected {
                if keep == 0 {
                    engine_core::typed_call!(
                        crate::env::FAMILY,
                        0x0062_fc70,
                        crate::env::water_listener::carry_out_removal(
                            e,
                            crate::word_as(this),
                            crate::word_as(triple)
                        )
                    );
                }
                unlink_water_node(e, list, node);
                typed_call!(
                    draw_f::FAMILY,
                    0x0040_1030,
                    draw_f::memory::operator_delete(e, Ptr::new(triple))
                );
            }
        }
        node = next;
    }
}

// Typed from 00631540
/// Pushes the current pointer at `this` into the linked history at `+4` when non-null, then assigns `source`.
pub fn ni_pointer_list_push_front(e: &mut Engine, this: Ptr, source: Ptr) {
    if typed_call!(
        scene::FAMILY,
        0x0082_2510,
        scene::frame::word_equals(e, source, 0)
    ) & 0xff
        != 0
    {
        return;
    }
    if typed_call!(
        forms::FAMILY,
        0x0052_aa80,
        forms::fallout_shared::word_differs(e, this.addr(), 0)
    ) {
        let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 8)).addr();
        let node = if block != 0 {
            engine_core::typed_call!(
                crate::env::FAMILY,
                0x0063_17f0,
                crate::env::water::construct_link(e, crate::word_as(block), crate::word_as(this))
            )
            .addr()
        } else {
            0
        };
        let previous = e.mem.u32(this.addr() + 4);
        e.mem.set_u32(node + 4, previous);
        e.mem.set_u32(this.addr() + 4, node);
    }
    typed_call!(
        ai::FAMILY,
        0x006e_5cc0,
        ai::movement::ni_pointer_assign(e, this, source)
    );
}

// Typed from 00632f90
/// Destroys a `SettingT<BlendSettingCollection>`, unregistering via collection slot `+8` and calling `00404950`.
pub fn blend_setting_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), BLEND_SETTING_VTABLE);
    let collection = engine_core::typed_call!(
        crate::env::FAMILY,
        0x0063_2e20,
        crate::env::blend::collection(e)
    );
    e.vcall(collection, 0x8, &args![this]);
    typed_call!(
        magic::FAMILY,
        0x0040_4950,
        magic::effect_processing::effectitem_destruct(e, this)
    );
}

// Typed from 00633000
/// Constructs a word `SettingT<BlendSettingCollection>`, registering itself via collection slot `+4`.
pub fn blend_setting_construct(e: &mut Engine, this: Ptr, name: u32, value: u32) -> Ptr {
    typed_call!(
        magic::FAMILY,
        0x0040_4920,
        magic::lifecycle::effectitem_construct(e, this, Ptr::new(name), value)
    );
    e.mem.set_u32(this.addr(), BLEND_SETTING_VTABLE);
    let collection = engine_core::typed_call!(
        crate::env::FAMILY,
        0x0063_2e20,
        crate::env::blend::collection(e)
    );
    e.vcall(collection, 0x4, &args![this]);
    this
}

/// The 48 `unplaced-a-006` functions registered in the `havok` family.
#[rustfmt::skip]
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0061_f460, acoustic_space_listener_construct(Ptr) -> Ptr),
        entry!(0x0061_f4d0, bhk_entity_listener_construct(Ptr, u32) -> Ptr),
        entry!(0x0061_f550, bhk_entity_listener_deleting_destruct(Ptr, u32) -> Ptr),
        entry!(0x0061_f580, hkp_entity_listener_construct(Ptr) -> Ptr),
        entry!(0x0062_1480, bhk_world_from_hk_world(Ptr) -> u32),
        entry!(0x0062_14d0, character_proxy_point_query(u32, u32, u32, u32, u32) -> bool),
        entry!(0x0062_18d0, proxy_query_block_set_float(u32, u32)),
        entry!(0x0062_18f0, collision_dispatch_table_lookup(u32, u32, u32) -> u32),
        entry!(0x0062_1930, proxy_query_block_construct(u32) -> u32),
        entry!(0x0062_1990, vector_triple_construct(u32) -> u32),
        entry!(0x0062_19c0, proxy_touch_world_slot(u32)),
        entry!(0x0062_19f0, proxy_move_phantom(u32, u32)),
        entry!(0x0062_4210, island_activation_listener_destruct(Ptr)),
        entry!(0x0062_4230, fo_island_listener_destruct(Ptr)),
        entry!(0x0062_42a0, fo_island_listener_attach(Ptr, Ptr)),
        entry!(0x0062_42f0, fo_island_listener_detach(Ptr, Ptr)),
        entry!(0x0062_4340, fo_island_listener_on_entity(Ptr, Ptr)),
        entry!(0x0062_4560, increment_active_island_counter() -> u32),
        entry!(0x0062_4580, fo_island_listener_on_activate(Ptr, Ptr)),
        entry!(0x0062_4700, island_entities_array(Ptr) -> u32),
        entry!(0x0062_4720, fo_island_listener_on_deactivate(Ptr, Ptr)),
        entry!(0x0062_4ad0, hk_to_ni_transform_copy(Ptr, Ptr) -> Ptr),
        entry!(0x0062_4b10, hk_to_ni_rotation_copy(Ptr, Ptr) -> Ptr),
        entry!(0x0062_4bb0, collision_object_flag_8(Ptr) -> u32),
        entry!(0x0062_4bd0, clear_active_island_counter()),
        entry!(0x0062_4be0, fo_island_listener_entity_deleting_thunk(Ptr, u32) -> u32),
        entry!(0x0062_86f0, loaded_area_bound_update(Ptr)),
        entry!(0x0062_88a0, world_phantoms_array(Ptr) -> Ptr),
        entry!(0x0062_88c0, proxy_get_aabb(Ptr, Ptr)),
        entry!(0x0062_8950, aabb_from_min_max(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x0062_8980, loaded_area_bound_check_islands(Ptr, Ptr, Ptr)),
        entry!(0x0062_8c50, aabb_overlaps_box(Ptr, Ptr) -> u32),
        entry!(0x0062_8cc0, vector_and_lanes(Ptr, Ptr, Ptr)),
        entry!(0x0062_8d10, aabb_contains_box(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x0062_8da0, loaded_area_bound_clear(Ptr)),
        entry!(0x0062_8df0, loaded_area_bound_check_phantoms(Ptr, Ptr, Ptr, u32)),
        entry!(0x0062_8f30, set_or_clear_flags_10(Ptr, u32, u8)),
        entry!(0x0062_8f70, clear_flags_10(Ptr, u32)),
        entry!(0x0062_8f90, loaded_area_bound_warp_body(Ptr, u32, u32)),
        entry!(0x0062_9560, aabb_include_point(Ptr, u32)),
        entry!(0x0062_95a0, aabb_set_empty(Ptr)),
        entry!(0x0063_1180, water_zone_create(Ptr, u32, u32) -> u32),
        entry!(0x0063_1230, water_zone_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x0063_12d0, water_listener_remove_zone(Ptr, u32)),
        entry!(0x0063_1370, water_listener_prune_contacts(Ptr, u32, u8, u8)),
        entry!(0x0063_1540, ni_pointer_list_push_front(Ptr, Ptr)),
        entry!(0x0063_2f90, blend_setting_destruct(Ptr)),
        entry!(0x0063_3000, blend_setting_construct(Ptr, u32, u32) -> Ptr),
    ]
}
