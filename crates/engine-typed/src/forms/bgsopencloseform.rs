use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};
/// The form type that the activation, open state and sequence code treat as
/// a door (0x1C, compared with `00401170`'s answer; also the type
/// `TESObjectDOOR::IsSlidingDoor` is asked about).
const DOOR_FORM_TYPE: u32 = 0x1c;
/// `-FLT_MAX` source: `FLT_MAX` at `0101ab70`, negated with `FCHS`.
const FLT_MAX_GLOBAL: u32 = 0x0101_ab70;
const CONTROLLER_MANAGER_TABLE: u32 = 0x011f_36ac;
const SET_ACTION: u32 = 0x0057_2d50;
const CLEAR_ACTION: u32 = 0x0057_2db0;
const CAST_SOURCE_TYPE: u32 = 0x0118_6a3c;
const CAST_TARGET_TYPE: u32 = 0x0118_6530;
const SETTING_011C4C64: u32 = 0x011c_4c64;
const SETTING_011D7188: u32 = 0x011d_7188;
/// The player pointer.
const PLAYER: u32 = 0x011d_ea3c;
const QUEUE_0087B540: u32 = 0x0087_b540;
const QUEUE_0087B580: u32 = 0x0087_b580;
const GET_SOUND_HANDLE_BY_NUMERIC_ID: u32 = 0x00ad_73b0;
const SOUND_SET_POSITION: u32 = 0x00ad_8b60;
/// `Script::SetActionFlag` (`005ac750`, `cdecl`: reference, list, flag).
const SET_ACTION_FLAG: u32 = 0x005a_c750;
const OPEN_TEXT: u32 = 0x0101_1f30;
const CLOSE_TEXT: u32 = 0x0101_abac;
const OBSTACLE_DOOR_OPEN: u32 = 0x006c_0dc0;
const OBSTACLE_DOOR_CLOSE: u32 = 0x006c_0f10;

/// The boolean setting at `setting`, through its accessor.
fn setting_on(e: &mut Engine, setting: u32) -> bool {
    let byte = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.u8(byte) != 0
}

/// The reference's 3D (`TESObjectREFR` vtable slot +0x1D0).
fn reference_3d(e: &mut Engine, reference: u32) -> u32 {
    e.vcall(reference, 0x1d0, &[]).u32()
}

/// The form type of the reference's base form.
fn base_form_type(e: &mut Engine, reference: u32) -> u32 {
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
    )
    .into_ret()
    .u32()
}

/// `strcmp(name of the sequence, text) == 0`.
fn sequence_named(e: &mut Engine, sequence: u32, text: u32) -> bool {
    let holder = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, crate::word_as(sequence))
    )
    .into_ret()
    .u32();
    let name = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b1b0,
        crate::dispatch::forward::modelloader_forward(e, crate::word_as(holder))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_6da0,
        crate::crt::string::strcmp(e, crate::word_as(name), crate::word_as(text))
    )
    .into_ret()
    .u32()
        == 0
}

/// The controller manager of the reference's 3D (`0043b230` on the 3D, then
/// `00653270`), or 0 without 3D.
fn controller_manager(e: &mut Engine, reference: u32) -> u32 {
    let node = reference_3d(e, reference);
    let root = if node == 0 {
        0
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(node))
        )
        .addr()
    };
    typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(
            e,
            crate::word_as(CONTROLLER_MANAGER_TABLE),
            crate::word_as(root)
        )
    )
    .into_ret()
    .u32()
}

/// `-FLT_MAX` as `FLD`, `FCHS`, `FSTP` leave it.
fn minus_flt_max(e: &Engine) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(FLT_MAX_GLOBAL)) ^ 0x8000_0000)
}

/// The sequence restart both `SetOpenState` branches run on `sequence`:
/// its time to `-FLT_MAX` (`0098adb0`), a 12-byte update block built from
/// `00759450`'s float with 1 and 0 (`0043d410`) and the reference's 3D
/// updated with it (`00a59c60`).
fn restart_sequence(e: &mut Engine, reference: u32, sequence: u32) {
    let time = minus_flt_max(e);
    typed_call!(
        crate::ai::FAMILY,
        0x0098_adb0,
        crate::ai::fields::combatgroup_write_f32_at_48(
            e,
            crate::word_as(sequence),
            crate::word_as(time)
        )
    );
    let value = typed_call!(
        crate::interface::FAMILY,
        0x0075_9450,
        crate::interface::fields::computersmenu_read_f32_at_2c(e, crate::word_as(sequence))
    )
    .into_ret()
    .f64();
    e.with_stack(0xc, |e, block| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(block),
                crate::word_as(x87_store32(value)),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
        let node = reference_3d(e, reference);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(node), crate::word_as(block))
        );
    });
}

