//! The reference under the crosshair: `InterfaceManager`'s pick each frame (`0070bc20`), the third
//! person camera's shoulder offset (`0070c410`) and the collision handle the pick leaves out
//! (`0070c440`).
//!
//! The sums keep the exe's steps with the [`engine_core::x87`] helpers. The player, `TES` and the view
//! caster are read again for each call, as the exe reads them.

use engine_core::prelude::*;
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `InterfaceManager` (Xbox PDB), 0x580 bytes; the fields the pick uses.
    pub struct InterfaceManager: 0x580 {
        0x018 iPickDistance: i32,
        0x0fc pActivateRef: u32,
        0x100 pTelekinesisRef: u32,
        0x13c pViewCaster: u32,
    }
}

layout! {
    /// `PlayerCharacter` (Xbox PDB), 0xe50 bytes; the field [`fn_0070c410`] copies.
    pub struct PlayerCharacter: 0xe50 {
        0xd58 kCamera3rdPersonShoulderOffset: f32,
    }
}

/// The player character singleton pointer (`011dea3c`).
const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
/// The `TES` singleton pointer (`011dea10`), the `this` of the ray picks.
const TES_SINGLETON: u32 = 0x011d_ea10;
/// A flag word (`011e07d0`): when set, the eye position is the cached
/// first-person camera position.
const USE_CAMERA_POSITION: u32 = 0x011e_07d0;
/// The debug stage variable (`011d8a90`).
const STAGE: u32 = 0x011d_8a90;
/// Three INI settings (`bool`s) that select the pick-everything path.
const PICK_SETTINGS: [u32; 3] = [0x011d_8afc, 0x011c_a3ec, 0x011c_a394];
/// The float setting (`011d8b78`) given to `00631ab0`.
const VIEW_CASTER_SETTING: u32 = 0x011d_8b78;
/// `InterfaceManager::pActivatePickLocation` (Xbox PDB) `+0x104`: an `NiPoint3`.
const ACTIVATE_PICK_LOCATION: u32 = 0x104;
/// The argument passed through to `00631d60` (`+0x110`, `bFuzzyActivatePick`).
const FUZZY_ACTIVATE_PICK: u32 = 0x110;

fn copy_words(e: &mut Engine, source: u32, destination: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
}

