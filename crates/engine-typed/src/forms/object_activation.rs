//! Shared lock, notification and sound behavior for doors and containers.
use super::{caravan_load::component, door_travel, fields, FAMILY};
use crate::{
    ai, animation, audio, cell_refs, crt, dispatch, extra_data, game_update, interface, magic,
    scripts,
};
use engine_core::prelude::*;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
const PLAYER: u32 = 0x011d_ea3c;
const USED_ITEM: u32 = 0x011c_a268;
const CONTAINER_GUARD: u32 = 0x011c_92d0;
const DOOR_GUARD: u32 = 0x011c_9350;

fn as_actor(e: &mut Engine, activator: Ptr) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(
            e,
            activator.addr(),
            0u32,
            0x0118_41ccu32,
            0x0118_46d4u32,
            0u32
        )
    )
}
fn reference_lock(e: &mut Engine, reference: Ptr) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x0056_9160,
        cell_refs::components::tes_object_refr_get_lock(e, reference)
    )
}
fn lock_engaged(e: &mut Engine, lock: u32) -> bool {
    lock != 0
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_21a0,
            crate::forms::unplaced_a_004::flag_bit_0_at_8(e, crate::word_as(lock))
        )
}
fn release_lock(e: &mut Engine, reference: Ptr) {
    let extra = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_91f0,
        crate::cell_refs::object_refr_p2::tes_object_refr_get_extra_lock(
            e,
            crate::word_as(reference)
        )
    );
    if extra != 0 {
        typed_call!(
            FAMILY,
            0x0051_7360,
            super::lifecycle::tesobjectcont_query_field_c(e, Ptr::new(extra))
        );
        typed_call!(
            cell_refs::FAMILY,
            0x0057_89b0,
            cell_refs::operations::tes_object_refr_add_lock_change(e, reference)
        );
    }
}
fn has_item(e: &mut Engine, actor: u32, item: u32, found: Ptr) -> bool {
    typed_call!(
        ai::FAMILY,
        0x0089_1db0,
        ai::actor_p3::actor_has_objects(e, Ptr::new(actor), item, 0u32, 1u32, 0u32, found.addr())
    )
}
fn setting(e: &mut Engine, id: u32) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0040_3df0,
        game_update::readers::setting_string(e, id)
    )
}
fn duration(e: &Engine) -> f32 {
    f32::from_bits(x87_quiet_bits(e.global(0x0101_62c0)))
}
fn notify_lock(e: &mut Engine, text: u32, icon: u32, time: f32) {
    e.call(
        0x0070_52f0,
        &args![text, 0u32, icon, 0u32, time.to_bits(), 0u32],
    );
}
fn audio_manager(e: &mut Engine) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0045_3a70,
        game_update::readers::audio(e)
    )
}
fn release_sound(e: &mut Engine, handle: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, handle)
    );
}
fn unlock_with_key(e: &mut Engine, reference: Ptr, lock: u32, guard: u32) {
    e.set_global(guard, reference.addr());
    release_lock(e, reference);
    e.with_stack(12, |e, handle| {
        let manager = audio_manager(e);
        let sound = typed_call!(
            audio::FAMILY,
            0x00ad_7550,
            audio::bsaudio::bs_audio_get_sound_handle_by_name(
                e,
                Ptr::new(manager),
                handle,
                Ptr::new(0x0102_b13c),
                0x121u32
            )
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(sound), crate::word_as(0u32))
        );
        release_sound(e, handle.addr());
    });
    let key = e.mem.u32(lock + 4);
    let name = typed_call!(
        cell_refs::FAMILY,
        0x0040_8da0,
        cell_refs::methods::mapmarkerdata_get_offset(e, Ptr::new(key + 0x30))
    );
    let format = setting(e, 0x011d_5110);
    e.with_stack(0x100, |e, text| {
        e.call(0x0040_6d00, &args![text, 0xffu32, format, name]);
        let time = duration(e);
        notify_lock(e, text.addr(), 0x0102_b108, time);
    });
    let unlocking = e.global::<u32>(guard);
    let player = e.global::<u32>(PLAYER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_3170,
        crate::cell_refs::object_refr_p4::tes_object_refr_activate(
            e,
            crate::word_as(unlocking),
            crate::word_as(player),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
    e.set_global(guard, 0u32);
}
fn pick_lock(e: &mut Engine, reference: Ptr, door: bool) {
    let extra = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_91f0,
        crate::cell_refs::object_refr_p2::tes_object_refr_get_extra_lock(
            e,
            crate::word_as(reference)
        )
    );
    e.with_stack(4, |e, bonus| {
        e.mem.set_f32(bonus.addr(), 0.0);
        let player = e.global::<u32>(PLAYER);
        e.call(0x005e_58f0, &args![0x20u32, player, bonus]);
    });
    let blocked = extra != 0 && {
        let data = e.mem.u32(extra + 12);
        typed_call!(
            extra_data::FAMILY,
            0x0043_09e0,
            extra_data::objects::lock_level(e, data, reference.addr())
        ) == 5
            || {
                let data = e.mem.u32(extra + 12);
                typed_call!(
                    extra_data::FAMILY,
                    0x0043_0ae0,
                    extra_data::objects::lock_is_broken(e, data)
                )
            }
    };
    if blocked {
        let time = duration(e);
        let text = setting(e, 0x011d_276c);
        notify_lock(e, text, 0x0102_b0d0, time);
        if door {
            typed_call!(
                interface::FAMILY,
                0x0070_6f30,
                interface::interface_cpp_p2::interface_play_menu_sound(e, 0x12u32)
            );
        }
    } else {
        typed_call!(
            interface::FAMILY,
            0x0070_5830,
            interface::interface_cpp::fn_00705830(e, reference.addr(), 0u32, 0u8)
        );
    }
}
fn set_used_item(e: &mut Engine, item: u32, activate: u8, level: u32) {
    typed_call!(
        FAMILY,
        0x0060_0900,
        fields::tes_idle_manager_set_used_item(e, item)
    );
    typed_call!(
        FAMILY,
        0x0060_0940,
        fields::tes_idle_manager_set_used_item_activate(e, activate)
    );
    typed_call!(
        FAMILY,
        0x0060_0920,
        fields::tes_idle_manager_set_used_item_level(e, level)
    );
}
fn npc_unlock(e: &mut Engine, actor: u32, acquire: Option<u32>, reference: Ptr) {
    let process = e.vcall(actor, 0x1e4, &[]).u32();
    if process != 0 {
        typed_call!(
            animation::FAMILY,
            0x0049_8910,
            animation::special::special_idle_free(e, Ptr::new(process), 1u8, 0u8)
        );
    }
    let used = e.global::<u32>(USED_ITEM);
    set_used_item(e, used, 1, 1);
    let acquire = acquire
        .unwrap_or_else(|| typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)));
    e.vcall(acquire, 0x44, &args![actor, 0u32, 2u32, 1u32, 0u32, 1u32]);
    set_used_item(e, 0, 0, u32::MAX);
    release_lock(e, reference);
}
fn container_lock(e: &mut Engine, reference: Ptr, actor: u32, lock: u32) -> bool {
    e.with_stack(4, |e, found| {
        let used = e.global::<u32>(USED_ITEM);
        has_item(e, actor, used, found);
        let key = e.mem.u32(lock + 4);
        let has_key = key != 0 && has_item(e, actor, key, found);
        if e.global::<u32>(CONTAINER_GUARD) != 0 {
            return false;
        }
        if actor == e.global::<u32>(PLAYER) {
            if has_key {
                unlock_with_key(e, reference, lock, CONTAINER_GUARD);
                return true;
            }
            pick_lock(e, reference, false);
        } else if !has_key {
            npc_unlock(e, actor, None, reference);
        }
        false
    })
}
fn door_lock(e: &mut Engine, reference: Ptr, actor: u32, acquire: u32, lock: u32) -> Option<bool> {
    e.with_stack(4, |e, found| {
        let used = e.vcall(actor, 0x218, &[]).bool() && {
            let item = e.global::<u32>(USED_ITEM);
            has_item(e, actor, item, found)
        };
        let key = e.mem.u32(lock + 4);
        if key == 0 || (e.global::<u32>(DOOR_GUARD) == 0 && !has_item(e, actor, key, found)) {
            if actor == e.global::<u32>(PLAYER) {
                pick_lock(e, reference, true);
                return Some(false);
            }
            if !used {
                return Some(false);
            }
            npc_unlock(e, actor, Some(acquire), reference);
            return None;
        }
        if actor != e.global::<u32>(PLAYER) || e.global::<u32>(DOOR_GUARD) != 0 {
            return None;
        }
        unlock_with_key(e, reference, lock, DOOR_GUARD);
        Some(true)
    })
}
fn position_sound(e: &mut Engine, handle: Ptr, reference: Ptr) {
    let p = e.vcall(reference.addr(), 0x1f4, &[]).u32();
    let [x, y, z] = [0, 4, 8].map(|offset| x87_quiet_bits(e.mem.u32(p + offset)));
    e.call(0x00ad_8b60, &args![handle, x, y, z]);
}
fn fill_handle(e: &mut Engine, handle: Ptr, sound: u32, flags: u32) -> u32 {
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
    let manager = audio_manager(e);
    typed_call!(
        audio::FAMILY,
        0x00ad_73b0,
        audio::bsaudio::bs_audio_get_sound_handle_by_numeric_id(
            e,
            Ptr::new(manager),
            handle,
            id,
            flags
        )
    )
    .addr()
}
fn door_open_sound(e: &mut Engine, door: Ptr) -> u32 {
    typed_call!(
        magic::FAMILY,
        0x0040_7820,
        magic::effect_setting::effect_shader(e, door.cast())
    )
}
fn play_door(e: &mut Engine, door: Ptr, reference: Ptr, actor: u32) {
    e.with_stack(24, |e, handle| {
        let temp = handle.byte_add(12);
        typed_call!(
            extra_data::FAMILY,
            0x0041_a250,
            extra_data::access::sound_handle_init(e, handle.addr())
        );
        let flags = if actor == e.global::<u32>(PLAYER) {
            0x8000_0121
        } else {
            0x102
        };
        let sound = door_open_sound(e, door);
        let filled = fill_handle(e, temp, sound, flags);
        typed_call!(
            extra_data::FAMILY,
            0x0041_8900,
            extra_data::access::sound_handle_copy(e, handle.addr(), filled)
        );
        release_sound(e, temp.addr());
        if actor != e.global::<u32>(PLAYER) {
            position_sound(e, handle, reference);
        }
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
        );
        if actor == e.global::<u32>(PLAYER) {
            let manager = audio_manager(e);
            if typed_call!(
                scripts::FAMILY,
                0x005b_b4d0,
                scripts::fields::tesscriptfunctions_read_u8_at_6(e, Ptr::new(manager))
            ) == 0
            {
                for _ in 0..4 {
                    let manager = audio_manager(e);
                    typed_call!(
                        audio::FAMILY,
                        0x00ad_7740,
                        audio::bsaudio::fn_00ad7740(e, Ptr::new(manager), 0u8)
                    );
                }
            }
        }
        release_sound(e, handle.addr());
    });
}
fn container_sound(e: &mut Engine, form: Ptr) -> u32 {
    typed_call!(
        ai::FAMILY,
        0x008c_e390,
        ai::run_008ce180::word_at_8c(e, form)
    )
}
fn owns_reference(e: &mut Engine, reference: Ptr, actor: u32) -> bool {
    typed_call!(
        cell_refs::FAMILY,
        0x0057_85e0,
        cell_refs::scene_effects::tes_object_refr_is_an_owner(e, reference, actor, true)
    )
}
// Typed from 00516dc0
pub fn activate_container(
    e: &mut Engine,
    form: Ptr,
    reference: Ptr,
    activator: Ptr,
    _unused: u32,
    first: u32,
    second: u32,
) -> bool {
    let actor = as_actor(e, activator);
    if actor == 0 {
        return false;
    }
    let owned = activator.addr() != e.global::<u32>(PLAYER) && owns_reference(e, reference, actor);
    let lock = reference_lock(e, reference);
    if lock_engaged(e, lock) && !owned {
        return container_lock(e, reference, actor, lock);
    }
    if actor != e.global::<u32>(PLAYER)
        && container_sound(e, form) != 0
        && !reference.is_null()
        && e.vcall(reference.addr(), 0x1d0, &[]).u32() != 0
    {
        let sound = container_sound(e, form);
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
        e.with_stack(12, |e, handle| {
            let manager = audio_manager(e);
            typed_call!(
                audio::FAMILY,
                0x00ad_73b0,
                audio::bsaudio::bs_audio_get_sound_handle_by_numeric_id(
                    e,
                    Ptr::new(manager),
                    handle,
                    id,
                    0x102u32
                )
            );
            position_sound(e, handle, reference);
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8830,
                crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
            );
            release_sound(e, handle.addr());
        });
    }
    if actor == e.global::<u32>(PLAYER) {
        if typed_call!(
            FAMILY,
            0x0047_b250,
            super::file_records::bgs_open_close_form_get_open_state(e, reference.addr())
        ) == 1
        {
            e.vcall(form.addr() + 0x84, 0, &args![reference, actor]);
        } else {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_a560,
                crate::forms::bgsopencloseform::bgs_open_close_form_handle_activate(
                    e,
                    crate::word_as(reference),
                    crate::word_as(actor),
                    crate::word_as(0u32)
                )
            );
        }
        return true;
    }
    if first != 0 {
        e.vcall(
            reference.addr(),
            0x17c,
            &args![first, 0u32, second, 0u32, 0u32, actor, 0u32, 0u32, 1u32, 0u32],
        );
    }
    if e.vcall(actor, 0x218, &[]).bool()
        && !owns_reference(e, reference, actor)
        && typed_call!(
            cell_refs::FAMILY,
            0x0056_7790,
            cell_refs::refr_ownership::owner(e, reference.addr())
        ) != 0
    {
        typed_call!(
            ai::FAMILY,
            0x008b_fa40,
            ai::actor_p7::steal_alarm(e, Ptr::new(actor), reference, first, second, 1u32, 0u32)
        );
    }
    true
}
fn move_npc(e: &mut Engine, activator: Ptr, data: u32, cell: u32, world: u32) {
    let position = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(data))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5830,
        crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
            e,
            crate::word_as(activator),
            crate::word_as(position)
        )
    );
    let tes = e.global::<u32>(0x011d_ea10);
    let pitch = if cell != 0
        && typed_call!(
            cell_refs::FAMILY,
            0x0045_11e0,
            cell_refs::attach::is_cell_loaded(e, tes, cell, 0u8)
        ) {
        let rotation = typed_call!(
            dispatch::FAMILY,
            0x0046_0140,
            dispatch::refs::at_10(e, Ptr::new(data))
        );
        let angle = f32::from_bits(x87_quiet_bits(e.mem.u32(rotation.addr() + 8)));
        typed_call!(
            cell_refs::FAMILY,
            0x0057_57d0,
            cell_refs::components::z_angle(e, activator, angle)
        );
        0.0f32
    } else {
        f32::from_bits(x87_quiet_bits(e.global(0x0101_6970)))
    };
    typed_call!(
        cell_refs::FAMILY,
        0x0057_5770,
        cell_refs::methods::x_angle(e, activator, pitch)
    );
    let actor = as_actor(e, activator);
    if actor != 0 {
        typed_call!(
            ai::FAMILY,
            0x008a_e640,
            ai::actor_melee::set_force_update_quest(e, Ptr::new(actor), 0u8)
        );
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_3800,
        crate::cell_refs::object_refr_p4::tes_object_refr_move_ref_to_new_space(
            e,
            crate::word_as(activator),
            crate::word_as(cell),
            crate::word_as(world)
        )
    );
}
fn move_player(e: &mut Engine, player: u32, door: Ptr, reference: Ptr) {
    if typed_call!(
        cell_refs::FAMILY,
        0x0057_5d10,
        cell_refs::reference_streams::tes_object_refr_get_interior(e, Ptr::new(player))
    ) == 0
    {
        let player = e.global::<u32>(PLAYER);
        e.mem.set_u32(player + 0x604, reference.addr());
    }
    let player = e.global::<u32>(PLAYER);
    e.mem.set_u8(player + 0x20c, 1);
    typed_call!(
        ai::FAMILY,
        0x0096_2880,
        ai::playercharacter_p3::fn_00962880(e, Ptr::new(player))
    );
    typed_call!(
        FAMILY,
        0x0051_8b70,
        door_travel::request_door_travel(e, door, reference)
    );
    let player = e.global::<u32>(PLAYER);
    e.mem.set_u8(player + 0x20c, 0);
}
fn transit(
    e: &mut Engine,
    door: Ptr,
    reference: Ptr,
    activator: Ptr,
    actor: u32,
    acquire: u32,
    data: u32,
) -> bool {
    let player = e.global::<u32>(PLAYER);
    if !typed_call!(
        ai::FAMILY,
        0x0094_df60,
        ai::movement::is_sleeping_or_resting(e, Ptr::new(player))
    ) && typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, acquire)) == 0
        && e.vcall(acquire, 0x610, &[]).u32() != 4
    {
        if door_open_sound(e, door) != 0 && e.vcall(reference.addr(), 0x1d0, &[]).u32() != 0 {
            play_door(e, door, reference, actor);
        }
        typed_call!(
            ai::FAMILY,
            0x008f_e960,
            ai::process_actions::high_process_fade_out(
                e,
                Ptr::new(acquire),
                actor,
                reference.addr(),
                1u8
            )
        );
        return actor == e.global::<u32>(PLAYER);
    }
    let cell = typed_call!(
        cell_refs::FAMILY,
        0x0043_a2b0,
        cell_refs::methods::door_teleport_data_get_teleport_cell(e, Ptr::new(data))
    );
    let world = typed_call!(
        cell_refs::FAMILY,
        0x0043_a320,
        cell_refs::reference_updates::door_teleport_data_get_teleport_world_space(
            e,
            Ptr::new(data)
        )
    );
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.vcall(process, 0x134, &args![reference]);
    let player = e.global::<u32>(PLAYER);
    if actor == player {
        move_player(e, player, door, reference);
    } else {
        move_npc(e, activator, data, cell, world);
    }
    true
}
// Typed from 005180b0
pub fn activate_door(
    e: &mut Engine,
    door: Ptr,
    reference: Ptr,
    activator: Ptr,
    _unused3: u32,
    _unused4: u32,
    _unused5: u32,
) -> bool {
    if reference.is_null()
        || typed_call!(FAMILY, 0x0047_7ba0, fields::test_bit_23_at_8(e, reference))
    {
        return false;
    }
    let mut data = door_travel::teleport_link(e, reference);
    let lock = reference_lock(e, reference);
    if data == 0
        && typed_call!(
            FAMILY,
            0x0051_94d0,
            super::methods::address_of_offset(e, door)
        )
    {
        let destination = typed_call!(
            FAMILY,
            0x0051_95e0,
            door_travel::choose_destination(e, door, reference.addr(), activator.addr())
        );
        if destination == 0 {
            let time = duration(e);
            let text = setting(e, 0x011c_9384);
            notify_lock(e, text, 0x0102_08a0, time);
            return false;
        }
        typed_call!(
            FAMILY,
            0x0051_9810,
            door_travel::link_doors(e, reference.addr(), destination)
        );
        data = door_travel::teleport_link(e, reference);
        if data == 0 {
            return false;
        }
    }
    let actor = as_actor(e, activator);
    let acquire = if actor == 0 {
        0
    } else {
        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
    };
    if actor != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        if e.vcall(process, 0x4c8, &[]).u32() != 0 && e.vcall(actor, 0x214, &[]).u32() != 0 {
            return false;
        }
        let player = e.global::<u32>(PLAYER);
        if actor == player {
            e.mem.set_u32(player + 0x200, 0);
        }
        let ignores = e
            .call(0x0051_8f00, &args![reference, actor, 1u32, 1u32])
            .u8();
        if lock_engaged(e, lock) && ignores == 0 {
            if let Some(result) = door_lock(e, reference, actor, acquire, lock) {
                return result;
            }
        }
    }
    if data == 0 || actor == 0 {
        release_lock(e, reference);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a560,
            crate::forms::bgsopencloseform::bgs_open_close_form_handle_activate(
                e,
                crate::word_as(reference),
                crate::word_as(activator),
                crate::word_as(component(door, 0x70))
            )
        );
        return true;
    }
    transit(e, door, reference, activator, actor, acquire, data)
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0051_6dc0,activate_container(Ptr,Ptr,Ptr,u32,u32,u32)->bool),
        entry!(0x0051_80b0,activate_door(Ptr,Ptr,Ptr,u32,u32,u32)->bool),
    ]
}