// Typed from 0047a490
/// `BGSOpenCloseForm::IsOpenCloseForm`: true for a form of type 0x15, 0x17, 0x1B or 0x1C.
pub fn bgs_open_close_form_is_open_close_form(e: &mut Engine, form: u32) -> bool {
    if form == 0 {
        return false;
    }
    matches!(
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
        )
        .into_ret()
        .u32()
        .wrapping_sub(0x15),
        0 | 2 | 6 | 7
    )
}

// Typed from 0047a520
/// Unnamed in the engine map: looks `name`'s string up in the map at +0x50 and answers the value
/// found, or null.
pub fn fn_0047a520(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let key = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b1b0,
        crate::dispatch::forward::modelloader_forward(e, crate::word_as(name))
    )
    .into_ret()
    .u32();
    e.with_stack(4, |e, value| {
        let found = typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(this.addr() + 0x50),
                crate::word_as(key),
                crate::word_as(value)
            )
        )
        .into_ret()
        .bool();
        if found {
            e.mem.u32(value.addr())
        } else {
            0
        }
    })
}

// Typed from 0047a560
/// `BGSOpenCloseForm::HandleActivate`.
pub fn bgs_open_close_form_handle_activate(
    e: &mut Engine,
    reference: u32,
    activator: u32,
    source: u32,
) {
    if reference == 0 {
        return;
    }
    let mut managed = false;
    'controller: {
        if reference_3d(e, reference) == 0 {
            break 'controller;
        }
        let node = reference_3d(e, reference);
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(node))
        )
        .addr()
            == 0
        {
            break 'controller;
        }
        // No null test of the 3D here (the exe has none).
        let node = reference_3d(e, reference);
        let root = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(node))
        )
        .addr();
        let manager = typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3270,
            crate::dispatch::scene::cast_if(
                e,
                crate::word_as(CONTROLLER_MANAGER_TABLE),
                crate::word_as(root)
            )
        )
        .into_ret()
        .u32();
        if manager == 0 {
            break 'controller;
        }
        let name = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a500,
            crate::forms::fields::bgsopencloseform_read_open_sequence_name(e)
        );
        let open = typed_call!(
            crate::forms::FAMILY,
            0x0047_a520,
            crate::forms::bgsopencloseform::fn_0047a520(
                e,
                crate::word_as(Ptr::<()>::new(manager)),
                crate::word_as(name)
            )
        )
        .into_ret()
        .u32();
        let name = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a510,
            crate::forms::fields::bgsopencloseform_read_close_sequence_name(e)
        );
        let close = typed_call!(
            crate::forms::FAMILY,
            0x0047_a520,
            crate::forms::bgsopencloseform::fn_0047a520(
                e,
                crate::word_as(Ptr::<()>::new(manager)),
                crate::word_as(name)
            )
        )
        .into_ret()
        .u32();
        if open == 0 || close == 0 {
            break 'controller;
        }
        managed = true;
        if typed_call!(
            crate::ai::FAMILY,
            0x0080_41a0,
            crate::ai::actor_frame::generic_location(e, crate::word_as(open))
        )
        .into_ret()
        .u32()
            == 1
            || typed_call!(
                crate::ai::FAMILY,
                0x0080_41a0,
                crate::ai::actor_frame::generic_location(e, crate::word_as(close))
            )
            .into_ret()
            .u32()
                == 1
        {
            break 'controller;
        }
        let holder = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(source),
                crate::word_as(0u32),
                crate::word_as(CAST_SOURCE_TYPE),
                crate::word_as(CAST_TARGET_TYPE),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        let mut sound = 0u32;
        let sequence;
        if !typed_call!(
            crate::game_update::FAMILY,
            0x0057_2d30,
            crate::game_update::script_blocks::has_action(
                e,
                crate::word_as(reference),
                crate::word_as(4u32)
            )
        )
        .into_ret()
        .bool()
        {
            if holder != 0 {
                sound = typed_call!(
                    crate::magic::FAMILY,
                    0x0040_7820,
                    crate::magic::effect_setting::effect_shader(e, crate::word_as(holder))
                )
                .into_ret()
                .u32();
            }
            sequence = open;
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_2d50,
                crate::cell_refs::object_refr_p4::fn_00572d50(
                    e,
                    crate::word_as(reference),
                    crate::word_as(4u32)
                )
            );
        } else {
            if holder != 0 {
                sound = typed_call!(
                    crate::magic::FAMILY,
                    0x0040_7840,
                    crate::magic::effect_setting::enchant_effect(e, crate::word_as(holder))
                )
                .into_ret()
                .u32();
            }
            sequence = close;
            typed_call!(
                crate::game_update::FAMILY,
                0x0057_2db0,
                crate::game_update::script_blocks::clear_action(
                    e,
                    crate::word_as(reference),
                    crate::word_as(4u32)
                )
            );
        }
        if !setting_on(e, SETTING_011C4C64)
            && activator != 0
            && e.vcall(activator, 0x100, &[]).bool()
            && activator != e.mem.u32(PLAYER)
            && reference_3d(e, reference) != 0
        {
            let mut remove = true;
            if base_form_type(e, reference) == DOOR_FORM_TYPE {
                let door = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0051_8080,
                    crate::forms::operations::tes_object_door_is_sliding_door(
                        e,
                        crate::word_as(door)
                    )
                )
                .into_ret()
                .bool()
                {
                    remove = false;
                }
            }
            if remove {
                let node = reference_3d(e, reference);
                if engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x008c_7aa0,
                    crate::ai::actor_update::thread_is_special(e)
                ) {
                    let queue = engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0045_37b0,
                        crate::ai::actor_update::current_object(e)
                    );
                    typed_call!(
                        crate::task_queue::FAMILY,
                        0x0087_b140,
                        crate::task_queue::interface::task_queue_interface_queue_havok_remove(
                            e,
                            crate::word_as(queue),
                            crate::word_as(node)
                        )
                    );
                } else {
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00c6_a270,
                        crate::havok::display_streams::bhk_world_activate(
                            e,
                            crate::word_as(node),
                            crate::word_as(1u32),
                            crate::word_as(1u32),
                            crate::word_as(0u32)
                        )
                    );
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00c6_9ee0,
                        crate::havok::display_streams::bhk_world_remove_objects(
                            e,
                            crate::word_as(node),
                            crate::word_as(1u32),
                            crate::word_as(1u32)
                        )
                    );
                }
            }
        }
        typed_call!(
            crate::game_update::FAMILY,
            0x0047_aa40,
            crate::game_update::cell_frame::manager_set_active(
                e,
                crate::word_as(manager),
                crate::word_as(1u8)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0047_aab0,
            crate::forms::components::bgsopencloseform_invoke_sequence_activate(
                e,
                crate::word_as(Ptr::<()>::new(manager)),
                crate::word_as(sequence),
                crate::word_as(0u8),
                crate::word_as(0u8),
                crate::word_as(1.0f32),
                crate::word_as(0.0f32),
                crate::word_as(0u32)
            )
        );
        let time = minus_flt_max(e);
        typed_call!(
            crate::ai::FAMILY,
            0x0098_adb0,
            crate::ai::fields::combatgroup_write_f32_at_48(
                e,
                crate::word_as(sequence),
                crate::word_as(time)
            )
        );
        if sound != 0 {
            e.with_stack(0x18, |e, locals| {
                let handle = locals.addr();
                let temporary = locals.addr() + 0xc;
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_a250,
                    crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
                );
                let by_player = activator == e.mem.u32(PLAYER);
                let flags = if by_player { 0x8000_0121u32 } else { 0x102 };
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
                let audio = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_3a70,
                    crate::game_update::readers::audio(e)
                );
                let made = e
                    .call(
                        GET_SOUND_HANDLE_BY_NUMERIC_ID,
                        &args![audio, temporary, id, flags],
                    )
                    .u32();
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8900,
                    crate::extra_data::access::sound_handle_copy(
                        e,
                        crate::word_as(handle),
                        crate::word_as(made)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
                );
                if !by_player {
                    let position = e.vcall(reference, 0x1f4, &[]).u32();
                    let x = x87_quiet_bits(e.mem.u32(position));
                    let y = x87_quiet_bits(e.mem.u32(position + 4));
                    let z = x87_quiet_bits(e.mem.u32(position + 8));
                    e.call(SOUND_SET_POSITION, &args![handle, x, y, z]);
                }
                typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8830,
                    crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
                );
            });
        }
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_e690,
            crate::extra_data::links::set_open_close_activate_ref(
                e,
                crate::word_as(list),
                crate::word_as(activator)
            )
        );
        e.vcall(reference, 0x48, &args![0x8000_0000u32]);
        if sequence == open && activator == e.mem.u32(PLAYER) {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            let form = e.inline_helper().call(0x0047_a3a0, &args![base]).u32();
            if form != 0 && e.vcall(form, 0x8, &[]).bool() {
                let player = e.mem.u32(PLAYER);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_aaf0,
                    crate::forms::methods::bgsopencloseform_initialize_offset(
                        e,
                        crate::word_as(Ptr::<()>::new(player)),
                        crate::word_as(1u8)
                    )
                );
            }
        }
    }
    if managed {
        return;
    }
    let state = e
        .inline_helper()
        .call(0x0047_b250, &engine_core::args![reference])
        .u32() as i32;
    let opening = !(1..=2).contains(&state);
    if opening {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_2d50,
            crate::cell_refs::object_refr_p4::fn_00572d50(
                e,
                crate::word_as(reference),
                crate::word_as(4u32)
            )
        );
    } else {
        typed_call!(
            crate::game_update::FAMILY,
            0x0057_2db0,
            crate::game_update::script_blocks::clear_action(
                e,
                crate::word_as(reference),
                crate::word_as(4u32)
            )
        );
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let form = e.inline_helper().call(0x0047_a3a0, &args![base]).u32();
    if form != 0 {
        let slot = if opening { 0 } else { 4 };
        e.vcall(form, slot, &args![reference, activator]);
    }
}