// Typed from 0070bc20
/// Finds the reference under the crosshair, with the plain pick or the view caster by the
/// settings, and puts it, the point hit and the HUD's name in place.
pub fn fn_0070bc20(e: &mut Engine, this: Ptr<InterfaceManager>) {
    if typed_call!(
        crate::interface::FAMILY,
        0x0070_23a0,
        crate::interface::interface_cpp::fn_007023a0(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    e.with_stack(0x300, |e, frame| {
        let f = frame.addr();
        let position = f;
        let direction = f + 0x10;
        let rotation = f + 0x20;
        let pitch = f + 0x50;
        let product = f + 0x80;
        let shoulder = f + 0xb0;
        let pick = f + 0x100;
        let second_pick = f + 0x180;
        let ignore_handle = f + 0x200;
        let player_handle = f + 0x208;
        let eye_handle = f + 0x218;
        let hit_point = f + 0x220;
        let pick_end = f + 0x230;

        let mut menu = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_9030,
            crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(0x3ecu32))
        )
        .into_ret()
        .u32();
        if menu == 0 {
            menu = e.call(0x0076_bfe0, &args![]).u32();
        }
        let mut telekinesis_ref = 0u32;
        let mut activate_ref = 0u32;
        for vector in [position, direction, rotation, pitch] {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vector));
        }

        if e.global::<u32>(USE_CAMERA_POSITION) != 0 {
            let camera = typed_call!(
                crate::main_unit::FAMILY,
                0x0070_c3f0,
                crate::main_unit::methods::player_character_cached1st_person_camera_pos(
                    e,
                    crate::word_as(Ptr::<()>::new(e.global(PLAYER_SINGLETON)))
                )
            )
            .addr();
            copy_words(e, camera, position, 3);
        } else {
            let player = e.global::<u32>(PLAYER_SINGLETON);
            let eye = e.vcall(player, 0x1f4, &args![]).u32();
            copy_words(e, eye, position, 3);
            let eye_height = typed_call!(
                crate::main_unit::FAMILY,
                0x0070_c3b0,
                crate::main_unit::records::get_player_character_f_eye_height(
                    e,
                    crate::word_as(Ptr::<()>::new(e.global(PLAYER_SINGLETON)))
                )
            )
            .into_ret()
            .f32() as f64;
            let player = e.global::<u32>(PLAYER_SINGLETON);
            let scale = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_7400,
                crate::cell_refs::refr_ownership::scale(e, crate::word_as(player))
            )
            .into_ret()
            .f64();
            let z = x87_m32(e.mem.u32(position + 8));
            let raised = x87_store32(x87_add(x87_mul(scale, eye_height), z));
            e.mem.set_u32(position + 8, raised);
        }
        let player = e.global::<u32>(PLAYER_SINGLETON);
        if typed_call!(
            crate::forms::FAMILY,
            0x0052_4d10,
            crate::forms::fields::tesobjectweap_read_u8_at_64b(e, crate::word_as(player))
        )
        .into_ret()
        .bool()
        {
            let player = e.global::<u32>(PLAYER_SINGLETON);
            let offset: Ptr = typed_call!(
                crate::main_unit::FAMILY,
                0x0070_c410,
                crate::main_unit::activate_pick::fn_0070c410(
                    e,
                    crate::word_as(Ptr::<()>::new(player)),
                    crate::word_as(Ptr::<()>::new(shoulder))
                )
            )
            .into_ret()
            .ptr();
            typed_call!(
                crate::pathing::FAMILY,
                0x0063_c8a0,
                crate::pathing::point::add_to(e, crate::word_as(position), crate::word_as(offset))
            );
        }
        let player = e.global::<u32>(PLAYER_SINGLETON);
        let angle = e.vcall(player, 0x2bc, &args![0u32]).f32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(rotation),
                crate::word_as(angle)
            )
        );
        let player = e.global::<u32>(PLAYER_SINGLETON);
        let looking = typed_call!(
            crate::ai::FAMILY,
            0x0093_1d70,
            crate::ai::movement::looking(e, crate::word_as(player))
        )
        .into_ret()
        .f32();
        typed_call!(
            crate::forms::FAMILY,
            0x0052_4ac0,
            crate::forms::impact_records::nimatrix3_make_x_rotation(
                e,
                crate::word_as(pitch),
                crate::word_as(looking)
            )
        );
        let turned = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(
                e,
                crate::word_as(rotation),
                crate::word_as(product),
                crate::word_as(pitch)
            )
        )
        .addr();
        copy_words(e, turned, rotation, 9);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9f50,
            crate::cell_refs::reference_updates::multibound_matrix_get_axis(
                e,
                crate::word_as(rotation),
                crate::word_as(1u32),
                crate::word_as(direction)
            )
        );
        let pick_distance = e.get(this, InterfaceManager::iPickDistance);
        let max_distance = f32::from_bits(x87_store32(f64::from(pick_distance)));
        if menu == 0 {
            return;
        }

        e.set_global(STAGE, 1u32);
        let mut reference = 0u32;
        let mut distance = 0.0f32;
        let mut any_setting = false;
        for setting in PICK_SETTINGS {
            let at = typed_call!(
                crate::game_update::FAMILY,
                0x0040_8d60,
                crate::game_update::readers::setting_byte(e, crate::word_as(setting))
            )
            .into_ret()
            .u32();
            if e.mem.u8(at) != 0 {
                any_setting = true;
                break;
            }
        }
        if any_setting {
            typed_call!(
                crate::collision::FAMILY,
                0x00e9_8f20,
                crate::collision::pick_results::pick_construct(
                    e,
                    crate::word_as(pick),
                    crate::word_as(0u32),
                    crate::word_as(8u32)
                )
            );
            let player = e.global::<u32>(PLAYER_SINGLETON);
            typed_call!(
                crate::ai::FAMILY,
                0x0093_1ed0,
                crate::ai::movement::controller_word(
                    e,
                    crate::word_as(player),
                    crate::word_as(player_handle)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x008c_71b0,
                crate::dispatch::refs::store_word(
                    e,
                    crate::word_as(ignore_handle),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_39f0,
                crate::cell_refs::methods::bgsdecalmanager_set_mask(
                    e,
                    crate::word_as(ignore_handle),
                    crate::word_as(0x24u32)
                )
            );
            let pointer = typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3a20,
                crate::cell_refs::methods::bgsdecalmanager_get_shift(
                    e,
                    crate::word_as(player_handle)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::scripts::FAMILY,
                0x0059_ce80,
                crate::scripts::conditions::fn_0059ce80(
                    e,
                    crate::word_as(ignore_handle),
                    crate::word_as(pointer)
                )
            );
            if menu != 0
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_71c0,
                    crate::cell_refs::tes::fn_004571c0(
                        e,
                        crate::word_as(e.global::<u32>(TES_SINGLETON)),
                        crate::word_as(pick),
                        crate::word_as(position),
                        crate::word_as(direction),
                        crate::word_as(max_distance),
                        crate::word_as(0x1fu32)
                    )
                )
                .into_ret()
                .bool()
            {
                let mut index = 0u32;
                loop {
                    let results = typed_call!(
                        crate::scripts::FAMILY,
                        0x0050_0940,
                        crate::scripts::run::plus_18(e, crate::word_as(pick))
                    )
                    .into_ret()
                    .u32();
                    let count = typed_call!(
                        crate::facegen::FAMILY,
                        0x0044_edb0,
                        crate::facegen::keyframe::word_at_10(e, crate::word_as(results))
                    )
                    .into_ret()
                    .u32();
                    if index >= count {
                        break;
                    }
                    let results = typed_call!(
                        crate::scripts::FAMILY,
                        0x0050_0940,
                        crate::scripts::run::plus_18(e, crate::word_as(pick))
                    )
                    .into_ret()
                    .u32();
                    let item = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0096_8670,
                        crate::dispatch::refs::array_item(
                            e,
                            crate::word_as(results),
                            crate::word_as(index)
                        )
                    )
                    .into_ret()
                    .u32();
                    let object = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_8b50,
                        crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(item))
                    )
                    .into_ret()
                    .u32();
                    reference = typed_call!(
                        crate::scene::FAMILY,
                        0x0056_f930,
                        crate::scene::helpers::reference_for_3d(e, crate::word_as(object))
                    )
                    .into_ret()
                    .u32();
                    if reference != e.global::<u32>(PLAYER_SINGLETON) {
                        let results = typed_call!(
                            crate::scripts::FAMILY,
                            0x0050_0940,
                            crate::scripts::run::plus_18(e, crate::word_as(pick))
                        )
                        .into_ret()
                        .u32();
                        let item = typed_call!(
                            crate::dispatch::FAMILY,
                            0x0096_8670,
                            crate::dispatch::refs::array_item(
                                e,
                                crate::word_as(results),
                                crate::word_as(index)
                            )
                        )
                        .into_ret()
                        .u32();
                        distance = typed_call!(
                            crate::forms::FAMILY,
                            0x0047_c860,
                            crate::forms::actor_base_data::karma(e, crate::word_as(item))
                        )
                        .into_ret()
                        .f32();
                        break;
                    }
                    reference = 0;
                    index += 1;
                }
            }
            typed_call!(
                crate::collision::FAMILY,
                0x00e9_8fa0,
                crate::collision::pick_results::pick_destruct(e, crate::word_as(pick))
            );
        } else {
            e.set_global(STAGE, 2u32);
            if !typed_call!(
                crate::dispatch::FAMILY,
                0x004f_1540,
                crate::dispatch::refs::extra_kind(
                    e,
                    crate::word_as(e.get(this, InterfaceManager::pViewCaster))
                )
            )
            .into_ret()
            .bool()
                && e.global::<u32>(PLAYER_SINGLETON) != 0
            {
                let player = e.global::<u32>(PLAYER_SINGLETON);
                let controller = typed_call!(
                    crate::ai::FAMILY,
                    0x0093_06d0,
                    crate::ai::mobile_object::char_controller(e, crate::word_as(player))
                )
                .into_ret()
                .u32();
                if controller != 0 {
                    typed_call!(
                        crate::main_unit::FAMILY,
                        0x0070_c440,
                        crate::main_unit::activate_pick::fn_0070c440(
                            e,
                            crate::word_as(Ptr::<()>::new(controller)),
                            crate::word_as(Ptr::<()>::new(eye_handle))
                        )
                    )
                    .into_ret()
                    .ptr::<()>();
                    let pointer = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_3a20,
                        crate::cell_refs::methods::bgsdecalmanager_get_shift(
                            e,
                            crate::word_as(eye_handle)
                        )
                    )
                    .into_ret()
                    .u32();
                    let setting = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3e20,
                        crate::game_update::readers::setting_float(
                            e,
                            crate::word_as(VIEW_CASTER_SETTING)
                        )
                    )
                    .into_ret()
                    .u32();
                    let value = x87_quiet(e.mem.f32(setting));
                    typed_call!(
                        crate::env::FAMILY,
                        0x0063_1ab0,
                        crate::env::view::initialize(
                            e,
                            crate::word_as(e.get(this, InterfaceManager::pViewCaster)),
                            crate::word_as(value),
                            crate::word_as(pointer)
                        )
                    );
                }
            }
            e.set_global(STAGE, 3u32);
            if typed_call!(
                crate::dispatch::FAMILY,
                0x004f_1540,
                crate::dispatch::refs::extra_kind(
                    e,
                    crate::word_as(e.get(this, InterfaceManager::pViewCaster))
                )
            )
            .into_ret()
            .bool()
            {
                e.set_global(STAGE, 0x21u32);
                let player = e.global::<u32>(PLAYER_SINGLETON);
                let world_owner = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
                )
                .into_ret()
                .u32();
                if world_owner != 0 {
                    let current = e
                        .call(
                            0x0062_1440,
                            &args![e.get(this, InterfaceManager::pViewCaster)],
                        )
                        .u32();
                    let player = e.global::<u32>(PLAYER_SINGLETON);
                    let owner = typed_call!(
                        crate::ai_queries::FAMILY,
                        0x008d_6f30,
                        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
                    )
                    .into_ret()
                    .u32();
                    let wanted = typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_43c0,
                        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(owner))
                    )
                    .into_ret()
                    .u32();
                    if current != wanted {
                        let player = e.global::<u32>(PLAYER_SINGLETON);
                        let owner = typed_call!(
                            crate::ai_queries::FAMILY,
                            0x008d_6f30,
                            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
                        )
                        .into_ret()
                        .u32();
                        let wanted = typed_call!(
                            crate::game_update::FAMILY,
                            0x0045_43c0,
                            crate::game_update::cell_frame::cell_havok_world(
                                e,
                                crate::word_as(owner)
                            )
                        )
                        .into_ret()
                        .u32();
                        typed_call!(
                            crate::env::FAMILY,
                            0x0063_1ca0,
                            crate::env::view::set_world(
                                e,
                                crate::word_as(e.get(this, InterfaceManager::pViewCaster)),
                                crate::word_as(wanted)
                            )
                        );
                    }
                }
                e.set_global(STAGE, 0x22u32);
                let player = e.global::<u32>(PLAYER_SINGLETON);
                let handle = typed_call!(
                    crate::ai::FAMILY,
                    0x0093_1ed0,
                    crate::ai::movement::controller_word(
                        e,
                        crate::word_as(player),
                        crate::word_as(eye_handle)
                    )
                )
                .into_ret()
                .u32();
                let pointer = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_3a20,
                    crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(handle))
                )
                .into_ret()
                .u32();
                let current = typed_call!(
                    leaf::FAMILY,
                    0x0044_ddc0,
                    leaf::word_at_8(e, e.get(this, InterfaceManager::pViewCaster))
                );
                if current != pointer {
                    typed_call!(
                        crate::env::FAMILY,
                        0x0063_1c50,
                        crate::env::view::set_group(
                            e,
                            crate::word_as(e.get(this, InterfaceManager::pViewCaster)),
                            crate::word_as(pointer)
                        )
                    );
                }
                e.set_global(STAGE, 0x23u32);
                e.mem.set_f32(pick_end, 0.0);
                reference = e
                    .call(
                        0x0063_1d60,
                        &args![
                            e.get(this, InterfaceManager::pViewCaster),
                            position,
                            direction,
                            max_distance,
                            pick_end,
                            this.addr() + FUZZY_ACTIVATE_PICK
                        ],
                    )
                    .u32();
                distance = e.mem.f32(pick_end);
                let mut accept = true;
                if reference != 0 {
                    let base =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                    let form_type = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0040_1170,
                        crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
                    )
                    .into_ret()
                    .u8();
                    match form_type {
                        0x15 | 0x1b | 0x1c | 0x2a | 0x2b => accept = false,
                        _ => {
                            let holds = typed_call!(
                                crate::forms::FAMILY,
                                0x0048_1f30,
                                crate::forms::actor_inventory::can_hold_type(
                                    e,
                                    crate::word_as(form_type as u32)
                                )
                            )
                            .into_ret()
                            .bool();
                            accept = !holds;
                        }
                    }
                }
                if accept {
                    typed_call!(
                        crate::collision::FAMILY,
                        0x00e9_8f20,
                        crate::collision::pick_results::pick_construct(
                            e,
                            crate::word_as(second_pick),
                            crate::word_as(0u32),
                            crate::word_as(8u32)
                        )
                    );
                    let nearest = typed_call!(
                        crate::draw_f::FAMILY,
                        0x0040_ebd0,
                        crate::draw_f::helpers::float_min(
                            e,
                            crate::word_as(max_distance),
                            crate::word_as(x87_quiet(distance))
                        )
                    )
                    .into_ret()
                    .f32();
                    if typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_70d0,
                        crate::cell_refs::tes::fn_004570d0(
                            e,
                            crate::word_as(e.global::<u32>(TES_SINGLETON)),
                            crate::word_as(second_pick),
                            crate::word_as(position),
                            crate::word_as(direction),
                            crate::word_as(nearest)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        let results = typed_call!(
                            crate::scripts::FAMILY,
                            0x0050_0940,
                            crate::scripts::run::plus_18(e, crate::word_as(second_pick))
                        )
                        .into_ret()
                        .u32();
                        let item = typed_call!(
                            crate::dispatch::FAMILY,
                            0x0096_8670,
                            crate::dispatch::refs::array_item(
                                e,
                                crate::word_as(results),
                                crate::word_as(0u32)
                            )
                        )
                        .into_ret()
                        .u32();
                        let object = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0045_8b50,
                            crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(item))
                        )
                        .into_ret()
                        .u32();
                        let found = typed_call!(
                            crate::scene::FAMILY,
                            0x0056_f930,
                            crate::scene::helpers::reference_for_3d(e, crate::word_as(object))
                        )
                        .into_ret()
                        .u32();
                        if found != 0 {
                            reference = found;
                        }
                    }
                    typed_call!(
                        crate::collision::FAMILY,
                        0x00e9_8fa0,
                        crate::collision::pick_results::pick_destruct(
                            e,
                            crate::word_as(second_pick)
                        )
                    );
                }
            }
        }

        e.set_global(STAGE, 4u32);
        if reference == 0 {
            activate_ref = 0;
            telekinesis_ref = 0;
        } else if typed_call!(
            crate::main_unit::FAMILY,
            0x0070_c3d0,
            crate::main_unit::lifecycle::player_character_get_b_telekinesis_selected(
                e,
                crate::word_as(Ptr::<()>::new(e.global(PLAYER_SINGLETON)))
            )
        )
        .into_ret()
        .u8()
            != 0
        {
            telekinesis_ref = reference;
            if f64::from(distance) <= f64::from(e.get(this, InterfaceManager::iPickDistance)) {
                activate_ref = reference;
            }
        } else {
            activate_ref = reference;
        }
        e.set(this, InterfaceManager::pTelekinesisRef, telekinesis_ref);
        e.set(this, InterfaceManager::pActivateRef, activate_ref);
        let scratch = f + 0x240;
        let point = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(direction),
                crate::word_as(scratch),
                crate::word_as(x87_quiet(distance))
            )
        )
        .addr();
        let location = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(position),
                crate::word_as(hit_point),
                crate::word_as(point)
            )
        )
        .addr();
        copy_words(e, location, this.addr() + ACTIVATE_PICK_LOCATION, 3);
        e.set_global(STAGE, 5u32);
        let no_activate = (e.get(this, InterfaceManager::pActivateRef) == 0) as u32;
        typed_call!(
            crate::interface::FAMILY,
            0x0077_5a00,
            crate::interface::hud_main_menu::hud_main_menu_set_info_for_ref(
                e,
                crate::word_as(reference),
                crate::word_as(no_activate),
                crate::word_as(0u32)
            )
        );
    })
}