// Typed from 0047ac70
/// Unnamed in the engine map: a finished open or close sequence of a reference.
pub fn fn_0047ac70(e: &mut Engine, reference: u32, sequence: u32) {
    if reference == 0 || sequence == 0 {
        return;
    }
    e.inline_helper()
        .call(0x0047_ab40, &args![reference, sequence]);
    let opened = if sequence_named(e, sequence, OPEN_TEXT) {
        true
    } else if sequence_named(e, sequence, CLOSE_TEXT) {
        false
    } else {
        return;
    };
    let flag = if opened { 0x10000u32 } else { 0x20000 };
    let list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    )
    .into_ret()
    .u32();
    e.call(SET_ACTION_FLAG, &args![reference, list, flag]);
    let list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    )
    .into_ret()
    .u32();
    let activator = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_e660,
        crate::extra_data::links::open_close_activate_ref(e, crate::word_as(list))
    )
    .into_ret()
    .u32();
    if activator != 0 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        let form = e.inline_helper().call(0x0047_a3a0, &args![base]).u32();
        if form != 0 {
            let slot = if opened { 0 } else { 4 };
            e.vcall(form, slot, &args![reference, activator]);
        }
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_e690,
            crate::extra_data::links::set_open_close_activate_ref(
                e,
                crate::word_as(list),
                crate::word_as(0u32)
            )
        );
        if opened && activator == e.mem.u32(PLAYER) && form != 0 && e.vcall(form, 0x8, &[]).bool() {
            let player = e.mem.u32(PLAYER);
            typed_call!(
                crate::forms::FAMILY,
                0x0047_aaf0,
                crate::forms::methods::bgsopencloseform_initialize_offset(
                    e,
                    crate::word_as(Ptr::<()>::new(player)),
                    crate::word_as(0u8)
                )
            );
        }
    }
    if setting_on(e, SETTING_011D7188) && base_form_type(e, reference) == DOOR_FORM_TYPE {
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008c_7aa0,
            crate::ai::actor_update::thread_is_special(e)
        ) {
            let queue = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0045_37b0,
                crate::ai::actor_update::current_object(e)
            );
            let target = if opened {
                QUEUE_0087B540
            } else {
                QUEUE_0087B580
            };
            e.call(target, &args![queue, reference]);
        } else {
            let manager = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006c_0720,
                crate::pathing::obstacle_manager::instance(e)
            )
            .addr();
            let target = if opened {
                OBSTACLE_DOOR_OPEN
            } else {
                OBSTACLE_DOOR_CLOSE
            };
            e.call(target, &args![manager, reference]);
        }
    }
}

// Typed from 0047aec0
/// `BGSOpenCloseForm::SetOpenState`: for an open-close reference.
pub fn bgs_open_close_form_set_open_state(
    e: &mut Engine,
    reference: u32,
    open: u8,
    immediate: u8,
) -> u8 {
    if reference == 0 {
        return 0;
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    if !typed_call!(
        crate::forms::FAMILY,
        0x0047_a490,
        crate::forms::bgsopencloseform::bgs_open_close_form_is_open_close_form(
            e,
            crate::word_as(base)
        )
    )
    .into_ret()
    .bool()
    {
        return 0;
    }
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_7aa0,
        crate::ai::actor_update::thread_is_special(e)
    ) && e.inline_helper().call(0x0047_b200, &[]).u32() != reference
    {
        let queue = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        );
        typed_call!(
            crate::task_queue::FAMILY,
            0x0087_b600,
            crate::task_queue::interface::task_queue_interface_queue_set_open_state(
                e,
                crate::word_as(queue),
                crate::word_as(reference),
                crate::word_as(u32::from(open)),
                crate::word_as(u32::from(immediate))
            )
        );
        return 1;
    }
    let action = if open != 0 { SET_ACTION } else { CLEAR_ACTION };
    e.call(action, &args![reference, 4u32]);
    let manager = controller_manager(e, reference);
    let mut done = 0u8;
    if manager != 0 {
        let name = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a500,
            crate::forms::fields::bgsopencloseform_read_open_sequence_name(e)
        );
        let open_sequence = typed_call!(
            crate::forms::FAMILY,
            0x0047_a520,
            crate::forms::bgsopencloseform::fn_0047a520(
                e,
                crate::word_as(Ptr::<()>::new(manager)),
                crate::word_as(name)
            )
        )
        .into_ret()
        .u32();
        let name = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a510,
            crate::forms::fields::bgsopencloseform_read_close_sequence_name(e)
        );
        let close_sequence = typed_call!(
            crate::forms::FAMILY,
            0x0047_a520,
            crate::forms::bgsopencloseform::fn_0047a520(
                e,
                crate::word_as(Ptr::<()>::new(manager)),
                crate::word_as(name)
            )
        )
        .into_ret()
        .u32();
        if open_sequence != 0 && close_sequence != 0 {
            let (target, other) = if open != 0 {
                (open_sequence, close_sequence)
            } else {
                (close_sequence, open_sequence)
            };
            let manager: Ptr = Ptr::new(manager);
            typed_call!(
                crate::game_update::FAMILY,
                0x0047_aa40,
                crate::game_update::cell_frame::manager_set_active(
                    e,
                    crate::word_as(manager),
                    crate::word_as(1u8)
                )
            );
            if immediate != 0 {
                let list = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(reference)
                    )
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_d490,
                    crate::extra_data::packages::set_rag_doll_data(
                        e,
                        crate::word_as(list),
                        crate::word_as(0u32)
                    )
                );
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0047_b220,
                    crate::game_update::cell_frame::manager_finish_sequence(
                        e,
                        crate::word_as(manager),
                        crate::word_as(target),
                        crate::word_as(0.0f32)
                    )
                );
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_aab0,
                    crate::forms::components::bgsopencloseform_invoke_sequence_activate(
                        e,
                        crate::word_as(manager),
                        crate::word_as(other),
                        crate::word_as(0u8),
                        crate::word_as(0u8),
                        crate::word_as(1.0f32),
                        crate::word_as(0.0f32),
                        crate::word_as(0u32)
                    )
                );
                restart_sequence(e, reference, other);
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0047_b220,
                    crate::game_update::cell_frame::manager_finish_sequence(
                        e,
                        crate::word_as(manager),
                        crate::word_as(other),
                        crate::word_as(0.0f32)
                    )
                );
                let holder = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_3f40,
                    crate::extra_data::records::plane_center(e, crate::word_as(target))
                )
                .into_ret()
                .u32();
                let name = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b1b0,
                    crate::dispatch::forward::modelloader_forward(e, crate::word_as(holder))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0057_8a30,
                    crate::game_update::cell_frame::reference_set_last_finished_sequence(
                        e,
                        crate::word_as(reference),
                        crate::word_as(name)
                    )
                );
                let node = reference_3d(e, reference);
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_bd00,
                    crate::havok::shape_resources::bhk_ni_collision_object_reset_sim(
                        e,
                        crate::word_as(node),
                        crate::word_as(1u32)
                    )
                );
            } else {
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0047_b220,
                    crate::game_update::cell_frame::manager_finish_sequence(
                        e,
                        crate::word_as(manager),
                        crate::word_as(other),
                        crate::word_as(0.0f32)
                    )
                );
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_aab0,
                    crate::forms::components::bgsopencloseform_invoke_sequence_activate(
                        e,
                        crate::word_as(manager),
                        crate::word_as(target),
                        crate::word_as(0u8),
                        crate::word_as(0u8),
                        crate::word_as(1.0f32),
                        crate::word_as(0.0f32),
                        crate::word_as(0u32)
                    )
                );
                restart_sequence(e, reference, target);
            }
            done = 1;
        }
    } else {
        let text = if open != 0 { OPEN_TEXT } else { CLOSE_TEXT };
        typed_call!(
            crate::game_update::FAMILY,
            0x0057_8a30,
            crate::game_update::cell_frame::reference_set_last_finished_sequence(
                e,
                crate::word_as(reference),
                crate::word_as(text)
            )
        );
    }
    if immediate != 0
        && setting_on(e, SETTING_011D7188)
        && base_form_type(e, reference) == DOOR_FORM_TYPE
        && reference_3d(e, reference) != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8e50,
            crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                e,
                crate::word_as(reference)
            )
        )
        .into_ret()
        .u32()
            == 0
    {
        let manager = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_0720,
            crate::pathing::obstacle_manager::instance(e)
        )
        .addr();
        let target = if open != 0 {
            OBSTACLE_DOOR_OPEN
        } else {
            OBSTACLE_DOOR_CLOSE
        };
        e.call(target, &args![manager, reference]);
    }
    done
}
/// The reference's virtual slot returning its 3D root node.
const SLOT_GET_3D: u32 = 0x1d0;