// Typed from 0070c410
/// The third person camera's shoulder offset into `result`.
pub fn fn_0070c410(e: &mut Engine, this: Ptr<PlayerCharacter>, result: Ptr) -> Ptr {
    let source = this.addr() + PlayerCharacter::kCamera3rdPersonShoulderOffset.off;
    copy_words(e, source, result.addr(), 3);
    result
}

// Typed from 0070c440
/// The handle of what the controller's `+0x594` points to into `result`; a null handle without
/// one.
pub fn fn_0070c440(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    let slot = this.addr() + 0x594;
    let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
    let handle = if held != 0 {
        e.with_stack(8, |e, scratch| {
            let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
            typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4f0,
                crate::dispatch::scene::loaded_3d(e, crate::word_as(held), crate::word_as(scratch))
            )
            .addr()
        })
    } else {
        e.with_stack(8, |e, scratch| {
            typed_call!(
                crate::dispatch::FAMILY,
                0x008c_71b0,
                crate::dispatch::refs::store_word(e, crate::word_as(scratch), crate::word_as(0u32))
            )
            .addr()
        })
    };
    let word = e.mem.u32(handle);
    e.mem.set_u32(result.addr(), word);
    result
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0070_bc20, fn_0070bc20(Ptr<InterfaceManager>)),
        entry!(0x0070_c410, fn_0070c410(Ptr<PlayerCharacter>, Ptr) -> Ptr),
        entry!(0x0070_c440, fn_0070c440(Ptr, Ptr) -> Ptr),
    ]
}