// Typed from 0047b360
/// `BGSOpenCloseForm::SnapHavokTo3D`.
pub fn bgs_open_close_form_snap_havok_to_3d(e: &mut Engine, reference: Ptr) {
    let root = e.vcall(reference.addr(), SLOT_GET_3D, &[]).u32();
    e.with_stack(0x10, |e, frame| {
        let record = frame.addr();
        let holder = frame.addr() + 0xc;
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(e, crate::word_as(holder), crate::word_as(root))
        );
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) != 0 {
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            let collision = typed_call!(
                crate::havok::FAMILY,
                0x00c8_02d0,
                crate::havok::world_queries::bhk_util_functions_find_next_collision_object(
                    e,
                    crate::word_as(node)
                )
            )
            .into_ret()
            .u32();
            let uses_velocity = if collision != 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_b470,
                    crate::forms::operations::test_step(e, crate::word_as(collision))
                )
                .into_ret()
                .u8()
            } else {
                0
            };
            if uses_velocity != 0 {
                let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c8_0330,
                    crate::havok::world_queries::bhk_util_functions_set_c_o_use_vel(
                        e,
                        crate::word_as(0u32),
                        crate::word_as(node)
                    )
                );
            }
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(record),
                    crate::word_as(0.0f32.to_bits()),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(node), crate::word_as(record))
            );
            if uses_velocity != 0 {
                let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c8_0330,
                    crate::havok::world_queries::bhk_util_functions_set_c_o_use_vel(
                        e,
                        crate::word_as(u32::from(uses_velocity)),
                        crate::word_as(node)
                    )
                );
            }
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(holder))
        );
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0047_a490, bgs_open_close_form_is_open_close_form(u32) -> bool),
        entry!(0x0047_a520, fn_0047a520(Ptr, u32) -> u32),
        entry!(
            0x0047_a560,
            bgs_open_close_form_handle_activate(u32, u32, u32)
        ),
        entry!(0x0047_ac70, fn_0047ac70(u32, u32)),
        entry!(0x0047_aec0, bgs_open_close_form_set_open_state(u32, u8, u8) -> u8),
        entry!(0x0047_b360, bgs_open_close_form_snap_havok_to_3d(Ptr)),
    ]
}
